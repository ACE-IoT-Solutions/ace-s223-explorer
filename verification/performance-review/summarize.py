"""Summarize bounded performance evidence; keep timings and work counts separate."""
from pathlib import Path
import json,re,statistics,hashlib
OUT=Path(__file__).resolve().parent
ROOT=OUT.parents[1]
read=lambda p:json.loads((OUT/p).read_text())
rows={kind:[read(f'{kind}-{i}.json') for i in [1,2,3]] for kind in ['baseline','candidate']}
current=json.loads((ROOT/'web/pkg/engine-build.json').read_text())
old=read('baseline-engine.json')
for kind in rows:
 for row in rows[kind]:
  assert row['errors']==[]
  assert row['wasmIdentities']==[(old if kind=='baseline' else current)['wasmSha256']]
stats={kind:{key:{'medianSeconds':statistics.median(r['milestones'][key]/1000 for r in runs),'rangeSeconds':[min(r['milestones'][key]/1000 for r in runs),max(r['milestones'][key]/1000 for r in runs)]} for key in ['model','checks','hmi','reading']} for kind,runs in rows.items()}
mem=read('linear-memory.json')['rows']
load=[r['host'][when][0] for runs in rows.values() for r in runs for when in ['loadBefore','loadAfter']]
query_count=lambda p:int(re.search(r'(\d+) distinct SPARQL', (OUT/p).read_text())[1])
get_native=lambda p:[tuple(map(int,x)) for x in re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',(OUT/p).read_text())]
native=get_native('rust-tests.log')
result={
 'scope':'Solo performance review. Three alternating cold browser runs per build on the same host/fixture. Severe concurrent host load; timing medians are observations, not a controlled speed guarantee. WASM memory is linear-memory high-water mark, not process RSS.',
 'baseline':old,'candidate':current,'coldBrowserRunsPerBuild':3,'coldBrowser':stats,
 'host':{'logicalCPUs':rows['baseline'][0]['host']['cpuCount'],'oneMinuteLoadRange': [min(load),max(load)],'otherWorkNotStopped':True},
 'queryRecords':{'before':query_count('semantic-before.log'),'after':query_count('semantic-after.log')},
 'memoryMiB':{r['label']:{'afterCompile':r['afterCompileLinearBytes']/1024**2,'afterGeneration':r['afterGenerationLinearBytes']/1024**2} for r in mem},
 'layoutEdit':{kind:{'elapsedSeconds':rows[kind][-1]['layoutEdit']['elapsedMs']/1000,'physicalRuns':rows[kind][-1]['layoutEdit']['physicalRuns']} for kind in rows},
 'repeatedRun':{'before':read('worker-before.json'),'after':read('worker-after.json'),'note':'Individual 600-second repeat-run probes from the same earlier c3b module, isolating idle-worker retention; timings are not a controlled benchmark.'},
 'validation':{'nativePassed':sum(r[0] for r in native),'nativeFailed':sum(r[1] for r in native),'nativeIgnored':sum(r[2] for r in native),'frontendPassed':60,'workspaceBrowserPassed':read('browser-results.json')['stats']['expected'],'workspaceBrowserUnexpected':read('browser-results.json')['stats']['unexpected'],'learningBrowserPassed':read('learning-browser-results.json')['stats']['expected'],'learningBrowserUnexpected':read('learning-browser-results.json')['stats']['unexpected'],'nativeWasmReferenceParity':read('wasm/reference.json')['fullSimulationTraceParity'],'nativeWasmBranchedParity':read('wasm/branched.json')['nativeParity'],'semanticBeforeAfter':read('compile-parity.json'),'datasetBeforeAfter':read('dataset-parity.json')},
 'remainingPriorities':['Keep physical runs when only native editor geometry changes; use native execution dependencies, never frontend guesses.','Generate the requested native layer before unrequested CDL/Brick/analytics artifacts and simulation admission, retaining honest pending manifests and lineage.','Profile per-layer transient allocations: candidate still reaches about501MiB linear memory.','Verify candidate transport compression in the actual deployment; local preview sends37109406WASM bytes without Content-Encoding.'],
 'finalWorkerProbe':read('worker-final.json'),'workerRequestIsolation':read('worker-input-isolation.json'),'separateCorrectnessReproduction':'blank-focus-review.md',
 'notClaimed':['few-second HMI target met','production deployment','human source approval','global optimality or universal physical/standards conformance']}
assert result['validation']['nativeFailed']==0
assert result['validation']['workspaceBrowserPassed']==13 and result['validation']['workspaceBrowserUnexpected']==0
assert result['validation']['learningBrowserPassed']==5 and result['validation']['learningBrowserUnexpected']==0
(OUT/'summary.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'queryRecords':result['queryRecords'],'memoryMiB':result['memoryMiB'],'checks':result['validation']['nativePassed'],'browser':18},indent=2))
