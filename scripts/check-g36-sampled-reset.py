#!/usr/bin/env python3
"""Independent OMC oracle for a sampler clock coincident with PID reset."""
import argparse
import csv
import hashlib
import importlib.util
import json
from pathlib import Path
import shutil
import subprocess
ROOT=Path(__file__).resolve().parents[1]
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--output',type=Path,required=True);parser.add_argument('--native',type=Path,default=ROOT/'target/release/g36-tools');args=parser.parse_args()
    output=args.output.resolve();output.mkdir(parents=True,exist_ok=True)
    tools=json.loads((ROOT/'target/followup-tools/tool-paths.json').read_text());scratch=ROOT/'target/g36-reference/sampled-reset';scratch.mkdir(parents=True,exist_ok=True)
    source=ROOT/'crates/s223-g36/tests/fixtures/SamplerReset.mo';instance=scratch/'instance.json';q=json.dumps
    script=output/'execute.mos';script.write_text('setModelicaPath('+q(tools['modelicaRoot']+':')+'+getModelicaPath());\nloadModel(Modelica,{"4.1.0"});\nloadFile('+q(tools['buildingsRoot']+'/Buildings/package.mo')+');\nloadFile('+q(str(source))+');\nsimulate(SamplerReset,stopTime=30,numberOfIntervals=30,tolerance=1e-9,outputFormat="csv",fileNamePrefix="sampler-reset");\nwriteFile('+q(str(instance))+',getModelInstance(SamplerReset));\ngetErrorString();\n')
    run=subprocess.run([tools['omc'],str(script)],cwd=scratch,capture_output=True,text=True,timeout=180);(output/'compiler.log').write_text(run.stdout+run.stderr)
    assert run.returncode==0 and (scratch/'sampler-reset_res.csv').exists(),run.stdout+run.stderr
    shutil.copy2(scratch/'sampler-reset_res.csv',output/'reference.csv')
    spec=importlib.util.spec_from_file_location('importer',ROOT/'scripts/import-buildings-g36.py');module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    core=json.loads(subprocess.run([str(args.native),'core'],check=True,capture_output=True,text=True).stdout)
    document,_=module.import_instance(json.loads(instance.read_text()),core,'sampled-reset');(output/'document.json').write_text(json.dumps(document,indent=2)+'\n')
    request={'frames':[{'dt':0 if t==0 else 1,'time':t,'inputs':{}} for t in range(31)],'outputs':['pid.y','sampler.y']};(output/'request.json').write_text(json.dumps(request,indent=2)+'\n')
    run=subprocess.run([str(args.native),'run',str(output/'document.json'),str(output/'request.json')],check=True,capture_output=True,text=True);native=json.loads(run.stdout);(output/'native.json').write_text(json.dumps(native,indent=2)+'\n')
    rows={float(row['time']):row for row in csv.DictReader((output/'reference.csv').open())}
    checks=[]
    for time,expected in [(10,0.11),(20,0.21)]:
        for port,target in [('pid.y',0.2),('sampler.y',expected)]:
            actual=native[time][port];reference=float(rows[time][port]);assert abs(reference-target)<1e-9 and abs(actual-reference)<1e-9,(time,port,actual,reference,target)
            checks.append({'time':time,'port':port,'native':actual,'modelica':reference,'absoluteError':abs(actual-reference)})
    sha=lambda p:hashlib.sha256(Path(p).read_bytes()).hexdigest()
    result={'status':'pass','actualExternalExecution':True,'valueTolerance':1e-9,'timeToleranceSeconds':0,'sourceSha256':sha(source),'nativeExecutableSha256':sha(args.native),'referenceSha256':sha(output/'reference.csv'),'documentSha256':sha(output/'document.json'),'checks':checks,'scope':'Unmodified Buildings15 elementary blocks, all wiring imported from OMC typed AST; sampler captures continuous left limit before simultaneous PID reinitialization.'}
    (output/'result.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
if __name__=='__main__':main()
