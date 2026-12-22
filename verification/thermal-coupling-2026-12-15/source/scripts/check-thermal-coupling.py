#!/usr/bin/env python3
"""Independent HVAC/thermal-mass and interzone comparisons using published components."""
import argparse,csv,gzip,hashlib,json,math,subprocess,tarfile
from pathlib import Path
from modelica_libraries import load_pinned_modelica
ROOT=Path(__file__).resolve().parents[1]
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def write(p,v):Path(p).write_text(json.dumps(v,indent=2,allow_nan=False)+'\n')
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--output',type=Path,required=True);p.add_argument('--omc',type=Path);p.add_argument('--cli',type=Path,default=ROOT/'target/release/s223-cli');a=p.parse_args();a.output=a.output.resolve();a.output.mkdir(parents=True,exist_ok=False)
 tools=json.loads((ROOT/'target/followup-tools/tool-paths.json').read_text());pin=json.loads((ROOT/'data/g36/source-pin.json').read_text());fixture=ROOT/'verification/fixtures/building-thermal';cli=a.cli.resolve()
 archive=ROOT/'target/followup-tools/modelica-buildings-d3d8e6f.tar.gz';assert sha(archive)==pin['sha256']
 with tarfile.open(archive) as tar:
  for file in ['Buildings/Fluid/MixingVolumes/MixingVolume.mo','Buildings/Fluid/MixingVolumes/BaseClasses/PartialMixingVolume.mo']:
   assert (Path(tools['buildingsRoot'])/file).read_bytes()==tar.extractfile('modelica-buildings-'+pin['commit']+'/'+file).read()
 graph=ROOT/'verification/thermal-envelope-2026-12-15/model.trig'
 (a.output/'model.trig').write_bytes(graph.read_bytes());(a.output/'model.json').write_bytes((fixture/'project.json').read_bytes())
 criteria={'temperature15sK':0.1,'temperature1sK':0.01,'energyResidualJ':0.001,'minimumRefinementRatio':1.7}
 cases={}
 for name,start,g in [('mass-and-ventilation',0,0),('off-grid-gain',17.5,0),('interzone-exchange',0,30)]:
  folder=a.output/name;folder.mkdir()
  for filename in ['RoomReference.mo','CoupledReference.mo']:(folder/filename).write_bytes((fixture/filename).read_bytes())
  harness=folder/'Harness.mo';harness.write_text('within; model Harness extends CoupledReference(gainStart='+str(start)+',interzoneConductance='+str(g)+'); end Harness;\n')
  script=folder/'execute.mos';q=json.dumps
  script.write_text(load_pinned_modelica(tools['modelicaRoot'])+'loadFile('+q(tools['buildingsRoot']+'/Buildings/package.mo')+');\n'+''.join('loadFile('+q(str(folder/f))+');\n' for f in ['RoomReference.mo','CoupledReference.mo','Harness.mo'])+'simulate(Harness,stopTime=7200,numberOfIntervals=120,tolerance=1e-10,method="dassl",outputFormat="csv",variableFilter="time|roomA.T|roomB.T|internalMass.T|combinedEnergyResidualJ",fileNamePrefix="reference");\ngetErrorString();\n')
  run=subprocess.run([str(a.omc.resolve() if a.omc else Path(tools['omc'])),str(script)],cwd=folder,capture_output=True,text=True,timeout=600);(folder/'compiler.log').write_text(run.stdout+run.stderr);write(folder/'process.json',{'returncode':run.returncode})
  assert run.returncode==0 and 'The simulation finished successfully' in run.stdout,run.stdout[-1000:]
  raw=(folder/'reference_res.csv').read_bytes();(folder/'reference.csv.gz').write_bytes(gzip.compress(raw,mtime=0));rows={round(float(row['time']),6):row for row in csv.DictReader(raw.decode().splitlines())};assert max(rows)==7200
  oracle_residual=max(abs(float(row['combinedEnergyResidualJ'])) for row in rows.values());assert oracle_residual<criteria['energyResidualJ'],oracle_residual
  measured={}
  for dt in [60,30,15,1]:
   req=json.loads((ROOT/'examples/thermal-coupled-request.json').read_text());params=req['network'];params['physicsTimestepSeconds']=dt;thermal=params['thermalEnvelope']['network'];thermal['timestepSeconds']=dt
   if start:thermal['nodes'][1]['heatInputW']['points']=[{'timeSeconds':0,'value':0},{'timeSeconds':start,'value':100}]
   if g:
    thermal['nodes'].append({'id':'second-room-air','spaceId':'urn:pid:room-validation:entity:room-b','capacityJPerK':241440,'initialTemperatureC':24});params['thermalEnvelope']['airNodeBindings']['second-room-air']='urn:pid:room-validation:entity:room-b';thermal['links'].append({'id':'interzone','from':'room-air','to':'second-room-air','conductanceWPerK':g,'kind':'conduction'})
   path=folder/f'dt{dt}-request.json';write(path,req)
   run=subprocess.run([str(cli),'simulate-graph',str(graph),str(path)],capture_output=True,timeout=120);actual=json.loads(run.stdout);(folder/f'dt{dt}-native.json.gz').write_bytes(gzip.compress(run.stdout,mtime=0));assert run.returncode==0 and actual['result'] is not None,actual.get('diagnostics')
   result=actual['result'];e=result['thermalEnvelope'];errors=[]
   for sample,thermal_sample in zip(result['samples'],e['network']['samples']):
    assert sample['timeSeconds']==thermal_sample['timeSeconds']
    row=rows[round(sample['timeSeconds'],6)]
    for room,variable in [('room-a','roomA.T'),('room-b','roomB.T')]:errors.append(abs(sample['nodeTemperaturesC']['air:urn:pid:room-validation:entity:'+room]-(float(row[variable])-273.15)))
    errors.append(abs(thermal_sample['temperaturesC']['internal-mass']-(float(row['internalMass.T'])-273.15)))
   assert len(result['samples'])==121 and len(e['network']['samples'])==121
   residual=max([abs(result['combinedEnergyBalanceResidualJ']),abs(e['network']['energyResidualJ'])]+[abs(b['energyResidualJ']) for b in result['nodeBalances']]+[abs(b['residualJ']) for b in e['network']['balances'].values()]);error=max(errors);assert math.isfinite(error)
   assert residual<criteria['energyResidualJ'],residual
   if dt<=15:assert error<criteria['temperature1sK' if dt==1 else 'temperature15sK'],error
   measured[str(dt)]={'maximumTemperatureErrorK':error,'maximumEnergyResidualJ':residual,'comparisons':len(errors),'samples':len(result['samples'])};print(name,dt,measured[str(dt)],flush=True)
   if dt==15:
    project_run=subprocess.run([str(cli),'simulate-project',str(fixture/'project.json'),str(path)],capture_output=True,timeout=120,check=True);assert json.loads(project_run.stdout)['result']==result,'Project/RDF result differs'
  assert measured['60']['maximumTemperatureErrorK']/measured['30']['maximumTemperatureErrorK']>criteria['minimumRefinementRatio']
  assert measured['30']['maximumTemperatureErrorK']/measured['15']['maximumTemperatureErrorK']>criteria['minimumRefinementRatio']
  cases[name]={'status':'pass','cadences':measured,'oracleEnergyResidualJ':oracle_residual,'oracleCsvSha256':hashlib.sha256(raw).hexdigest(),'projectRdfEqual':True}
 write(a.output/'result.json',{'status':'pass','scope':'coupled-sensible-room-air-and-explicit-thermal-mass','wholeBuildingValidated':False,'hvacCoupled':True,'criteria':criteria,'cases':cases,'buildingsCommit':pin['commit'],'nativeCliSha256':sha(cli),'graphSha256':sha(graph),'checkerSha256':sha(__file__),'reference':'Fresh authored harness of unchanged published Buildings MixingVolume and MSL HeatCapacitor/ThermalConductor. Illustrative parameters, not a published VDI/BESTEST building case or field calibration.'})
if __name__=='__main__':main()
