#!/usr/bin/env python3
"""Preserve actual compiler composite enums, array shapes and parameter expressions."""
import hashlib,json,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
TOOLS=json.loads((ROOT/'target/followup-tools/tool-paths.json').read_text())
SCRATCH=ROOT/'target/sixth-g36/parameter-shape';SCRATCH.mkdir(parents=True,exist_ok=True)
OUT=ROOT/'verification/sixth-pass/g36/parameter-shape';OUT.mkdir(parents=True,exist_ok=True)
SOURCE=ROOT/'crates/s223-g36/tests/fixtures/ParameterShapeFixture.mo';AST=SCRATCH/'instance.json'
if AST.exists():AST.unlink()
q=json.dumps
script=SCRATCH/'execute.mos'
script.write_text('loadFile('+q(TOOLS['buildingsRoot']+'/Buildings/package.mo')+');\nloadFile('+q(str(SOURCE))+');\nwriteFile('+q(str(AST))+',getModelInstance(ParameterShapeFixture));\ngetErrorString();\n')
run=subprocess.run([TOOLS['omc'],str(script)],cwd=SCRATCH,capture_output=True,text=True,check=True)
(OUT/'compiler.log').write_text(run.stdout+run.stderr)
subprocess.run(['python3',str(ROOT/'scripts/import-buildings-g36.py'),'--instance',str(AST),'--core',str(ROOT/'target/g36-import-repro/core.json'),'--name','parameter-shape','--output',str(OUT)],check=True)
d=json.loads((OUT/'document.json').read_text());root=d['library']['classes'][d['root']['class']]
assert root['inputs'][0]['dimensions']==[{'Size':2}]
assert root['outputs'][0]['dimensions']==[{'Size':2}]
assert next(v for v in root['parameters'] if v['name']=='weights')['dimensions']==[{'Size':2}]
assert next(v for v in root['parameters'] if v['name']=='scaled')['default']['type']=='expr'
assert next(v for v in root['parameters'] if v['name']=='season')['data_type'].get('Enumeration')
assert any(v['members']==['Heating','Cooling'] for v in d['library']['enumerations'].values())
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
(OUT/'result.json').write_text(json.dumps({'status':'pass','compiler':'OpenModelica getModelInstance','source':str(SOURCE.relative_to(ROOT)),'sourceSha256':sha(SOURCE),'astSha256':sha(AST),'documentSha256':sha(OUT/'document.json'),'checks':['Composite enumeration and members retained','Array parameter dimensions retained','Array input/output connector dimensions retained','Dependent composite parameter expression retained']},indent=2)+'\n')
print('Actual compiler parameter-shape checks passed')
