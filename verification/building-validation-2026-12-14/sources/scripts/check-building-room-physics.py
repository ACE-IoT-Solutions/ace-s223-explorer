#!/usr/bin/env python3
"""Measure current S223 room-air physics against independent Buildings volumes.

This tests sensible storage/ventilation, not walls, weather or whole-building fidelity.
"""
import argparse
import csv
import gzip
import hashlib
import json
import math
from pathlib import Path
import subprocess
import tarfile
import rdflib
from modelica_libraries import load_pinned_modelica

ROOT=Path(__file__).resolve().parents[1]
FIXTURE=ROOT/'verification/fixtures/building-thermal'

def sha(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def write(path,value):Path(path).write_text(json.dumps(value,indent=2,allow_nan=False)+'\n')
def capture(path,value):Path(path).write_bytes(gzip.compress(json.dumps(value,allow_nan=False).encode(),mtime=0))

def compare_room(native,rows,criteria,fine=False):
    expected={round(float(row['time']),6):row for row in rows}
    errors=[]
    for sample in native['samples']:
        t=round(sample['timeSeconds'],6)
        if t not in expected:raise ValueError('Missing independent reference time '+str(t))
        for room,port in [('room-a','roomA.T'),('room-b','roomB.T')]:
            key='air:urn:pid:room-validation:entity:'+room
            actual=sample['nodeTemperaturesC'][key];reference=float(expected[t][port])-273.15
            if not math.isfinite(actual) or not math.isfinite(reference):raise ValueError('Nonfinite temperature')
            errors.append({'timeSeconds':t,'room':room,'nativeC':actual,'modelicaC':reference,'absoluteErrorK':abs(actual-reference)})
    if not errors:raise ValueError('Empty native trace')
    maximum=max(errors,key=lambda row:row['absoluteErrorK'])
    tolerance=criteria['temperatureTolerance1sK' if fine else 'temperatureTolerance15sK']
    mass=max(abs(row['massResidualKg']) for row in native['nodeBalances'])
    energy=max([abs(native['combinedEnergyBalanceResidualJ'])]+[abs(row['energyResidualJ']) for row in native['nodeBalances']])
    return {'pass':maximum['absoluteErrorK']<=tolerance and mass<criteria['massResidualToleranceKg'] and energy<criteria['energyResidualToleranceJ'],
            'maxTemperatureErrorK':maximum['absoluteErrorK'],'worst':maximum,'valueToleranceK':tolerance,
            'maximumEnergyResidualJ':energy,'maximumMassResidualKg':mass,'comparisons':errors}

def native_run(cli,project,request,folder,label,graph=False):
    path=folder/(label+'-request.json');write(path,request)
    run=subprocess.run([str(cli),'simulate-graph' if graph else 'simulate-project',str(project),str(path)],capture_output=True,text=True,timeout=180)
    (folder/(label+'-stderr.log')).write_text(run.stderr)
    response=json.loads(run.stdout);capture(folder/(label+'-native.json.gz'),response)
    if run.returncode or response.get('result') is None:raise ValueError(response.get('diagnostics'))
    if not response['semantic']['complete'] or not response['semantic']['conforms']:raise ValueError('Room model has semantic findings')
    return response

def execute_reference(tools,case,folder):
    q=json.dumps;fixture=FIXTURE/'RoomReference.mo'
    harness=folder/'Harness.mo';harness.write_text('within;\nmodel Harness\n  extends RoomReference('+','.join(k+'='+str(v) for k,v in case.items() if k!='id')+');\nend Harness;\n')
    script=folder/'execute.mos';script.write_text(load_pinned_modelica(tools['modelicaRoot'])+'loadFile('+q(tools['buildingsRoot']+'/Buildings/package.mo')+');\nloadFile('+q(str(fixture))+');\nloadFile('+q(str(harness))+');\ngetErrorString();\nsimulate(Harness,stopTime=7200,numberOfIntervals=480,tolerance=1e-10,method="dassl",outputFormat="csv",variableFilter="time|roomA.T|roomB.T|energyResidualJ|externalEnergyJ|storageChangeJ",fileNamePrefix="reference");\ngetErrorString();\n')
    run=subprocess.run([tools['omc'],str(script)],cwd=folder,capture_output=True,text=True,timeout=600)
    (folder/'compiler.log').write_text(run.stdout+run.stderr)
    write(folder/'process.json',{'returncode':run.returncode,'oracleCommand':tools['omc']})
    csv_path=folder/'reference_res.csv'
    if run.returncode or not csv_path.exists() or 'The simulation finished successfully' not in run.stdout:raise ValueError('Independent integration failed; inspect compiler.log')
    with csv_path.open() as stream:rows=list(csv.DictReader(stream))
    if not rows or abs(float(rows[-1]['time'])-7200)>1e-7:raise ValueError('Incomplete independent integration')
    residuals=[abs(float(row['energyResidualJ'])) for row in rows]
    if any(not math.isfinite(v) for v in residuals):raise ValueError('Nonfinite independent energy residual')
    residual=max(residuals)
    if residual>=.001:raise ValueError('Independent energy residual exceeds 0.001 J')
    return rows,{'maximumEnergyResidualJ':residual,'csvSha256':sha(csv_path),'harnessSha256':sha(harness),'scriptSha256':sha(script)}

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--omc',type=Path);p.add_argument('--output',type=Path,required=True);p.add_argument('--cli',type=Path,default=ROOT/'target/release/s223-cli');a=p.parse_args()
    out=a.output.resolve();out.mkdir(parents=True,exist_ok=False);a.cli=a.cli.resolve()
    data=json.loads((FIXTURE/'cases.json').read_text());tools=json.loads((ROOT/'target/followup-tools/tool-paths.json').read_text());pin=json.loads((ROOT/'data/g36/source-pin.json').read_text())
    if a.omc:tools['omc']=str(a.omc.resolve())
    archive=ROOT/'target/followup-tools/modelica-buildings-d3d8e6f.tar.gz'
    if sha(archive)!=pin['sha256']:raise ValueError('Buildings archive hash mismatch')
    with tarfile.open(archive) as tar:
        root=Path(tools['buildingsRoot'])
        for relative in ['Buildings/Fluid/MixingVolumes/MixingVolume.mo','Buildings/Fluid/MixingVolumes/BaseClasses/PartialMixingVolume.mo']:
            if (root/relative).read_bytes()!=tar.extractfile('modelica-buildings-'+pin['commit']+'/'+relative).read():raise ValueError('Unpinned volume source')
    project=FIXTURE/'project.json'
    compiled=subprocess.run([str(a.cli),'compile-dataset',str(project)],capture_output=True,text=True,check=True)
    dataset=rdflib.Dataset();dataset.parse(data=compiled.stdout,format='trig')
    for s,predicate,o,g in list(dataset.quads((None,None,None,None))):
        if str(predicate)=='urn:ace:s223-portal:sourceProject':dataset.remove((s,predicate,o,g))
    graph=out/'model-without-source-project.trig';graph.write_text(dataset.serialize(format='trig'))
    results={}
    for case in data['cases']:
        folder=out/case['id'];folder.mkdir()
        rows,reference=execute_reference(tools,case,folder)
        request=json.loads((ROOT/'examples/simulation-request.json').read_text())
        request.update(durationSeconds=7200,timestepSeconds=15,outdoorAirC=case['supplyC'],returnAirC=case['initialC'],initialSupplyAirC=case['supplyC'],coilConductanceRatio=0)
        request['network']={'boundaryTemperaturesC':{'inlet':case['supplyC'],'outlet':case['initialC']},'boundaryFlowsKgS':{'inlet':case['massFlow'],'outlet':-case['massFlow']},'dynamicZoneIds':['room-a','room-b'],'nodeVolumesM3':{'room-a':case['volumeA'],'room-b':case['volumeB']},'zoneHeatLoadsW':{'room-a':case['loadA'],'room-b':case['loadB']}}
        checks={}
        for label,dt in [('dt60',60),('dt30',30),('dt15',15),('dt1',15)]:
            request['timestepSeconds']=dt
            if label=='dt1':request['network']['physicsTimestepSeconds']=1
            response=native_run(a.cli,project,request,folder,label)
            checks[label]=compare_room(response['result'],rows,data['criteria'],fine=label=='dt1')
            if label=='dt15':
                graph_response=native_run(a.cli,graph,request,folder,'graph-dt15',graph=True)
                if response['result']!=graph_response['result']:raise ValueError('Project/RDF physical result mismatch')
        errors=[checks[k]['maxTemperatureErrorK'] for k in ['dt60','dt30','dt15']]
        refinement=all(y<1e-7 or x/max(y,1e-30)>=data['criteria']['minimumRefinementRatio'] for x,y in zip(errors,errors[1:]))
        passed=checks['dt15']['pass'] and checks['dt1']['pass'] and refinement
        result={'pass':passed,'input':case,'reference':reference,'projectRdfExactParity':True,'firstOrderRefinement':refinement,'checks':checks}
        write(folder/'result.json',result)
        results[case['id']]={k:v for k,v in result.items() if k!='checks'}
        results[case['id']]['errorsK']={k:v['maxTemperatureErrorK'] for k,v in checks.items()}
        print(case['id'],'pass' if passed else 'FAIL',results[case['id']]['errorsK'],flush=True)
    summary={'status':'pass' if all(r['pass'] for r in results.values()) else 'fail','scope':data['scope'],'wholeBuildingValidated':False,'buildingsCommit':pin['commit'],'cliSha256':sha(a.cli),'checkerSha256':sha(__file__),'fixtureSha256':sha(FIXTURE/'RoomReference.mo'),'projectSha256':sha(project),'casesSha256':sha(FIXTURE/'cases.json'),'cases':results}
    write(out/'result.json',summary)
    raise SystemExit(0 if summary['status']=='pass' else 1)
if __name__=='__main__':main()
