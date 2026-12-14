#!/usr/bin/env python3
"""Capture exact real-controller APAR faults, operating modes and declared detection limits."""
import argparse,gzip,hashlib,json,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def write(p,v):p.write_text(json.dumps(v,indent=2)+'\n')
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--runner',type=Path,required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args()
 runner=a.runner.resolve(strict=True);out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
 fixture=ROOT/'verification/fixtures/fourth-closed-loop-cases.json';cases=json.loads(fixture.read_text());parameters=ROOT/'examples/apar-instrumented-ahu-parameters.json'
 sources={fixture,parameters,Path(__file__)};rows=[]
 for case in cases['cases']:
  name=case['id'];folder=out/name;folder.mkdir(exist_ok=True)
  project=ROOT/f"examples/{case['project']}.json";request_path=ROOT/f"examples/{case['request']}.json";sources.update([project,request_path])
  project_id=json.loads(project.read_text())['project']['id']
  entity=lambda local: f'urn:pid:{project_id}:entity:{local}'
  request=json.loads(request_path.read_text());over=case['overrides']
  if not name.startswith('healthy-'):assert set(over)<=set(['faults','occupied']),'No per-fault plant/environment tuning'
  request.update(over);request_file=folder/'request.json';write(request_file,request)
  run=subprocess.run([str(runner),str(project),str(request_file),str(parameters)],cwd=ROOT,capture_output=True,text=True)
  (folder/'stderr.log').write_text(run.stderr);(folder/'result.json.gz').write_bytes(gzip.compress(run.stdout.encode(),mtime=0));run.check_returncode()
  value=json.loads(run.stdout);assert 'evaluation'in value,value.get('diagnostics')
  simulation=value['simulation']['result'];assert abs(simulation['combinedEnergyBalanceResidualJ'])<1e-3
  results=value['evaluation']['results'];assert len(results)==28
  faults=sorted(r['ruleNumber']for r in results if r['state']=='fault');assert faults==case['expectedFaultRules'],(name,faults,case['expectedFaultRules'])
  assert all(r['mode']==case['expectedMode']for r in results),(name,results)
  if case['expectedMode']is None:assert all(r['applicability']=='notApplicable'for r in results)
  if name in ['fan-failed','unoccupied']:
   assert all(s['typedControlValues'][entity('fan-running-proof')]['value']is False and abs(s['edgeMassFlowsKgS'][entity('c4')])<1e-9 and s['propertyValues'][entity('cooling-valve-command')]==0 for s in simulation['samples'])
  last=simulation['samples'][-1]
  row={'id':name,'project':case['project'],'request':case['request'],'overrides':over,'exactFaultRules':faults,'mode':case['expectedMode'],'applicableRules':sum(r['applicability']=='applicable'for r in results),'finalSupplyAirC':last['supplyAirC'],'finalCommands':last['controllerCommands'],'actualValvePositions':last['actualValvePositions'],'scope':case['scope']}
  rows.append(row);write(out/'matrix.json',rows);print(name+': exact full fault/mode expectations pass',flush=True)
 receipt={'cases':len(rows),'unchangedRealControllers':True,'noPerFaultPhysicalOrThresholdTuning':True,'exactCompleteFaultRuleLists':True,'distinctPhysicalAhus':2,'healthyOperatingModes':[1,2,3,4],'humanPaperReview':'Outstanding: automated source examination is not review by a person.','notClaimed':'Detection of every physical fault or witnesses for every28 APAR rules; arbitrary-network/field calibration. Documented undetected supply bias, full-open cooling and minimum-ventilation faults remain limits.','runnerSha256':sha(runner),'sourceHashes':{str(p.relative_to(ROOT)):sha(p)for p in sorted(sources)}}
 write(out/'result.json',receipt)
 write(out/'manifest.json',{'files':[{'path':str(p.relative_to(out)),'sha256':sha(p),'bytes':p.stat().st_size}for p in sorted(out.rglob('*'))if p.is_file()and p.name!='manifest.json']})
if __name__=='__main__':main()
