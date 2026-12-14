"""Reviewed authoring poses for shipped examples; never used by RDF generators."""
import argparse
import copy
import hashlib
import json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
HEATING={'heating-pump':(400,900),'chw-pump':(1100,900)}
INSTRUMENTED={**HEATING,'outdoor-temperature-sensor':(350,600),'return-temperature-sensor':(600,600),'mixed-temperature-sensor':(850,600)}
ECONOMIZER={'return-split':(100,550),'return-temperature-sensor':(20,780)}
POSES={
 'apar-instrumented-ahu':INSTRUMENTED,'apar-air-handling-system':INSTRUMENTED,
 'sequence-heating-cooling':HEATING,
 'sequence-fan-pressure':{'duct-static-pressure-sensor':(850,600),'chw-pump':(1100,900)},
 'sequence-supply-reset':{'zone-supply-split':(2600,300),'zone-return-merge':(2600,800),'zone-air-space':(2950,240),'zone-2-air-space':(2950,740)},
 'physical-air-handler-legacy':{'sensor':(810,420),'vav':(1430,240),'vav-damper':(1430,350),'zone-air-space':(1700,240),'valve':(640,800),'chw-pump':(810,800)},
 'system-only-air-handler':{'sensor':(810,660)},
 'economizer-dual-path':ECONOMIZER,'sequence-economizer':ECONOMIZER,
}
def apply_reviewed_layout(document,name=None):
 for node in document['equipment']:
  pose=POSES.get(name or document['project']['id'],{}).get(node['id'])
  if pose:node['layout']={'x':pose[0],'y':pose[1]}
 return document

def semantic(document):
 value=copy.deepcopy(document)
 for node in value['equipment']:node.pop('layout',None)
 return hashlib.sha256(json.dumps(value,sort_keys=True).encode()).hexdigest()

def main():
 parser=argparse.ArgumentParser();parser.add_argument('--check',action='store_true');args=parser.parse_args();rows=[]
 for path in sorted((ROOT/'examples').glob('*.json')):
  document=json.loads(path.read_text())
  if not isinstance(document,dict) or not document.get('equipment'):continue
  before=copy.deepcopy(document);apply_reviewed_layout(document,path.stem)
  assert semantic(before)==semantic(document)
  if args.check:assert before==document,f'{path.name}: reviewed poses are stale'
  elif before!=document:path.write_text(json.dumps(document,indent=2)+'\n')
  if path.stem in POSES:rows.append({'path':str(path.relative_to(ROOT)),'semanticInputsUnchanged':True,'sha256':hashlib.sha256(path.read_bytes()).hexdigest()})
 if not args.check:
  target=ROOT/'verification/third-pass/reviewed-layouts.json';target.parent.mkdir(parents=True,exist_ok=True);target.write_text(json.dumps(rows,indent=2)+'\n')
 print(f'{len(rows)} reviewed example layouts {"checked" if args.check else "applied"}; only equipment poses change.')
if __name__=='__main__':main()
