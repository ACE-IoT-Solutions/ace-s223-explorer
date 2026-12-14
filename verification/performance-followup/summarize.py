from pathlib import Path
import json,re,statistics
out=Path(__file__).resolve().parent
receipts={p.stem:json.loads(p.read_text()) for p in out.glob('baseline-*.json') if p.stem!='baseline-engine'}
receipts.update({p.stem:json.loads(p.read_text()) for p in out.glob('candidate-*.json')})
groups={}
for prefix in ['baseline','candidate']:
 samples=[v for k,v in receipts.items() if k.startswith(prefix+'-')]
 if not samples:continue
 groups[prefix]={'samples':len(samples),'medianMs':{key:statistics.median(v['milestones'][key] for v in samples) for key in ['model','checks','hmi','reading']},'identities':sorted({i for v in samples for i in v['wasmIdentities']}),'hostLoadOneMinuteRange':[min(v['host']['loadBefore'][0] for v in samples),max(v['host']['loadAfter'][0] for v in samples)]}
if len([k for k in receipts if k.startswith('candidate-')]) == 3:
 expected=json.loads((out/'source.json').read_text())['wasm']['wasmSha256']
 assert groups['candidate']['identities']==[expected], 'Candidate receipts must all match the final binary'
native=out/'rust-gate-final.log'
counts=[tuple(map(int,m)) for m in re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',native.read_text())] if native.exists() else []
value={'groups':groups,'nativeTestTotals':{'passed':sum(v[0] for v in counts),'failed':sum(v[1] for v in counts),'ignored':sum(v[2] for v in counts)},'receipts':receipts,'hostCaveat':'Local observations, not a controlled speed guarantee. External host load is retained per sample.'}
(out/'summary.json').write_text(json.dumps(value,indent=2)+'\n')
print(json.dumps({k:v for k,v in value.items() if k!='receipts'},indent=2))
