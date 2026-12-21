#!/usr/bin/env python3
"""Recreate all typed source imports from the pinned Buildings archive through OpenModelica."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
ROOT=Path(__file__).resolve().parents[1]
CASES={
 'vav-reheat':('TerminalUnits.Reheat.Validation.Controller','rehBoxCon'),
 'supply-temperature':('AHUs.MultiZone.VAV.SetPoints.Validation.SupplyTemperature','conTSupSet'),
 'supply-fan':('AHUs.MultiZone.VAV.SetPoints.Validation.SupplyFan','conSupFan'),
 'trim-respond':('Generic.TrimAndRespond',''),
}
TRIM='(iniSet=0.35,minSet=0.1,maxSet=1,delTim=600,samplePeriod=120,numIgnReq=2,triAmo=-0.02,resAmo=0.03,maxRes=0.1)'
def main():
 p=argparse.ArgumentParser();p.add_argument('--output',type=Path,default=ROOT/'data/g36');p.add_argument('--scratch',type=Path,default=ROOT/'target/g36-import-repro');p.add_argument('--validation-output',type=Path,default=ROOT/'target/g36-import');a=p.parse_args()
 pin=json.loads((ROOT/'data/g36/source-pin.json').read_text());tools=json.loads((ROOT/'target/followup-tools/tool-paths.json').read_text())
 source=Path(tools['buildingsRoot']);archive=ROOT/'target/followup-tools/modelica-buildings-d3d8e6f.tar.gz'
 assert pin['commit'] in source.name,'Wrong Buildings source root'
 assert hashlib.sha256(archive.read_bytes()).hexdigest()==pin['sha256'],'Buildings archive checksum mismatch'
 assert hashlib.sha256((source/'Buildings/UsersGuide/License.mo').read_bytes()).hexdigest()==pin['licenseSha256'],'Buildings license checksum mismatch'
 a.scratch.mkdir(parents=True,exist_ok=True)
 subprocess.run(['cargo','run','--offline','--release','-p','s223-g36','--bin','g36-tools','--','core'],cwd=ROOT,check=True,stdout=(a.scratch/'core.json').open('w'))
 for sequence,(relative,component) in CASES.items():
  cls='Buildings.Controls.OBC.ASHRAE.G36.'+relative;ast=(a.scratch/f'{sequence}-instance.json').resolve();script=a.scratch/f'{sequence}.mos'
  # The complete validation model supplies the authoritative structural specialization.
  args=cls+(',modifier='+json.dumps(TRIM) if sequence=='trim-respond' else '')
  script.write_text('loadFile('+json.dumps(tools['modelicaRoot']+'/Modelica/package.mo')+');\nloadFile('+json.dumps(str(source/'Buildings/package.mo'))+');\nwriteFile('+json.dumps(str(ast))+',getModelInstance('+args+'));\ngetErrorString();\n')
  result=subprocess.run([tools['omc'],str(script.resolve())],cwd=a.scratch,capture_output=True,text=True,check=True);(a.scratch/f'{sequence}-compiler.log').write_text(result.stdout+result.stderr)
  command=['python3',str(ROOT/'scripts/import-buildings-g36.py'),'--instance',str(ast),'--output',str(a.output/sequence),'--name',sequence,'--core',str(a.scratch/'core.json')]
  if component:command+=['--component',component]
  subprocess.run(command,cwd=ROOT,check=True)
  stem={'vav-reheat':'reheat','supply-temperature':'supply','supply-fan':'pressure','trim-respond':'trim'}[sequence]
  validation_ast=ast
  if not component:
   validation_ast=(a.scratch/'trim-validation-instance.json').resolve();validation_script=a.scratch/'trim-validation.mos'
   validation_script.write_text('loadFile('+json.dumps(tools['modelicaRoot']+'/Modelica/package.mo')+');\nloadFile('+json.dumps(str(source/'Buildings/package.mo'))+');\nwriteFile('+json.dumps(str(validation_ast))+',getModelInstance(Buildings.Controls.OBC.ASHRAE.G36.Generic.Validation.TrimAndRespond));\ngetErrorString();\n')
   result=subprocess.run([tools['omc'],str(validation_script.resolve())],cwd=a.scratch,capture_output=True,text=True,check=True);(a.scratch/'trim-validation-compiler.log').write_text(result.stdout+result.stderr)
  subprocess.run(['python3',str(ROOT/'scripts/import-buildings-g36.py'),'--instance',str(validation_ast),'--output',str(a.validation_output/('validation-'+stem)),'--name',stem+'-validation','--core',str(a.scratch/'core.json')],cwd=ROOT,check=True)
 print('All four imported source documents recreated; run native parity and source round-trip tests separately.')
if __name__=='__main__':main()
