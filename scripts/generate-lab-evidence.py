#!/usr/bin/env python3
"""Generate explicitly synthetic lab evidence bound to a recorded real APAR match."""
import argparse,json,hashlib,sys
from pathlib import Path
root=Path(__file__).resolve().parents[1]
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--source',type=Path,default=root/'verification/fourth-pass/generated-conformance/apar-instrumented-ahu/apar-instrumented-ahu/artifacts.json')
parser.add_argument('--manifest',type=Path,default=root/'verification/fourth-pass/c10-apar-fixtures.json')
parser.add_argument('--check',action='store_true')
args=parser.parse_args();src=args.source.resolve();d=json.loads(src.read_text());instance=d['fdd']['aparInstances'][0]
base={'supply':18,'setpoint':18,'mixed':25,'outdoor':30,'return':24,'heating':0,'cooling':.5,'damper':.2,'occupied':1,'fan':1}
asset=root/'web/public/models';names=[]; outputs={}
def write(path,text):
 outputs[path]=text
 if '--check' in sys.argv:
  if not path.exists() or path.read_text()!=text:raise SystemExit(f'Lab evidence drift: {path.relative_to(root)}')
 else:path.write_text(text)
for case,mixed in [('healthy',25),('mixed-air-high',35)]:
 vals={**base,'mixed':mixed};series=[{'propertyId':id,'unitIri':'http://qudt.org/vocab/unit/'+('DEG_C' if signal in ['supply','setpoint','mixed','outdoor','return'] else 'UNITLESS'),'samples':[{'timestamp':t,'value':vals[signal]} for t in [0,60,120,180]]} for signal,id in instance['bindings'].items()]
 p=asset/f'apar-lab-{case}.json';write(p,json.dumps(series,indent=2)+'\n');names.append(p)
p=asset/'apar-lab-parameters.json';write(p,json.dumps(json.loads((root/'web/src/data/apar-tutorial-parameters.json').read_text()),indent=2)+'\n');names.append(p)
p=asset/'apar-lab-missing.json';write(p,'[]\n');names.append(p)
manifest={'basis':'Explicitly synthetic teaching evidence, not a physical fault witness or field telemetry','bindingSource':str(src.relative_to(root)),'bindingSourceSha256':hashlib.sha256(src.read_bytes()).hexdigest(),'instance':instance,'files':[{ 'path':str(p.relative_to(root)),'sha256':hashlib.sha256(p.read_bytes()).hexdigest()} for p in names]};write(args.manifest,json.dumps(manifest,indent=2)+'\n')
print('Checked' if '--check' in sys.argv else 'Generated', '4 synthetic APAR files and source-bound manifest.')
