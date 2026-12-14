#!/usr/bin/env python3
"""Independently simulate a heating case of the unmodified Buildings reheat class."""
import argparse,csv,hashlib,json,subprocess,shutil
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
args=argparse.ArgumentParser();args.add_argument('--ahu',action='store_true');args=args.parse_args()
CASE='ahu-controller-reference' if args.ahu else 'reheat-heating-reference'
CLASS='AhuControllerReference' if args.ahu else 'ReheatHeatingReference'
OUT=ROOT/'verification/sixth-pass/g36'/CASE
OUT.mkdir(parents=True,exist_ok=True)
tools=json.loads((ROOT/'target/followup-tools/tool-paths.json').read_text())
fixture=ROOT/'crates/s223-g36/tests/fixtures'/(CLASS+'.mo')
script=OUT/'execute.mos';instance=OUT/'instance.json'
WORK=ROOT/'target/sixth-g36/references'/CASE;WORK.mkdir(parents=True,exist_ok=True)
for stale in [instance,WORK/'heating_res.csv',OUT/'comparison.json']:
 if stale.exists():stale.unlink()
q=json.dumps
script.write_text('loadFile('+q(tools['modelicaRoot']+'/Modelica/package.mo')+');\nloadFile('+q(tools['buildingsRoot']+'/Buildings/package.mo')+');\nloadFile('+q(str(fixture))+');\nwriteFile('+q(str(instance))+',getModelInstance('+CLASS+'));\nsimulate('+CLASS+',stopTime=7200,numberOfIntervals=240,tolerance=1e-9,outputFormat="csv",fileNamePrefix="heating");\ngetErrorString();\n')
result=subprocess.run([tools['omc'],str(script)],cwd=WORK,capture_output=True,text=True,timeout=600)
(OUT/'compiler.log').write_text(result.stdout+result.stderr)
assert result.returncode==0 and (WORK/'heating_res.csv').is_file() and instance.is_file(),'Heating reference failed'
shutil.copy2(WORK/'heating_res.csv',OUT/'heating_res.csv')
rows=list(csv.DictReader((OUT/'heating_res.csv').open()))
if args.ahu:
 assert max(float(r['controller.yHeaCoi']) for r in rows)>.1,'AHU reference never heats'
else:
 assert max(float(r['controller.yVal']) for r in rows)>.1,'Reference never heats'
 assert max(float(r['controller.yHotWatPlaReq']) for r in rows)>0,'Reference never requests hot water'
subprocess.run(['python3',str(ROOT/'scripts/import-buildings-g36.py'),'--instance',str(instance),'--name',CASE,'--output',str(OUT/'imported'),'--core',str(ROOT/'target/g36-import-repro/core.json')],check=True)
sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
source_relative='AHUs/MultiZone/VAV/Controller.mo' if args.ahu else 'TerminalUnits/Reheat/Controller.mo'
proof={'status':'pass','actualExternalExecution':True,'sourceClass':'Buildings.Controls.OBC.ASHRAE.G36.'+source_relative.removesuffix('.mo').replace('/','.'),'sourceSha256':sha(Path(tools['buildingsRoot'])/('Buildings/Controls/OBC/ASHRAE/G36/'+source_relative)),'fixtureSha256':sha(fixture),'referenceSha256':sha(OUT/'heating_res.csv'),'maximumControlledOutput':max(float(r['controller.yCooCoi' if args.ahu else 'controller.yVal']) for r in rows),'scope':'Original source controller, declared illustrative design and explicit synthetic source-boundary input signals; not a full-building physical validation.'}
(OUT/'execution.json').write_text(json.dumps(proof,indent=2)+'\n')
# Compare every original controller output, retaining source event samples separately.
d=json.loads((OUT/'imported/document.json').read_text());root=d['library']['classes'][d['root']['class']]
controller=next(i for i in root['body']['instances'] if i['name']=='controller');ports=d['library']['classes'][controller['class']]['outputs']
if args.ahu:ports=ports+[{'name':'ecoCon.yOutDam_min','data_type':'Real'}]
outputs=['controller.'+p['name'] for p in ports]
step=.125 if args.ahu else .1
stride=round(30/step)
frames=[{'dt':0 if i==0 else step,'inputs':{},'time':round(i*step,6),'record':i%stride in [0,1,stride-1]} for i in range(round(7200/step)+1)]
request=OUT/'native-request.json';request.write_text(json.dumps({'frames':frames,'outputs':outputs}))
run=subprocess.run([str(ROOT/'target/release/g36-tools'),'run',str(OUT/'imported/document.json'),str(request)],capture_output=True,text=True,timeout=180)
(OUT/'native-stderr.log').write_text(run.stderr);assert run.returncode==0,run.stderr
samples=json.loads(run.stdout);(OUT/'native.json').write_text(json.dumps(samples))
reference={round(float(r['time'])):r for r in rows if abs(float(r['time'])-round(float(r['time'])))<1e-7 and round(float(r['time']))%30==0}
checks=[]
for p in ports:
 name='controller.'+p['name'];tolerance=.001 if p['data_type']=='Real' else 0
 errors=[abs(float(s[name])-float(reference[s['timeSeconds']][name])) for s in samples if s['timeSeconds'] in reference]
 bounded=[min(abs(float(s[name])-float(row[name])) for s in samples if abs(s['timeSeconds']-time)<=step+1e-6) for time,row in reference.items()]
 assert max(bounded)<=tolerance,(name,max(bounded),tolerance)
 checks.append({'port':name,'maxAbsoluteError':max(errors),'maxErrorWithinOneStep':max(bounded),'samples':len(errors),'tolerance':tolerance,'eventTimeToleranceSeconds':step})
(OUT/'comparison.json').write_text(json.dumps({'status':'pass','scope':'Every source controller output at every30s sample; actual compiler heating case. Real0.001SI/discrete exact, with at most one recorded native step of event alignment. No output omitted.','checks':checks,'nativeSha256':sha(ROOT/'target/release/g36-tools')},indent=2)+'\n')
print(json.dumps(proof))
