from pathlib import Path
import json,re
out=Path(__file__).resolve().parent
summary=json.loads((out/'summary.json').read_text());source=json.loads((out/'source.json').read_text())
p=out/'review.md';text=p.read_text()
text=re.sub(r'complete Rust gate passes \d+ tests',f"complete Rust gate passes {summary['nativeTestTotals']['passed']} tests",text)
if all(name in summary['groups'] for name in ['baseline','candidate']):
 a,b=[summary['groups'][name]['medianMs'] for name in ['baseline','candidate']]
 for key,label in [('model','First visible model'),('checks','Model checks complete'),('hmi','First HMI'),('reading','First sampled reading')]:
  text=re.sub(r'\| '+label+r' \|[^\n]+',f'| {label} | {a[key]/1000:.2f} s | {b[key]/1000:.2f} s |',text)
 base,new=[summary['receipts'][name]['layoutEdit'] for name in ['baseline-1','candidate-1']]
 text=re.sub(r'took [\d.]+ s to return',f"took {base['elapsedMs']/1000:.2f} s to return",text)
 text=re.sub(r'refreshed views in [\d.]+ s',f"refreshed views in {new['elapsedMs']/1000:.2f} s",text)
 loads=[bound for group in summary['groups'].values() for bound in group['hostLoadOneMinuteRange']]
 text=re.sub(r'load ranged from [\d.]+ to [\d.]+ on',f'load ranged from {min(loads):.2f} to {max(loads):.2f} on',text)
text=re.sub(r'module is [\d,]+ bytes, with a measured gzip size of [\d,]+ bytes',f"module is {source['wasm']['bytes']:,} bytes, with a measured gzip size of {source['wasmGzipBytes']:,} bytes",text)
p.write_text(text)
