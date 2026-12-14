#!/usr/bin/env python3
"""Fresh per-project fourth-pass gates; retain each exact independent receipt."""
import argparse,concurrent.futures,hashlib,json,shutil,subprocess,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
 parser=argparse.ArgumentParser();parser.add_argument('--cli',type=Path,required=True);parser.add_argument('--output',type=Path,required=True);parser.add_argument('--workers',type=int,default=3);args=parser.parse_args()
 output=args.output.resolve();output.mkdir(parents=True,exist_ok=True)
 cli=args.cli.resolve(strict=True);captured=output/'generator-cli';shutil.copy2(cli,captured);args.cli=captured
 projects=[p for p in sorted((ROOT/'examples').glob('*.json')) if json.loads(p.read_text()).get('schema')=='pid-project-v1']
 def check(project):
  folder=output/project.stem;folder.mkdir(exist_ok=True)
  command=[sys.executable,str(ROOT/'scripts/check-generated-conformance.py'),'--cli',str(args.cli.resolve()),'--output',str(folder),str(project)]
  with (folder/'gate.log').open('w') as log:result=subprocess.run(command,stdout=log,stderr=subprocess.STDOUT,cwd=ROOT)
  if result.returncode:raise RuntimeError(f'{project.name}: failed; inspect {folder}/gate.log')
  matrix=json.loads((folder/'matrix.json').read_text());assert len(matrix)==1
  row=matrix[0];assert row['projectSha256']==sha(project)
  print(project.name+': fresh independent gates pass',flush=True);return row
 rows=[]
 with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as pool:
  jobs={pool.submit(check,p):p for p in projects}
  for job in concurrent.futures.as_completed(jobs):
   rows.append(job.result());(output/'matrix.json').write_text(json.dumps(sorted(rows,key=lambda r:r['project']),indent=2)+'\n')
 (output/'result.json').write_text(json.dumps({'status':'pass','projects':len(rows),'controls':sum(row['controlChecked'] for row in rows),'cliSha256':sha(args.cli.resolve()),'matrixSha256':sha(output/'matrix.json'),'allCurrentSourceAndCaptureHashesMatch':True,'scope':'Fresh captured current-schema source bytes, all generated artifacts, native vs TopBraid global-AF inference/findings, TopBraid/Jena S223 and Brick constraints, published CXF reader and actual Buildings Modelica translation. Jena validates constraints over the TopBraid closure; it is not an independent AF oracle.'},indent=2)+'\n')
if __name__=='__main__':main()
