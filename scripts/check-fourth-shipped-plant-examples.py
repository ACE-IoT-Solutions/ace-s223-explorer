#!/usr/bin/env python3
"""Run every shipped physical example with its declared preset, not inherited reference inputs."""
import argparse,gzip,hashlib,json,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--cli',type=Path,required=True);p.add_argument('--output',type=Path,required=True);args=p.parse_args()
 cli=args.cli.resolve(strict=True);out=args.output.resolve();out.mkdir(parents=True,exist_ok=True)
 pairs=[('single-duct-vav','simulation-request'),('physical-air-handler-legacy','simulation-request'),('system-only-air-handler','simulation-request'),('air-handling-system','simulation-request'),('economizer-dual-path','economizer-simulation-request'),('branched-air-water','branched-air-water-plant-request'),('sequence-supply-reset','sequence-supply-reset-plant-request'),('sequence-fan-pressure','sequence-fan-pressure-plant-request'),('sequence-economizer','sequence-economizer-plant-request'),('sequence-heating-cooling','sequence-heating-cooling-plant-request'),('apar-instrumented-ahu','apar-instrumented-ahu-request'),('apar-air-handling-system','apar-air-handling-system-request')]
 rows=[]
 for name,preset in pairs:
  source=ROOT/f'examples/{name}.json';request=ROOT/f'examples/{preset}.json'
  run=subprocess.run([str(cli),'simulate-project',str(source),str(request)],capture_output=True,text=True,cwd=ROOT)
  (out/(name+'.stderr.log')).write_text(run.stderr);(out/(name+'.json.gz')).write_bytes(gzip.compress(run.stdout.encode(),mtime=0))
  value=json.loads(run.stdout);assert run.returncode==0 and value['result'],(name,value.get('diagnostics'))
  declared=json.loads(request.read_text());assert declared['coilConductanceRatio']==6 and declared['durationSeconds']>=21600,(name,declared)
  (out/(name+'-project.json')).write_bytes(source.read_bytes());(out/(name+'-request.json')).write_bytes(request.read_bytes())
  result=value['result'];last=result['samples'][-1];duration=last['timeSeconds'];tail=[s for s in result['samples'] if s['timeSeconds']>=duration-600]
  assert abs(result['combinedEnergyBalanceResidualJ'])<1e-3
  if name in ['single-duct-vav','physical-air-handler-legacy','system-only-air-handler','air-handling-system','economizer-dual-path']:
   assert all(abs(s['supplyAirC']-13)<.05 and .01<s['coolingCommand']<.99 for s in tail),name
  if name=='branched-air-water':
   assert all(abs(s['propertyValues']['supply-temp']-13)<.05 and abs(s['propertyValues']['branch-2-temp']-14)<.05 for s in tail),name
  if name=='sequence-supply-reset':assert all(abs(s['propertyValues']['supply-temp']-14)<.05 and abs(s['propertyValues']['branch-2-temp']-14)<.05 for s in tail),name
  if name=='sequence-fan-pressure':assert all(abs(s['propertyValues']['duct-static-pressure']-250)<.05 for s in tail),name
  if name=='sequence-economizer':assert all(abs(s['propertyValues']['mixed-temperature']-13)<.05 and abs(s['supplyAirC']-13)<.05 for s in tail),name
  if name=='sequence-heating-cooling':
   assert all(abs(s['supplyAirC']-13.5)<.05 and s['nodeTemperaturesC']['water:heating-pump']==45 for s in tail),name
   assert all(s['nodeTemperaturesC']['water:heating-pump']==45 for s in result['samples']), 'Hot reservoir must never inherit chilled6C'
  if name=='sequence-fan-pressure':assert all(abs(s['supplyAirC']-13)<.05 for s in tail),name
  if name.startswith('apar-'):assert all(abs(s['supplyAirC']-(13.5 if name=='apar-instrumented-ahu' else 14.5))<.05 for s in tail),name
  rows.append({'example':name,'request':preset,'completed':True,'projectSha256':sha(source),'requestSha256':sha(request),'finalSupplyAirC':last['supplyAirC'],'last600sSupplyRangeC':[min(s['supplyAirC'] for s in tail),max(s['supplyAirC'] for s in tail)],'finalCommands':last['controllerCommands'],'mixedAirC':result['mixedAirC'],'diagnostics':value['diagnostics']})
  (out/'matrix.json').write_text(json.dumps(rows,indent=2)+'\n');print(name+': complete and settled',flush=True)
 for name,kind in [('hot-water-plant','boiler'),('chilled-water-plant','chiller')]:
  run=subprocess.run([str(cli),'simulate-project',str(ROOT/f'examples/{name}.json'),str(ROOT/'examples/simulation-request.json')],capture_output=True,text=True,cwd=ROOT);value=json.loads(run.stdout)
  assert run.returncode!=0 and value['result'] is None and any(d['code']=='UnsupportedPhysicalEquipment' and kind in d['message'].lower() for d in value['diagnostics'])
  (out/(name+'-unsupported.json')).write_text(run.stdout)
 (out/'result.json').write_text(json.dumps({'supportedExamples':len(rows),'unsupportedExamplesNamed':2,'nativeCliSha256':sha(cli),'checkerSha256':sha(Path(__file__)),'scope':'All12 declared realisticUA/Cmin6 presets and final600second regulation bands. Explicit equal-percentage trim R50, normal13–14.5C supply targets and separate45C hot reservoir; no installed-building calibration claim.'},indent=2)+'\n')
 (out/'manifest.json').write_text(json.dumps({'files':[{'path':str(p.relative_to(out)),'sha256':sha(p),'bytes':p.stat().st_size}for p in sorted(out.rglob('*'))if p.is_file()and p.name!='manifest.json']},indent=2)+'\n')
if __name__=='__main__':main()
