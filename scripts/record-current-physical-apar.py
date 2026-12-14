#!/usr/bin/env python3
"""Archive the maintained real-controller scenarios and thermal-instability pair."""
import argparse,gzip,hashlib,json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def main():
 p=argparse.ArgumentParser(description=__doc__)
 p.add_argument('--closed-loop',type=Path,required=True)
 p.add_argument('--instability',type=Path,default=ROOT/'target/apar-physical-instability')
 p.add_argument('--output',type=Path,required=True)
 a=p.parse_args();out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
 for name in ['projects','cases']:(out/name).mkdir(exist_ok=True)
 fixture=json.loads((ROOT/'verification/fixtures/fourth-closed-loop-cases.json').read_text())['cases']
 receipt=json.loads((a.closed_loop/'result.json').read_text())
 assert receipt['cases']==16 and receipt['unchangedRealControllers'] and receipt['noPerFaultPhysicalOrThresholdTuning']
 for file,expected in receipt['sourceHashes'].items():assert sha(ROOT/file)==expected,file
 for file in json.loads((a.closed_loop/'manifest.json').read_text())['files']:
  assert sha(a.closed_loop/file['path'])==file['sha256'],file['path']
 rows=[]
 def archive(case_id,record,project_bytes):
  assert len(record['evaluation']['results'])==28
  assert [r['ruleNumber']for r in record['evaluation']['results']]==list(range(1,29))
  semantic=record['semantic'];assert semantic['complete'] and semantic['applicable'] and semantic['conforms'] and not semantic['issues']
  assert len(record['instances'])==1 and len(record['instances'][0]['bindings'])==10
  assert abs(record['trace']['combinedEnergyBalanceResidualJ'])<1e-3
  project=out/'projects'/f'{case_id}.json';project.write_bytes(project_bytes)
  trace=out/'cases'/f'{case_id}.json.gz';trace.write_bytes(gzip.compress(json.dumps(record,separators=(',',':'),allow_nan=False).encode(),mtime=0))
  rows.append({'id':case_id,'sourceProjectSha256':sha(project),'tracePath':str(trace.relative_to(out)),
               'traceSha256':sha(trace),'allRuleOutcomes':record['evaluation']['results'],
               'samples':len(record['trace']['samples'])})
 for case in fixture:
  name=case['id'];folder=a.closed_loop/name
  record=json.loads(gzip.decompress((folder/'result.json.gz').read_bytes()))
  request=json.loads((folder/'request.json').read_text())
  base=json.loads((ROOT/f"examples/{case['request']}.json").read_text())
  assert request=={**base,**case['overrides']}
  outcomes=record['evaluation']['results']
  assert sorted(r['ruleNumber']for r in outcomes if r['state']=='fault')==case['expectedFaultRules'],name
  assert all(r['mode']==case['expectedMode']for r in outcomes),name
  data=(ROOT/f"examples/{case['project']}.json").read_bytes()
  archive(name,dict(project=json.loads(data),request=request,instances=record['instances'],
                    evaluation=record['evaluation'],trace=record['simulation']['result'],semantic=record['simulation']['semantic']),data)
 for name,state in [('healthy','healthy'),('unstable','fault')]:
  record=json.loads((a.instability/f'{name}.json').read_text())
  assert record['evaluation']['results'][27]['state']==state
  assert record['evaluation']['results'][27]['applicability']=='applicable'
  archive('thermal-'+name,record,(json.dumps(record['project'],indent=2)+'\n').encode())
 assert len(rows)==18 and len({r['id']for r in rows})==18
 report={'schema':'current-physical-apar-v1','scope':'16 reviewed unchanged-controller fault/operating scenarios plus two actual thermal-feedback rule28 cases; no claim of physical witnesses for every rule.',
         'recorderSha256':sha(Path(__file__)),'closedLoopReceiptSha256':sha(a.closed_loop/'result.json'),
         'cases':rows}
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n')
 print('Archived 18 current real-controller physical scenarios with all28 outcomes and explicit coverage limits')
if __name__=='__main__':main()
