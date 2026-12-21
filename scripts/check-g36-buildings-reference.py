#!/usr/bin/env python3
"""Execute the unmodified pinned Buildings validation models using OpenModelica."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
from modelica_libraries import load_pinned_modelica

ROOT=Path(__file__).resolve().parents[1]
CASES={
 'vav-reheat':('TerminalUnits.Reheat.Validation.Controller',86400),
 'supply-temperature':('AHUs.MultiZone.VAV.SetPoints.Validation.SupplyTemperature',86400),
 'supply-fan':('AHUs.MultiZone.VAV.SetPoints.Validation.SupplyFan',28800),
 'trim-respond':('Generic.Validation.TrimAndRespond',7200),
}
def main():
 p=argparse.ArgumentParser();p.add_argument('case',choices=CASES);p.add_argument('--output',type=Path,required=True);p.add_argument('--scratch',type=Path);a=p.parse_args()
 tools=json.loads((ROOT/'target/followup-tools/tool-paths.json').read_text());out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
 cls,stop=CASES[a.case];cls='Buildings.Controls.OBC.ASHRAE.G36.'+cls
 scratch=(a.scratch or ROOT/'target/g36-reference'/a.case).resolve();scratch.mkdir(parents=True,exist_ok=True)
 (scratch/'reference_res.csv').unlink(missing_ok=True)
 script=out/'execute.mos';script.write_text(load_pinned_modelica(tools['modelicaRoot'])+'loadFile('+json.dumps(tools['buildingsRoot']+'/Buildings/package.mo')+');\nsimulate('+cls+',startTime=0,stopTime='+str(stop)+',numberOfIntervals='+str(stop//30)+',tolerance=1e-9,outputFormat="csv",fileNamePrefix="reference");\ngetErrorString();\n')
 result=subprocess.run([tools['omc'],str(script)],cwd=scratch,capture_output=True,text=True,timeout=600)
 (out/'compiler.log').write_text(result.stdout+result.stderr)
 assert result.returncode==0 and (scratch/'reference_res.csv').exists(),'Reference simulation failed; inspect compiler.log'
 shutil.copy2(scratch/'reference_res.csv',out/'reference.csv')
 with (out/'reference.csv').open() as stream:rows=list(csv.DictReader(stream))
 assert rows and abs(float(rows[-1]['time'])-stop)<1e-6,'Reference did not reach requested stop time'
 sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
 proof={'status':'pass','actualExternalExecution':True,'class':cls,'stopTime':stop,'samples':len(rows),'csvSha256':sha(out/'reference.csv'),'scriptSha256':sha(script),'sourceSha256':sha(Path(tools['buildingsRoot'])/(cls.replace('.','/')+'.mo')),'scope':'Unmodified Buildings15 validation model executed independently; native value equivalence is checked separately.'}
 (out/'execution.json').write_text(json.dumps(proof,indent=2)+'\n');print(json.dumps(proof))
if __name__=='__main__':main()
