#!/usr/bin/env python3
"""Publish selected immutable validation receipts without changing the historical archive."""
import argparse,hashlib,json,math
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
DEST=ROOT/'web/public/validation'
SOURCES={
 'shared-cdl.json':'verification/shared-cdl-0.1.2-2026-12-22/review.json',
 'dataset-performance.json':'verification/rust-quality-followup-2026-12-22/browser-performance.json',
 'rust-quality.json':'verification/rust-quality-followup-2026-12-22/review.json',
 'retained-runtime.json':'verification/rust-quality-followup-2026-12-22/retained-runtime/result.json',
 'communications-rust.json':'verification/communications-rust-review-2026-12-21/review.json',
 'pedagogy.json':'verification/pedagogy-review-2026-12-20/acceptance.json',
 'thermal-coupling.json':'verification/thermal-coupling-2026-12-15/result.json',
 'thermal-coupling-wasm.json':'verification/thermal-coupling-2026-12-15/wasm-parity.json',
 'thermal-envelope.json':'verification/thermal-envelope-2026-12-15/result.json',
 'thermal-envelope-wasm.json':'verification/thermal-envelope-2026-12-15/wasm-parity.json',
 'models.json':'verification/performance-generation-2026-12-14/artifact-replay-final.json',
 'controls.json':'verification/obc-benchmarks-2026-12-14/result.json',
 'control-provenance.json':'verification/obc-benchmarks-2026-12-14/provenance.json',
 'rooms.json':'verification/building-validation-2026-12-14/rooms/result.json',
 'room-provenance.json':'verification/building-validation-2026-12-14/provenance.json',
 'room-wasm.json':'verification/building-validation-2026-12-14/wasm-parity.json',
 'building-admission.json':'verification/building-validation-2026-12-14/vdi/result.json',
 'negative-controls.json':'verification/building-validation-2026-12-14/negative-controls/result.json',
 'closed-loop.json':'verification/building-validation-2026-12-14/closed-loop-result.json',
 'browser-medians.json':'verification/communications-rust-review-2026-12-21/browser-medians.json',
 'published-ci.json':'verification/publish-2026-12-13/ci-workflows.json',
}
def load(path):return json.loads((ROOT/path).read_text())
def encode(value):return (json.dumps(value,indent=2,sort_keys=True,allow_nan=False)+'\n').encode()
def package():
 data={key:load(path) for key,path in SOURCES.items()}
 rooms=data['rooms.json'];controls=data['controls.json'];vdi=data['building-admission.json'];wasm=data['room-wasm.json'];faults=data['closed-loop.json'];models=data['models.json'];negative=data['negative-controls.json']
 if rooms['status']!='pass' or controls['status']!='pass' or wasm['status']!='pass':raise ValueError('Passing room/control receipts are required; revise the validation page for changed outcomes')
 if not all([rooms['cases'],controls['results'],models['cases'],vdi['results'],wasm['checks'],negative['negativeControls']]):raise ValueError('Empty evidence cannot establish validation')
 if wasm['nativeReceiptSha256']!=hashlib.sha256((ROOT/SOURCES['rooms.json']).read_bytes()).hexdigest() or wasm['nativeCliSha256']!=rooms['cliSha256']:raise ValueError('Room/WASM receipts do not identify the same captured run')
 if {(r['case'],r['cadence']) for r in wasm['checks']}!={(case,cadence) for case in rooms['cases'] for cadence in ['dt60','dt30','dt15','dt1']}:raise ValueError('Room/WASM case coverage differs')
 if any(r['referenceStatus']!='pass' for r in vdi['results'].values()):raise ValueError('External building references have not passed')
 if vdi['wholeBuildingValidated'] or vdi['status']!='blocked' or any(r['nativeBuildingBenchmarkPass'] or r['nativeStatus']!='blocked' for r in vdi['results'].values()):raise ValueError('Building support changed; review page scope before packaging')
 if any(not r['pass'] for r in rooms['cases'].values()) or any(not r['fullNativeArtifactEqual'] or not r['fullWasmArtifactEqual'] for r in models['cases']):raise ValueError('Incomplete physical/model result')
 if any(not r['completePhysicalResultEqual'] for r in wasm['checks']) or not faults['allFullSimulationResultsMatch'] or not faults['allBoundObservationSeriesMatch'] or not faults['allAparOutcomesMatch']:raise ValueError('Incomplete runtime parity')
 if negative['status']!='pass' or any(not r['detected'] for r in negative['negativeControls'].values()):raise ValueError('Wrong-physics controls were not detected')
 if any(r['status']!='pass' or not r['freshModelicaExactDiscretePass'] for r in controls['results'].values()):raise ValueError('Incomplete independent control verification')
 legacy=load('web/public/evidence/manifest.json')['currentIndependentPhysics']
 reference=load('verification/followups/third-pass-simulation/independent-current-reference/result.json')
 if not reference['fullCaseSet'] or not reference['allIndependentModelicaBalanceAndSteadyChecksPass'] or reference['nativeCliSha256']!=legacy['nativeCliSha256']:raise ValueError('Historical independent physics does not match its captured summary')
 review=load('data/validation-review.json')
 thermal=data['thermal-envelope.json'];thermal_wasm=data['thermal-envelope-wasm.json']
 if thermal['status']!='pass' or thermal_wasm['status']!='pass' or thermal['wholeBuildingValidated'] or thermal['hvacCoupled'] or thermal_wasm['wholeBuildingValidated'] or thermal_wasm['hvacCoupled'] or thermal['scope']!='standalone-linear-sensible-room-envelope':raise ValueError('Thermal envelope scope changed; review the page before packaging')
 if thermal['criteria']!={'referenceError60sK':0.02,'publishedHourlyErrorK':0.15,'energyResidualJ':0.05,'minimumRefinementRatio':1.6}:raise ValueError('Thermal acceptance criteria changed; review the page before packaging')
 if set(thermal['cases'])!={'TestCase1','TestCase2'} or any(r['status']!='pass' or set(r['cadences'])!={'300','150','60','30'} for r in thermal['cases'].values()):raise ValueError('Incomplete thermal envelope evidence')
 if thermal_wasm['nativeReceiptSha256']!=hashlib.sha256((ROOT/SOURCES['thermal-envelope.json']).read_bytes()).hexdigest() or thermal_wasm['nativeCliSha256']!=thermal['nativeCliSha256']:raise ValueError('Thermal envelope runtime receipts differ')
 if len(thermal_wasm['checks'])!=8 or {(r['case'],str(r['timestepSeconds'])) for r in thermal_wasm['checks']}!={(case,dt) for case in thermal['cases'] for dt in ['300','150','60','30']} or any(not r['completeThermalResultEqual'] for r in thermal_wasm['checks']):raise ValueError('Incomplete thermal runtime comparison')
 for case in thermal['cases'].values():
  if case['negativeControl']['maximumHourlyMeanErrorK']<=thermal['criteria']['referenceError60sK']*10:raise ValueError('Thermal wrong-physics check was not detected')
  for dt,run in case['cadences'].items():
   if any(not math.isfinite(value) for value in run.values()):raise ValueError('Thermal envelope evidence contains nonfinite values')
   if run['hoursCompared']!=1440 or run['publishedHoursCompared']!=72 or run['maximumPublishedHourlyErrorK']>=thermal['criteria']['publishedHourlyErrorK'] or max(abs(run['globalEnergyResidualJ']),run['maximumNodeEnergyResidualJ'])>=thermal['criteria']['energyResidualJ'] or (int(dt)<=60 and max(run['maximumHourlyMeanErrorK'],run['maximumPointErrorK'])>=thermal['criteria']['referenceError60sK']):raise ValueError('Thermal envelope acceptance failed')
 status={**review,'wholeBuildingValidated':False,'referencePhysics':{key:legacy[key] for key in ['caseCount','reference15sMaximumAllNodeErrorC','regulatedContinuousVsSampledMaximumErrorC','targetC','unreachableTargetC']},'models':{'examples':len(models['cases']),'wasmSha256':models['wasmSha256']},'controls':{'families':len(controls['results']),'signals':sum(r['publishedVariables'] for r in controls['results'].values()),'publishedValues':sum(r['publishedSamples'] for r in controls['results'].values()),'buildingsVersion':controls['buildingsVersion']},'rooms':{'cases':len(rooms['cases']),'runtimeComparisons':len(wasm['checks']),'maximumError15sK':max(r['errorsK']['dt15'] for r in rooms['cases'].values()),'maximumError1sK':max(r['errorsK']['dt1'] for r in rooms['cases'].values()),'wasmSha256':wasm['wasmSha256']},'faults':{'scenarios':faults['cases']},'building':{'externalReferenceCases':len(vdi['results']),'nativePassed':sum(r['nativeBuildingBenchmarkPass'] for r in vdi['results'].values()),'nativeBlocked':sum(r['nativeStatus']=='blocked' for r in vdi['results'].values())}}
 status['thermalEnvelope']={'cases':len(thermal['cases']),'runtimeComparisons':len(thermal_wasm['checks']),'maximumHourlyMeanError60sK':max(c['cadences']['60']['maximumHourlyMeanErrorK'] for c in thermal['cases'].values()),'maximumHourlyMeanError30sK':max(c['cadences']['30']['maximumHourlyMeanErrorK'] for c in thermal['cases'].values()),'capturedOn':'2026-12-15','hvacCoupled':False}
 coupled=data['thermal-coupling.json'];coupled_wasm=data['thermal-coupling-wasm.json']
 if coupled['status']!='pass' or coupled_wasm['status']!='pass' or not coupled['hvacCoupled'] or not coupled_wasm['hvacCoupled'] or coupled['wholeBuildingValidated'] or coupled_wasm['wholeBuildingValidated'] or coupled['scope']!='coupled-sensible-room-air-and-explicit-thermal-mass':raise ValueError('Coupled thermal scope changed; review the page before packaging')
 if coupled['criteria']!={'temperature15sK':0.1,'temperature1sK':0.01,'energyResidualJ':0.001,'minimumRefinementRatio':1.7} or set(coupled['cases'])!={'mass-and-ventilation','off-grid-gain','interzone-exchange'}:raise ValueError('Coupled thermal case/criteria changed')
 if coupled_wasm['nativeReceiptSha256']!=hashlib.sha256((ROOT/SOURCES['thermal-coupling.json']).read_bytes()).hexdigest() or coupled_wasm['nativeCliSha256']!=coupled['nativeCliSha256']:raise ValueError('Coupled thermal receipts identify different runs')
 if len(coupled_wasm['checks'])!=12 or {(r['case'],str(r['timestepSeconds'])) for r in coupled_wasm['checks']}!={(case,dt) for case in coupled['cases'] for dt in ['60','30','15','1']} or any(not r['completePhysicalResultEqual'] for r in coupled_wasm['checks']):raise ValueError('Coupled thermal runtime coverage differs')
 for case in coupled['cases'].values():
  if case['status']!='pass' or not case['projectRdfEqual'] or set(case['cadences'])!={'60','30','15','1'} or not math.isfinite(case['oracleEnergyResidualJ']) or case['oracleEnergyResidualJ']>=0.001:raise ValueError('Incomplete coupled thermal reference checks')
  for dt,run in case['cadences'].items():
   if any(not math.isfinite(value) for value in run.values()) or run['samples']!=121 or run['comparisons']!=363 or run['maximumEnergyResidualJ']>=0.001 or (int(dt)<=15 and run['maximumTemperatureErrorK']>=(0.01 if dt=='1' else 0.1)):raise ValueError('Coupled thermal acceptance failed')
 status['coupledThermal']={'cases':len(coupled['cases']),'runtimeComparisons':len(coupled_wasm['checks']),'maximumError15sK':max(c['cadences']['15']['maximumTemperatureErrorK'] for c in coupled['cases'].values()),'maximumError1sK':max(c['cadences']['1']['maximumTemperatureErrorK'] for c in coupled['cases'].values()),'capturedOn':'2026-12-15'}
 pedagogy=data['pedagogy.json']
 if pedagogy['status'] not in ['pending','pass'] or pedagogy['humanLearningValidated'] or pedagogy['independentPhysicalValidation'] or pedagogy['publishedVerification'] or pedagogy['scope']!='local-functional-learning-workflows':raise ValueError('Pedagogy scope requires review')
 if pedagogy['status']=='pass' and (any(row['status']!='pass' or row['passed']<1 for row in pedagogy['browser'].values()) or pedagogy['browser']['productionBasePath']['basePath']!='/ace-s223-explorer/'):raise ValueError('Pedagogy browser acceptance is incomplete')
 status['pedagogy']={key:pedagogy[key] for key in ['status','capturedOn','runningExample','browser']}
 followup=data['communications-rust.json'];timings=data['browser-medians.json']
 if followup['scope']!='local-communications-and-runtime-review' or followup['humanLearningValidated'] or followup['independentPhysicalValidation'] or followup['publishedVerification'] or followup['planComplete']:raise ValueError('Communications/runtime scope requires review')
 if followup['status'] not in ['pending','pass']:raise ValueError('Unknown communications/runtime status')
 if followup['status']=='pass' and (any(r['status']!='pass' or r['failed'] or r['passed']<1 for r in followup['browser'].values()) or followup['browser']['productionBasePath']['basePath']!='/ace-s223-explorer/'):raise ValueError('Communications/runtime browser acceptance incomplete')
 if followup['status']=='pass':
  for row in followup['browser'].values():
   report_path=(ROOT/row['report']).resolve()
   if not report_path.is_relative_to(ROOT/'verification/communications-rust-review-2026-12-21'):raise ValueError('Communications/runtime report outside reviewed evidence')
   raw=report_path.read_bytes();stats=json.loads(raw)['stats']
   if hashlib.sha256(raw).hexdigest()!=row['reportSha256'] or stats['unexpected'] or stats['flaky'] or stats['expected']!=row['passed'] or stats['skipped']!=row['skipped']:raise ValueError('Communications/runtime captured browser report differs')
 if timings['scope']!='local-browser-engine-comparison' or timings['independentPhysicalValidation'] or timings['publishedVerification'] or len(timings['runs']['before'])!=3 or len(timings['runs']['after'])!=3:raise ValueError('Performance evidence scope requires review')
 for phase in ['before','after']:
  if timings[phase]['pageErrors'] or len(timings[phase]['runtimeWasmIdentities'])!=1 or any(not math.isfinite(timings[phase][key]) or timings[phase][key]<=0 for key in ['hmiMs','completedSimulationMs','renameHmiMs']):raise ValueError('Incomplete browser timing evidence')
 if timings['after']['runtimeWasmIdentities']!=[followup['wasmSha256']]:raise ValueError('Timing and communications builds differ')
 status['communicationsRust']={key:followup[key] for key in ['status','capturedOn','browser','nativeTests','frontendTests','openItems']}
 status['browserPerformance']={'capturedOn':timings['capturedOn'],'after':{key:timings['after'][key] for key in ['hmiMs','completedSimulationMs','renameHmiMs']}}
 quality=data['rust-quality.json'];retained=data['retained-runtime.json']
 if quality['scope']!='worker-dataset-lifecycle-and-rdf-boundaries' or quality['humanLearningValidated'] or quality['independentPhysicalValidation'] or quality['publishedVerification'] or quality['planComplete']:raise ValueError('Rust quality follow-up scope requires review')
 if quality['status'] not in ['pending','pass'] or quality['workerProtocolRevision']!=9 or not quality['rdfPedanticClean'] or quality['remainingHandwrittenWarnings']<1:raise ValueError('Rust quality acceptance scope changed')
 if quality['status']=='pass':
  if retained['status']!='pass' or retained['wasmSha256']!=quality['wasmSha256'] or retained['independentPhysicalValidation'] or retained['publishedVerification'] or set(retained['lifecycle'])!={'boundedCapacity','explicitRelease','staleHandleRejected','foreignSessionRejected','malformedCallRejected','invalidRdfDiagnosticContractPreserved'} or not all(retained['lifecycle'].values()):raise ValueError('Retained dataset runtime evidence incomplete')
  if {row.get('operation') for row in retained['checks']}!={'generate_workspace_layer','workspace_manifests','inspect_guideline36','simulate_from_graph','native-physical-and-series'} or any(not row.get('completeStatelessResultEqual',row.get('completePhysicalAndSeriesEqual',False)) for row in retained['checks']):raise ValueError('Retained dataset operation coverage incomplete')
  for row in quality['browser'].values():
   report_path=(ROOT/row['report']).resolve()
   if not report_path.is_relative_to(ROOT/'verification/rust-quality-followup-2026-12-22'):raise ValueError('Retained dataset browser report outside reviewed evidence')
   raw=report_path.read_bytes();stats=json.loads(raw)['stats']
   if row['status']!='pass' or row['failed'] or row['passed']<1 or hashlib.sha256(raw).hexdigest()!=row['reportSha256'] or stats['unexpected'] or stats['flaky'] or stats['expected']!=row['passed'] or stats['skipped']!=row['skipped']:raise ValueError('Retained dataset captured browser report differs')
  if quality['browser']['productionBasePath']['basePath']!='/ace-s223-explorer/':raise ValueError('Retained dataset production path unchecked')
 dataset_perf=data['dataset-performance.json']
 if dataset_perf['scope']!='local-whole-production-build-comparison' or dataset_perf['independentPhysicalValidation'] or dataset_perf['publishedVerification']:raise ValueError('Dataset performance scope requires review')
 for phase in ['before','after']:
  if len(dataset_perf['runs'][phase])!=3 or dataset_perf[phase]['pageErrors'] or len(dataset_perf[phase]['runtimeWasmIdentities'])!=1:raise ValueError('Dataset performance capture incomplete')
  for key in ['hmiMs','completedSimulationMs','renameHmiMs']:
   if not math.isfinite(dataset_perf[phase][key]) or dataset_perf[phase][key]<=0:raise ValueError('Dataset performance timing invalid')
 if dataset_perf['after']['runtimeWasmIdentities']!=[quality['wasmSha256']]:raise ValueError('Dataset performance build differs from reviewed runtime')
 status['rustQuality']={key:quality[key] for key in ['status','capturedOn','workerProtocolRevision','nativeTests','frontendTests','rdfPedanticClean','remainingHandwrittenWarnings','browser','openItems']}
 status['rustQuality']['performance']={key:dataset_perf[key] for key in ['capturedOn','before','after','interpretation']}
 shared=data['shared-cdl.json']
 if shared['scope']!='local-shared-CDL-package-crossing-update' or shared['humanLearningValidated'] or shared['independentPhysicalValidation'] or shared['publishedVerification']:raise ValueError('Shared CDL capture scope requires review')
 if shared['status'] not in ['pending','pass']:raise ValueError('Unknown shared CDL capture status')
 current=load('web/package.json')['dependencies']
 if set(shared['packages'])!={'@ace-iot/cdl-diagram','@ace-iot/cdl-diagram-vue','@ace-iot/cdl-inspector'} or any(current.get(name)!=version for name,version in shared['packages'].items()):raise ValueError('Shared CDL capture package pins differ')
 if shared['status']=='pass':
  if shared['visualReceipt']!='verification/shared-cdl-0.1.2-2026-12-22/pixels/result.json':raise ValueError('Shared CDL visual receipt outside selected capture')
  if shared['lockSha256']!=hashlib.sha256((ROOT/'web/package-lock.json').read_bytes()).hexdigest():raise ValueError('Shared CDL lock identity differs')
  visual=load(shared['visualReceipt'])
  if visual['status']!='pass' or visual['errors'] or len(visual['checks'])!=24 or any(not check['pass'] for check in visual['checks']) or visual['packages']!={name.removeprefix('@ace-iot/'):version for name,version in shared['packages'].items() if name!='@ace-iot/cdl-inspector'}:raise ValueError('Shared CDL visual evidence incomplete')
  negative=load('verification/shared-cdl-0.1.2-2026-12-22/negative-control/result.json')
  if negative['status']!='fail' or len(negative['checks'])!=24 or sum(check['pass'] for check in negative['checks'])!=12 or negative['packages']!={'cdl-diagram':'0.1.1','cdl-diagram-vue':'0.1.1'}:raise ValueError('Shared CDL old-package control differs')
  if set(shared['browser'])!={'root','productionBasePath'} or shared['browser']['productionBasePath']['basePath']!='/ace-s223-explorer/':raise ValueError('Shared CDL browser coverage incomplete')
  for row in shared['browser'].values():
   path=(ROOT/row['report']).resolve()
   if not path.is_relative_to(ROOT/'verification/shared-cdl-0.1.2-2026-12-22'):raise ValueError('Shared CDL report outside selected capture')
   raw=path.read_bytes();stats=json.loads(raw)['stats']
   if hashlib.sha256(raw).hexdigest()!=row['reportSha256'] or stats['expected']!=5 or stats['unexpected'] or stats['flaky'] or stats['skipped']:raise ValueError('Shared CDL browser evidence incomplete')
 status['sharedCdl']={key:shared[key] for key in ['status','capturedOn','packages']}
 output={key:(ROOT/source).read_bytes() for key,source in SOURCES.items()};output['status.json']=encode(status)
 manifest={'scope':'Selected captured summary receipts, not a new validation run or certification of the currently served module. Original full captures remain in the repository.','files':[{'path':name,'source':SOURCES.get(name,'data/validation-review.json + captured receipts'),'sha256':hashlib.sha256(raw).hexdigest(),'bytes':len(raw)} for name,raw in sorted(output.items())]}
 output['manifest.json']=encode(manifest)
 return output

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');args=p.parse_args();expected=package();actual={str(p.relative_to(DEST)):p.read_bytes() for p in DEST.rglob('*') if p.is_file()} if DEST.exists() else {}
 if args.check:
  drift=[n for n in sorted(expected.keys()|actual.keys()) if expected.get(n)!=actual.get(n)]
  if drift:raise SystemExit('Validation page evidence drift: '+', '.join(drift))
  print('Validation status and selected receipts match their source captures')
 else:
  if actual.keys()-expected.keys():raise SystemExit('Unexpected files in validation evidence; review before removing')
  for name,raw in expected.items():path=DEST/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(raw)
  print('Packaged',len(expected),'validation status/evidence files')
if __name__=='__main__':main()
