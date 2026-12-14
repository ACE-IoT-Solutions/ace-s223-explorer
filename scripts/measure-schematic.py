#!/usr/bin/env python3
"""Compare like-for-like physical water paths against the preserved research baseline."""
import hashlib
import json
import math
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'verification/layout-research'
artifact_path=OUT/'branched-final-artifacts.json'
artifact=json.loads(artifact_path.read_text())
scene=artifact['scene']
baseline=json.loads((OUT/'baseline.json').read_text())
water=[line for line in scene['lines'] if line['lineClass'].startswith('pipe-')]
expected={line['id'] for line in baseline['waterCircuit']['routes']}
assert {line['id'] for line in water}==expected
length=lambda path:sum(math.hypot(b['x']-a['x'],b['y']-a['y']) for a,b in zip(path,path[1:]))
for line in scene['lines']:
    assert len(line['path'])>=2,line['id']
    assert all(abs(b['x']-a['x'])<1e-8 or abs(b['y']-a['y'])<1e-8 for a,b in zip(line['path'],line['path'][1:])),line['id']
assert not scene['diagnostics'],scene['diagnostics']
pump=next(symbol for symbol in scene['symbols'] if symbol['id'].endswith(':chw-pump'))
frame=next(group for group in scene['groups'] if group['id'].endswith(':ahu'))
assert pump['x']+48<=frame['x'] or pump['x']>=frame['x']+frame['width'] or pump['y']+56<=frame['y'] or pump['y']>=frame['y']+frame['height']
water_length=sum(length(line['path']) for line in water)
continuations=[path for group in scene['groups'] for anchor in group['boundaryAnchors'] for path in anchor['memberPaths']]
sha=lambda path:hashlib.sha256(path.read_bytes()).hexdigest()
result={'scope':'Water comparison covers the same eight physical Scene.lines as baseline, excluding boundary continuations and observation leaders. Separate full-scene lengths include continuations, but not leaders. No globally optimal or crossing-free claim.',
 'modelSha256':sha(ROOT/'examples/branched-air-water.json'),'nativeCliSha256':sha(ROOT/'target/release/s223-cli'),'artifactSha256':sha(artifact_path),
 'baseline':{'width':baseline['dimensions']['width'],'height':baseline['dimensions']['height'],'area':baseline['dimensions']['area'],'waterLength':baseline['waterCircuit']['routeLength']},
 'after':{'width':scene['width'],'height':scene['height'],'area':scene['width']*scene['height'],'waterLength':water_length,'waterConnections':len(water),'physicalConnections':len(scene['lines']),'continuationPaths':len(continuations),'physicalAndContinuationLength':sum(length(line['path']) for line in scene['lines'])+sum(map(length,continuations)),'routeDiagnostics':len(scene['diagnostics']),'pump':{'x':pump['x'],'y':pump['y']},'ahuFrame':{key:frame[key] for key in ['x','y','width','height']}},
 'reductions':{'waterLengthFraction':1-water_length/baseline['waterCircuit']['routeLength'],'heightFraction':1-scene['height']/baseline['dimensions']['height'],'areaFraction':1-scene['width']*scene['height']/baseline['dimensions']['area']},
 'preserved':{'allEightOriginalWaterConnectionIds':True,'allPhysicalRoutesOrthogonalAndPresent':True,'pumpOutsidePhysicalAHU':True}}
(OUT/'final-metrics.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'waterLength':water_length,'height':scene['height'],'reductions':result['reductions']}))
