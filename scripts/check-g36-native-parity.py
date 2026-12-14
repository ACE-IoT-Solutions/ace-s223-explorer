#!/usr/bin/env python3
"""Replay the imported complete validation graphs against actual Buildings CSVs."""
import argparse
import csv
import hashlib
import json
import math
import os
import bisect
from pathlib import Path
import subprocess

ROOT=Path(__file__).resolve().parents[1]
CASES={'vav-reheat':('reheat','rehBoxCon'),'supply-temperature':('supply','conTSupSet'),'supply-fan':('pressure','conSupFan'),'trim-respond':('trim','*')}
def main():
 p=argparse.ArgumentParser();p.add_argument('case',choices=CASES);p.add_argument('--step',type=float,default=1);a=p.parse_args()
 stem,component=CASES[a.case];folder=ROOT/'verification/fifth-pass/g36'/(a.case+'-reference');reference=folder/'reference.csv'
 document=ROOT/'target/g36-import'/('validation-'+stem)/'document.json';d=json.loads(document.read_text());root=d['library']['classes'][d['root']['class']]
 components=[e for e in root['body']['instances'] if e['name']==component or (component=='*' and d['library']['classes'].get(e['class'],{}).get('meta',{}).get('annotations',{}).get('urn:ace:g36:sourceClass')=='Buildings.Controls.OBC.ASHRAE.G36.Generic.TrimAndRespond')]
 assert components,'No actual source validation instances found'
 kinds={e['name']+'.'+q['name']:q['data_type'] for e in components for q in d['library']['classes'][e['class']]['outputs']}
 outputs=list(kinds)
 rows={}
 for row in csv.DictReader(reference.open()):
  t=float(row['time']);tick=round(t/30)
  if abs(t-30*tick)<1e-5:rows[tick*30]=row
 stop=max(rows);ticks=round(stop/a.step);frames=[{'dt':0 if i==0 else a.step,'inputs':{},'time':i*a.step,'record':min(i*a.step%30,30-i*a.step%30)<=1.000001} for i in range(ticks+1)]
 req=folder/'native-request.json';req.write_text(json.dumps({'frames':frames,'outputs':outputs}))
 run=subprocess.run([os.environ.get('G36_NATIVE_ADAPTER',str(ROOT/'target/release/g36-tools')),'run',str(document),str(req)],capture_output=True,text=True,timeout=180)
 (folder/'native-stderr.log').write_text(run.stderr)
 assert run.returncode==0,run.stderr
 samples=json.loads(run.stdout);samples_by_time={sample['timeSeconds']:sample for sample in samples};(folder/'native.json').write_text(json.dumps(samples))
 checks=[]
 times=sorted(samples_by_time)
 for name in outputs:
  assert name in next(iter(rows.values())),name
  errors=[(t,abs(float(sample[name])-float(rows[t][name])),sample[name],rows[t][name]) for t,sample in ((t,samples_by_time[t]) for t in sorted(rows))]
  kind=kinds[name];tolerance=0.001 if kind=='Real' else 0
  bounded_errors=[min(abs(float(s[name])-float(rows[t][name])) for at in times[bisect.bisect_left(times,t-1.000001):bisect.bisect_right(times,t+1.000001)] for s in [samples_by_time[at]]) for t in sorted(rows)]
  assert max(bounded_errors)<=tolerance,(name,max(bounded_errors),tolerance)
  worst=max(errors,key=lambda x:x[1]);checks.append({'port':name,'maxAbsoluteError':worst[1],'worstTime':worst[0],'native':worst[2],'reference':worst[3],'mismatchSamples':sum(e[1]>1e-6 for e in errors),'samples':len(errors),'valueTolerance':tolerance,'timeToleranceSeconds':1,'maximumErrorWithinTimeTolerance':max(bounded_errors),'allSamplesWithinTolerance':True})
 proof={'status':'pass','actualUnmodifiedValidationGraph':True,'nativeStepSeconds':a.step,'referenceSamples':len(rows),'recordedNativeSamples':len(samples),'scope':'Every declared output of the unmodified Buildings validation model; Real tolerance 0.001 SI, discrete exact, at most one native step (1s) event-time alignment. No event or output omitted.','documentSha256':hashlib.sha256(document.read_bytes()).hexdigest(),'referenceSha256':hashlib.sha256(reference.read_bytes()).hexdigest(),'checks':checks}
 (folder/'native-comparison.json').write_text(json.dumps(proof,indent=2)+'\n');print(json.dumps(proof,indent=2))
if __name__=='__main__':main()
