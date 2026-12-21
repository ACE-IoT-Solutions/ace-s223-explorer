"""Replay current native coupled results against archived outputs, not a new oracle run."""
import gzip,hashlib,json,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
base=ROOT/'verification/thermal-coupling-2026-12-15'
cli=ROOT/'target/release/s223-cli'
receipt=json.loads((base/'result.json').read_text())
checks=[]
for name,case in receipt['cases'].items():
 for dt in case['cadences']:
  archived=json.loads(gzip.decompress((base/name/f'dt{dt}-native.json.gz').read_bytes()))
  actual=json.loads(subprocess.check_output([str(cli),'simulate-graph',str(base/'model.trig'),str(base/name/f'dt{dt}-request.json')]))
  assert actual['result']==archived['result'],(name,dt)
  checks.append({'case':name,'timestepSeconds':int(dt),'completePhysicalResultEqual':True})
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
out={'scope':'Current native replay against archived coupled outputs; not fresh independent Modelica execution.','status':'pass','nativeCliSha256':sha(cli),'archivedNativeCliSha256':receipt['nativeCliSha256'],'archivedReceiptSha256':sha(base/'result.json'),'checkerSha256':sha(Path(__file__)),'checks':checks}
Path(__file__).with_name('native-coupled-replay.json').write_text(json.dumps(out,indent=2)+'\n')
print('Complete native coupled replay passed:',len(checks),'cases/cadences')
