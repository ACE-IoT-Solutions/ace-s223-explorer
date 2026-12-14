#!/usr/bin/env python3
"""Exercise actual shipped PIDs and public APAR pipeline with one physical fault at a time."""
import argparse,gzip,hashlib,json,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def digest(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def write(path,value):path.write_text(json.dumps(value,indent=2)+'\n')
def main():
 parser=argparse.ArgumentParser(description=__doc__)
 parser.add_argument('--runner',type=Path,default=ROOT/'target/release/examples/closed-loop-apar')
 parser.add_argument('--output',type=Path,default=ROOT/'verification/followups/third-pass-simulation/closed-loop-matrix')
 args=parser.parse_args();runner=args.runner.resolve(strict=True);out=args.output.resolve();out.mkdir(parents=True,exist_ok=True)
 project=ROOT/'examples/apar-instrumented-ahu.json';request_path=ROOT/'examples/apar-instrumented-ahu-request.json';parameters=ROOT/'examples/apar-instrumented-ahu-parameters.json'
 base=json.loads(request_path.read_text());assert base.get('occupied') is True and 'faults' not in base
 cases=[
  ('healthy',{},None,[]),
  ('cooling-stuck-open',{'stuckValvePositions':{'valve':1}},None,[1]),
  ('cooling-stuck-closed',{'stuckValvePositions':{'valve':0}},None,[19,20,25]),
  ('heating-stuck-open',{'stuckValvePositions':{'heating-valve':1}},None,[20]),
  ('outdoor-stuck-open',{'stuckDamperPositions':{'outdoor-air-damper':1}},None,[18]),
  ('outdoor-stuck-closed',{'stuckDamperPositions':{'outdoor-air-damper':0}},None,[]),
  ('mixed-sensor-low',{'temperatureSensorBiasC':{'mixed-temperature':-10}},None,[26]),
  ('mixed-sensor-high',{'temperatureSensorBiasC':{'mixed-temperature':10}},None,[27]),
  ('unoccupied',{},False,[]),
 ]
 rows=[]
 for name,faults,occupied,expected in cases:
  folder=out/name;folder.mkdir(exist_ok=True)
  request=json.loads(json.dumps(base))
  if faults:request['faults']=faults
  if occupied is not None:request['occupied']=occupied
  # No per-case controller, coil, boundary or threshold replacement is allowed.
  restored=dict(request);restored.pop('faults',None);restored['occupied']=base['occupied'];assert restored==base
  request_file=folder/'request.json';write(request_file,request)
  run=subprocess.run([str(runner),str(project),str(request_file),str(parameters)],cwd=ROOT,capture_output=True,text=True)
  (folder/'stderr.log').write_text(run.stderr)
  (folder/'result.json.gz').write_bytes(gzip.compress(run.stdout.encode(),mtime=0));run.check_returncode()
  value=json.loads(run.stdout);assert 'evaluation' in value,value.get('diagnostics')
  simulation=value['simulation']['result'];assert abs(simulation['combinedEnergyBalanceResidualJ'])<1e-3
  results=value['evaluation']['results'];fault_rules=sorted(r['ruleNumber'] for r in results if r['state']=='fault')
  assert set(expected).issubset(fault_rules),(name,expected,fault_rules)
  if not expected:assert not fault_rules,(name,fault_rules)
  if name=='outdoor-stuck-closed':
   scope='Intentionally undetected: lost20% minimum ventilation is within published0.3 fraction tolerance; no fault-detection claim.'
  elif name=='unoccupied':
   assert all(r['applicability']=='notApplicable' for r in results);scope='Explicit unoccupied boundary excludes APAR; no fabricated healthy verdict.'
  else:scope='Actual unchanged PIDs, physical fault, public observation series and published-default APAR evaluation.'
  last=simulation['samples'][-1]
  rows.append({'id':name,'faults':faults,'expectedFaultRules':expected,'actualFaultRules':fault_rules,'applicableRules':sum(r['applicability']=='applicable' for r in results),'finalSupplyAirC':last['supplyAirC'],'finalCommands':last['controllerCommands'],'actualValvePositions':last['actualValvePositions'],'maximumConservationResidualJ':abs(simulation['combinedEnergyBalanceResidualJ']),'scope':scope})
  write(out/'matrix.json',rows);print(name+': verified',flush=True)
 write(out/'result.json',{'cases':len(rows),'unchangedRealControllers':True,'noPerCasePhysicalOrThresholdTuning':True,'notClaimed':'Fault witness for every APAR rule, arbitrary-network validation, human paper review or field commissioning.','sourceHashes':{str(p.relative_to(ROOT)):digest(p) for p in [project,request_path,parameters,Path(__file__)]},'runnerSha256':digest(runner)})
 write(out/'manifest.json',{'files':[{'path':str(p.relative_to(out)),'sha256':digest(p),'bytes':p.stat().st_size} for p in sorted(out.rglob('*')) if p.is_file() and p.name!='manifest.json']})
if __name__=='__main__':main()
