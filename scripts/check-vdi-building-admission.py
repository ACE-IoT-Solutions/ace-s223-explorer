#!/usr/bin/env python3
"""Execute published VDI room references and report current native admission honestly."""
import argparse,csv,gzip,hashlib,json,subprocess,tarfile
from pathlib import Path
from modelica_libraries import load_pinned_modelica
ROOT=Path(__file__).resolve().parents[1]
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def write(p,v):Path(p).write_text(json.dumps(v,indent=2,allow_nan=False)+'\n')
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--omc',type=Path);p.add_argument('--output',type=Path,required=True);p.add_argument('--cli',type=Path,default=ROOT/'target/release/s223-cli');a=p.parse_args();a.output=a.output.resolve();a.output.mkdir(parents=True,exist_ok=False);a.cli=a.cli.resolve()
 tools=json.loads((ROOT/'target/followup-tools/tool-paths.json').read_text());pin=json.loads((ROOT/'data/g36/source-pin.json').read_text());b=Path(tools['buildingsRoot']);q=json.dumps
 if a.omc:tools['omc']=str(a.omc.resolve())
 archive=ROOT/'target/followup-tools/modelica-buildings-d3d8e6f.tar.gz'
 if sha(archive)!=pin['sha256']:raise ValueError('Pinned Buildings archive mismatch')
 results={}
 for number in [1,2]:
  name='TestCase'+str(number);folder=a.output/name;folder.mkdir();relative='Buildings/ThermalZones/ReducedOrder/Validation/VDI6007/'+name+'.mo';source=b/relative
  with tarfile.open(archive) as tar:
   if source.read_bytes()!=tar.extractfile('modelica-buildings-'+pin['commit']+'/'+relative).read():raise ValueError('Unmodified benchmark source mismatch')
  (folder/(name+'.mo')).write_bytes(source.read_bytes());cls='Buildings.ThermalZones.ReducedOrder.Validation.VDI6007.'+name
  script=folder/'execute.mos';script.write_text(load_pinned_modelica(tools['modelicaRoot'])+'loadFile('+q(tools['buildingsRoot']+'/Buildings/package.mo')+');\nsimulate('+cls+',stopTime=5184000,numberOfIntervals=1440,tolerance=1e-9,method="dassl",outputFormat="csv",variableFilter="time|thermalZoneTwoElements.TAir|mean.y|reference.y.*|assEqu.diff|assEqu.satisfied|assEqu.nFai",fileNamePrefix="reference");\ngetErrorString();\n')
  run=subprocess.run([tools['omc'],str(script)],cwd=folder,capture_output=True,text=True,timeout=600);(folder/'compiler.log').write_text(run.stdout+run.stderr);path=folder/'reference_res.csv'
  write(folder/'process.json',{'returncode':run.returncode})
  if run.returncode or not path.exists() or 'The simulation finished successfully' not in run.stdout:raise ValueError('Published model did not complete: '+name)
  with path.open() as stream:rows=list(csv.DictReader(stream))
  if abs(float(rows[-1]['time'])-5184000)>1e-6:raise ValueError('Published reference ended early')
  satisfied=all(float(row['assEqu.satisfied'])==1 for row in rows)
  if not satisfied:raise ValueError('Original VDI validation criterion failed')
  request=json.loads((ROOT/'examples/simulation-request.json').read_text());request.update(durationSeconds=5184000,timestepSeconds=300,coilConductanceRatio=0)
  request['network']={'dynamicZoneIds':['room-a'],'nodeVolumesM3':{'room-a':0},'zoneHeatLoadsW':{'room-a':0},'boundaryTemperaturesC':{'inlet':22,'outlet':22},'boundaryFlowsKgS':{'inlet':0,'outlet':0}}
  req=folder/'native-admission-request.json';write(req,request)
  native=subprocess.run([str(a.cli),'simulate-project',str(ROOT/'verification/fixtures/building-thermal/project.json'),str(req)],capture_output=True,text=True,timeout=60);response=json.loads(native.stdout);write(folder/'native-admission-response.json',response)
  codes=[d['code'] for d in response.get('diagnostics',[])]
  if native.returncode==0 or response.get('result') is not None or 'InvalidNetworkParameters' not in codes:raise ValueError('Native capability changed; replace blocked admission with an actual benchmark adapter')
  result={'referenceStatus':'pass','nativeStatus':'blocked','nativeBuildingBenchmarkPass':False,'class':cls,'sourceUrl':'https://github.com/lbl-srg/modelica-buildings/blob/'+pin['commit']+'/'+relative,'sourceSha256':sha(source),'csvSha256':sha(path),'durationSeconds':5184000,'actualExternalExecution':True,'sourceTerminalAssertionsPassed':True,'allRecordedCriterionSamplesSatisfied':satisfied,'maximumFilteredDifferenceK':max(float(row['assEqu.diff']) for row in rows),'publishedCriterion':'Original VerifyDifferenceThreePeriods: threshold 0.15 K, 60-second filtering and 1% hysteresis; day 1, day 10 and day 60. Original terminal assertion, not a replacement tolerance.','nativeDiagnostics':codes,'requiredButNotRepresented':['zero-air-capacity algebraic room node','separate exterior/interior wall thermal capacities','wall heat-conduction and surface convective/radiative paths','periodic internal-gain schedule','hourly mean and three-period source criterion'],'notClaimed':'No substituted positive air volume, fitted effective air mass or convective replacement of radiative gains is used to manufacture a native result.'}
  write(folder/'result.json',result);(folder/'reference.csv.gz').write_bytes(gzip.compress(path.read_bytes(),mtime=0));results[name]=result;print(name,'reference passes; native BLOCKED',flush=True)
 write(a.output/'result.json',{'status':'blocked','wholeBuildingValidated':False,'buildingsCommit':pin['commit'],'checkerSha256':sha(__file__),'nativeCliSha256':sha(a.cli),'results':results})
 # A reference/admission audit can succeed while the native building benchmark remains blocked.
if __name__=='__main__':main()
