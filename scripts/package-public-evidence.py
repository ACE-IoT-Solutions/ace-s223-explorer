#!/usr/bin/env python3
"""Package a deterministic, explicit whitelist of captured public evidence."""
import argparse
import hashlib
import gzip
import html
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / 'web/public/evidence'
CORPUS = 'verification/followups/final-generated-conformance'
PHYSICS = 'verification/followups/independent-physics'
PHYSICS_CASES = ('reference-full-open', 'partial-valve', 'closed-valve', 'zero-conductance',
                 'reverse-heat', 'slow-storage-convergence', 'regulated-reference', 'unreachable-target')
CASES = ('apar-instrumented-ahu', 'branched-air-water', 'chilled-water-plant',
         'economizer-dual-path', 'hot-water-plant', 'sequence-economizer',
         'sequence-fan-pressure', 'sequence-heating-cooling', 'sequence-supply-reset',
         'single-duct-vav', 'system-only-air-handler', 'physical-air-handler-legacy')
# File names and extensions are deliberately enumerated: no directory copies,
# generated binaries, environment files, arbitrary manifest paths or endpoints.
BASE_FILES = ('project-input.json', 's223-asserted.ttl', 's223-inferred.ttl',
              's223-report.ttl', 'brick.ttl', 's223-inference-comparison.json',
              's223-findings-comparison.json')
ENGINE_FILES = ('result.json', 'report.ttl')
CONTROL_FILES = ('control.jsonld', 'control.mo', 'cxf-validation.log',
                 'buildings/result.json', 'buildings/compiler.log',
                 'buildings/compiler-results.txt', 'buildings/translate.mos')


def encoded(value):
    return (json.dumps(value, indent=2, sort_keys=True) + '\n').encode()


def load(path):
    return json.loads((ROOT / path).read_text())


def add_current_physics(add):
    """The current13C design is a new namespace, never a historical-file replacement."""
    source = 'verification/followups/third-pass-simulation/independent-current-reference'
    result, matrix, provenance, manifest = [load(f'{source}/{name}.json')
                                            for name in ('result', 'matrix', 'provenance', 'manifest')]
    if not (result['caseCount'] == 8 and result['fullCaseSet']
            and result['allIndependentModelicaBalanceAndSteadyChecksPass']):
        raise ValueError('Current independent physical execution is incomplete')
    if sorted(row['id'] for row in matrix) != sorted(PHYSICS_CASES):
        raise ValueError('Current independent case set differs from the whitelist')
    if result['provenanceSha256'] != hashlib.sha256((ROOT / source / 'provenance.json').read_bytes()).hexdigest():
        raise ValueError('Current independent provenance hash mismatch')
    cases = {case['id']: case for case in load(f'{source}/cases.json')}
    reference = cases['regulated-reference']
    if not (reference['targetC'] == 13 and reference['ratedWaterFlow'] == 0.8
            and reference['ratio'] == 6 and reference['durationSeconds'] == 14400):
        raise ValueError('Current evidence does not describe the explicit13C reference design')
    expected = {'ReferenceBalances.mo', 'cases.json', 'checker.py', 'result.json', 'matrix.json', 'provenance.json'}
    case_files = ['project-input.json']
    for step in (60, 30, 15):
        case_files += [f'request-dt{step}.json', f'native-dt{step}.json.gz', f'native-dt{step}.stderr.log']
    for precision in ('fine', 'coarse'):
        case_files += [f'Harness-{precision}.mo', f'execute-{precision}.mos',
                       f'compiler-{precision}.log', f'modelica-{precision}.csv.gz']
    expected.update(f'{case}/{name}' for case in PHYSICS_CASES for name in case_files)
    for case, suffix in [('large-conductance-limit', 'limit'), ('negative-missing-coil', 'broken'),
                         ('negative-leaking-closed-valve', 'leak')]:
        expected.update(f'{case}/{name}' for name in [f'Harness-{suffix}.mo', f'execute-{suffix}.mos',
                        f'compiler-{suffix}.log', f'modelica-{suffix}.csv.gz', 'result.json'])
    recorded = {row['path']: row for row in manifest['files']}
    if set(recorded) != expected or len(recorded) != 165:
        raise ValueError('Current physics manifest differs from the explicit165-file whitelist')
    for name in sorted(expected):
        raw = (ROOT / source / name).read_bytes()
        if recorded[name]['sha256'] != hashlib.sha256(raw).hexdigest() or recorded[name]['bytes'] != len(raw):
            raise ValueError(f'Current independent captured-file mismatch: {name}')
        add(f'{source}/{name}', f'current-physics/{name}', 'current-independent-physics')
    add(f'{source}/manifest.json', 'current-physics/manifest.json', 'current-independent-physics')
    by_case = {row['id']: row for row in matrix}
    if not (by_case['regulated-reference']['independentAndNativeRegulateWithoutSaturation']
            and by_case['unreachable-target']['independentAndNativeReportUnreachableTargetBySaturation']):
        raise ValueError('Current regulation and unreachable-target checks did not pass')
    for name, flag in [('negative-missing-coil', 'deliberatelyMissingCoilDetected'),
                       ('negative-leaking-closed-valve', 'deliberatelyLeakingClosedValveDetected')]:
        if not load(f'{source}/{name}/result.json')[flag]:
            raise ValueError(f'Current wrong-physics negative was not detected: {name}')
    wasm_source = 'verification/followups/third-pass-simulation/independent-current-wasm'
    wasm = None
    # A missing receipt is not a successful replay, and partial matrices are not published.
    if (ROOT / wasm_source / 'result.json').is_file():
        wasm = load(f'{wasm_source}/result.json')
        wasm_matrix = load(f'{wasm_source}/matrix.json')
        if not (wasm['cases'] == 8 and wasm['allFullNativeTracesMatch']
                and sorted(row['id'] for row in wasm_matrix) == sorted(PHYSICS_CASES)
                and all(row['fullNativeResultParity'] for row in wasm_matrix)
                and wasm['independentResultSha256'] == hashlib.sha256((ROOT / source / 'result.json').read_bytes()).hexdigest()
                and wasm['independentManifestSha256'] == hashlib.sha256((ROOT / source / 'manifest.json').read_bytes()).hexdigest()):
            raise ValueError('Current actual WASM replay does not match the captured independent corpus')
        for name in ('result.json', 'matrix.json'):
            add(f'{wasm_source}/{name}', f'current-physics/wasm/{name}', 'current-actual-wasm-replay')
    return {'caseCount': 8, 'targetC': 13, 'unreachableTargetC': by_case['unreachable-target']['unreachableTargetC'],
            'nativeCliSha256': result['nativeCliSha256'], 'provenanceSha256': result['provenanceSha256'],
            'omcVersion': provenance['version'], 'omcSha256': provenance['omcSha256'],
            'reference15sMaximumAllNodeErrorC': by_case['reference-full-open']['nativeTemperatureComparisons']['15']['maximumAbsoluteTemperatureErrorC'],
            'regulatedContinuousVsSampledMaximumErrorC': by_case['regulated-reference']['nativeTemperatureComparisons']['15']['maximumAbsoluteTemperatureErrorC'],
            'independentRegulatedFinalSupplyAirC': by_case['regulated-reference']['independentFinalSupplyAirC'],
            'nativeRegulatedFinalSupplyAirC': by_case['regulated-reference']['nativeFinalSupplyAirC'],
            'fullOpenIndependentFinalSupplyAirC': by_case['reference-full-open']['independentFinalSupplyAirC'],
            'wasmReplay': None if wasm is None else {'wasmSha256': wasm['wasmSha256'], 'cases': 8, 'allFullNativeTracesMatch': True},
            'scope': 'Captured explicitly resized13C design and independent MSL/Buildings execution. Steady reachability and conservation comparisons; measured continuous/sampled differences remain limits, not exact transient equivalence or installed calibration.'}


def package():
    output, records = {}, []

    def add(source, target, group):
        raw = (ROOT / source).read_bytes()
        if Path(source).suffix not in ('.json', '.jsonld', '.ttl', '.mo', '.mos', '.log', '.txt', '.csv', '.gz', '.py', '.md', '.svg'):
            raise ValueError(f'Unapproved evidence extension: {source}')
        # The selected fixtures and tool receipts never need a live quiz receiver.
        inspected = raw
        if source.endswith('.gz'):
            if not source.endswith(('.json.gz', '.csv.gz')) or raw[4:8] != bytes(4):
                raise ValueError(f'Unexpected compressed evidence: {source}')
            inspected = gzip.decompress(raw)
        if b'script.google.com' in inspected or b'BEGIN PRIVATE KEY' in inspected:
            raise ValueError(f'Private receiver/credential material in {source}')
        output[target] = raw
        records.append({'path': target, 'source': source, 'group': group,
                        'bytes': len(raw), 'sha256': hashlib.sha256(raw).hexdigest()})

    result, matrix, provenance = [load(f'{CORPUS}/{name}.json')
                                  for name in ('result', 'matrix', 'provenance')]
    actual = tuple(sorted(row['evidence'] for row in matrix))
    if actual != tuple(sorted(CASES)):
        raise ValueError(f'Corpus differs from explicit public whitelist: {actual}')
    controls = result.get('controlArtifactCount', result.get('controlsActuallyValidatedAndTranslated'))
    semantic_equivalence = result.get('allCompleteS223InferencesAndFindingsMatchNative', result.get('s223ExactInferenceAndFindingsEquivalent'))
    both_constraints = result.get('allS223FullTopBraidAfAndBothConstraintReportsConform', result.get('bothS223AndBrickConstraintEnginesPass'))
    brick_constraints = result.get('allBrickBothConstraintReportsConform', both_constraints)
    if not (result['projectCount'] == 12 and controls == 10 and semantic_equivalence
            and both_constraints and brick_constraints):
        raise ValueError('Selected historical corpus is not a successful complete checkpoint')
    for name in ('result.json', 'matrix.json', 'provenance.json'):
        add(f'{CORPUS}/{name}', f'corpus/{name}', 'independent-corpus')
    for case in CASES:
        for filename in BASE_FILES:
            add(f'{CORPUS}/{case}/{filename}', f'corpus/{case}/{filename}', 'independent-corpus')
        for engine in ('s223-topbraid', 's223-jena', 'brick-topbraid', 'brick-jena'):
            receipt = load(f'{CORPUS}/{case}/{engine}/result.json')
            expected_version = '1.4.4' if engine.endswith('topbraid') else '5.2.0'
            if receipt['version'] != expected_version or not receipt['conforms']:
                raise ValueError(f'Unexpected tool receipt: {case}/{engine}')
            for filename in ENGINE_FILES:
                add(f'{CORPUS}/{case}/{engine}/{filename}',
                    f'corpus/{case}/{engine}/{filename}', 'independent-corpus')
        if next(row for row in matrix if row['evidence'] == case)['controlChecked']:
            receipt = load(f'{CORPUS}/{case}/buildings/result.json')
            if not receipt['translated'] or receipt['compilerExitCode'] != 0:
                raise ValueError(f'Captured Buildings translation did not pass: {case}')
            cxf = (ROOT / f'{CORPUS}/{case}/cxf-validation.log').read_text()
            if 'CXF passes published cdl-cxf 0.2.0 import and cdl-model 0.2.0 validation' not in cxf:
                raise ValueError(f'Captured published-reader receipt is missing: {case}')
            for filename in CONTROL_FILES:
                add(f'{CORPUS}/{case}/{filename}', f'corpus/{case}/{filename}', 'independent-control')
    negative = 'apar-instrumented-ahu'
    add(f'{CORPUS}/{negative}/invalid-brick-part.ttl', 'negative/invalid-brick-part.ttl', 'negative-control')
    for engine in ('topbraid', 'jena'):
        receipt = load(f'{CORPUS}/{negative}/invalid-brick-part-{engine}/result.json')
        if receipt['conforms'] or not receipt['reportResults']:
            raise ValueError('Invalid Equipment-to-Point part negative was not rejected')
        for filename in ENGINE_FILES:
            add(f'{CORPUS}/{negative}/invalid-brick-part-{engine}/{filename}',
                f'negative/{engine}/{filename}', 'negative-control')
    for filename in ('result.json', 'provenance.json', 'model.mo', 'witness.json',
                     'UnitBoundaryHarness.mo', 'execute.mos', 'compiler.log', 'simulation.csv'):
        add(f'verification/followups/modelica-unit-boundary-execution/{filename}',
            f'unit-boundaries/{filename}', 'independent-execution')
    for source, target in (
        ('verification/a18-reachability-study.json', 'native-basis/exploratory-reachability.json'),
        ('verification/a16-a18-native-verified.log', 'native-basis/native-regressions.log'),
        ('verification/followups/protocol5-wasm-parity.log', 'native-basis/wasm-parity.json'),
        ('verification/followups/economizer-simulation/result.json', 'native-basis/economizer-parity.json'),
    ):
        add(source, target, 'native-only-basis')
    physics_result = load(f'{PHYSICS}/result.json')
    physics_matrix = load(f'{PHYSICS}/matrix.json')
    physics_provenance = load(f'{PHYSICS}/provenance.json')
    physics_manifest = load(f'{PHYSICS}/manifest.json')
    if not (physics_result['caseCount'] == 8 and physics_result['fullCaseSet']
            and physics_result['allIndependentModelicaBalanceAndSteadyChecksPass']):
        raise ValueError('Independent physical execution has not completed successfully')
    if sorted(row['id'] for row in physics_matrix) != sorted(PHYSICS_CASES):
        raise ValueError('Independent physics cases differ from the whitelist')
    if physics_result['provenanceSha256'] != hashlib.sha256((ROOT / PHYSICS / 'provenance.json').read_bytes()).hexdigest():
        raise ValueError('Independent physics provenance hash mismatch')
    expected = {'ReferenceBalances.mo', 'cases.json', 'checker.py', 'result.json', 'matrix.json', 'provenance.json'}
    case_files = ['project-input.json']
    for step in (60, 30, 15):
        case_files += [f'request-dt{step}.json', f'native-dt{step}.json.gz', f'native-dt{step}.stderr.log']
    for precision in ('fine', 'coarse'):
        case_files += [f'Harness-{precision}.mo', f'execute-{precision}.mos',
                       f'compiler-{precision}.log', f'modelica-{precision}.csv.gz']
    expected.update(f'{case}/{name}' for case in PHYSICS_CASES for name in case_files)
    for case, suffix in [('large-conductance-limit', 'limit'), ('negative-missing-coil', 'broken'),
                         ('negative-leaking-closed-valve', 'leak')]:
        expected.update(f'{case}/{name}' for name in [f'Harness-{suffix}.mo', f'execute-{suffix}.mos',
                        f'compiler-{suffix}.log', f'modelica-{suffix}.csv.gz', 'result.json'])
    recorded = {row['path']: row for row in physics_manifest['files']}
    if set(recorded) != expected or len(recorded) != 165:
        raise ValueError('Independent physics manifest differs from the explicit165-file whitelist')
    for name in sorted(expected):
        raw = (ROOT / PHYSICS / name).read_bytes()
        if recorded[name]['sha256'] != hashlib.sha256(raw).hexdigest() or recorded[name]['bytes'] != len(raw):
            raise ValueError(f'Independent physics captured-file mismatch: {name}')
        add(f'{PHYSICS}/{name}', f'physics/{name}', 'independent-physics')
    add(f'{PHYSICS}/manifest.json', 'physics/manifest.json', 'independent-physics')
    add('verification/followups/independent-physics.md', 'physics/basis.md', 'independent-physics')
    if not load(f'{PHYSICS}/negative-missing-coil/result.json')['deliberatelyMissingCoilDetected']:
        raise ValueError('Independent missing-coil negative was not detected')
    if not load(f'{PHYSICS}/negative-leaking-closed-valve/result.json')['deliberatelyLeakingClosedValveDetected']:
        raise ValueError('Independent closed-valve leak negative was not detected')
    by_case = {row['id']: row for row in physics_matrix}
    reference_error = by_case['reference-full-open']['nativeTemperatureComparisons']['15']['maximumAbsoluteTemperatureErrorC']
    regulated_error = by_case['regulated-reference']['nativeTemperatureComparisons']['15']['maximumAbsoluteTemperatureErrorC']
    if not by_case['regulated-reference']['independentAndNativeRegulateWithoutSaturation']:
        raise ValueError('Independent reference regulation was not established')
    if not by_case['unreachable-target']['independentAndNativeReject13CAsUnreachableBySaturation']:
        raise ValueError('Independent unreachable target was not established')
    current_physics = add_current_physics(add)
    browser_root = 'verification/followups/public-browser-checkpoint-c31864c/rdf-diagram'
    behavior = load(f'{browser_root}/result.json')
    behavior_binary = load(f'{browser_root}/binary.json')
    if not (behavior['layout']['sameCanonicalDefaultGraph'] and behavior['layout']['sameSvg']
            and behavior['topology']['changedCanonicalDefaultGraph'] and behavior['topology']['changedSvg']
            and behavior['topology']['removedLineAbsent']):
        raise ValueError('Bounded actual browser/RDF witness did not pass')
    if (ROOT / browser_root / 'original.svg').read_bytes() != (ROOT / browser_root / 'layout.svg').read_bytes():
        raise ValueError('Captured unchanged-graph SVGs are not actually identical')
    for name in ['result.json', 'binary.json'] + [f'{variant}{suffix}' for variant in ('original', 'layout', 'topology')
                                                 for suffix in ('-project.json', '.svg', '.ttl')]:
        add(f'{browser_root}/{name}', f'behavior/rdf-diagram/{name}', 'actual-browser-reproduction')
    browser_receipts = [
        ('verification/followups/a19-rdf-diagram-browser-final.log', 'rdf-diagram/browser.log'),
        ('verification/followups/fullsuite-failures-fixed-production-browser.log', 'production-affected.log'),
        ('verification/followups/remote-collection-fixture-browser-final.log', 'mocked-remote.log'),
        ('verification/followups/b11-b12-acceptance-browser-final2.log', 'blank-authoring.log'),
        ('verification/followups/public-browser-checkpoint-c31864c/b11-blank-reference/binary.json', 'blank-brick-binary.json'),
        ('verification/followups/public-browser-checkpoint-c31864c/b11-blank-reference/topbraid/result.json', 'blank-brick-topbraid.json'),
        ('verification/followups/public-browser-checkpoint-c31864c/b11-blank-reference/jena/result.json', 'blank-brick-jena.json'),
        ('verification/followups/public-browser-checkpoint-c31864c/b12-user-wired-two-loop/binary.json', 'two-loop-binary.json'),
        ('verification/followups/public-browser-checkpoint-c31864c/b12-user-wired-two-loop/result.json', 'two-loop-execution.json'),
        ('verification/c10-protocol5-frozen-browser.log', 'historical-labs.log'),
        ('verification/b-rich-lesson-browser.log', 'historical-learning.log'),
        ('verification/b-operator-browser.log', 'historical-operator.log'),
        ('verification/b-native-operator-module.json', 'historical-operator-binary.json'),
    ]
    for source, target in browser_receipts:
        add(source, f'behavior/{target}', 'actual-browser-reproduction')
    native = load('verification/followups/protocol5-wasm-parity.log')
    tools = load('verification/followups/toolchain.json')
    first = load(f'{CORPUS}/single-duct-vav/buildings/result.json')
    metadata = {
        'schema': 'ace-s223-public-evidence-v1',
        'packagerSourceSha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        'sourceCorpus': CORPUS,
        'identityScope': {
            'nativeCliSha256': 'Generator used only for the captured12-project independent corpus.',
            'cxfVerifierSha256': 'Published reader adapter used for the ten captured corpus controls.',
            'nativeWasmCheckpointSha256': 'Module identified by native-basis/wasm-parity.json; not necessarily the currently served module.',
            'nativeRegressionsLog': 'The native regression log records no executable hash; it is not attributed to the corpus CLI. Its copied file SHA identifies the receipt only.',
        },
        'scope': 'Captured checkpoints for historical and resized13C designs, not a claim about the currently served module, final source, deployment or installation.',
        'nativeCliSha256': result['nativeCliSha256'],
        'cxfVerifierSha256': provenance['cxfVerifierSha256'],
        'nativeWasmCheckpointSha256': native['wasmSha256'],
        'tools': {
            'topbraid': {'version': '1.4.4', 'scope': 'Global SHACL-AF closure plus all-severity constraints; exact native RDF closure and finding multiplicity comparisons.'},
            'jena': {'version': '5.2.0', 'scope': 'Independent SHACL constraints over the TopBraid-materialized closure; not a second independent AF engine.'},
            'cxf': {'version': '0.2.0', 'scope': 'Actual published cdl-cxf reader and cdl-model validation against the bundled S231 core; see per-case exact receipt.'},
            'openmodelica': {'version': first['version'], 'scope': 'Actual Buildings load/check/translation for ten captured generated controls; translation is not plant execution.'},
            'buildings': {'version': tools['buildings']['version'], 'commit': tools['buildings']['commit'], 'packageSha256': first['buildingsPackageSha256']},
        },
        'unitExecutionScope': 'Actual scalar/vector absolute-temperature and difference-unit SI interface execution, compared with normalized native outputs. No whole-plant equivalence.',
        'negativeControlScope': 'Deliberately invalid Equipment-to-Point Brick hasPart rejected by both pinned constraint engines.',
        'browserReproduction': {'wasmSha256': behavior_binary['sha256'],
            'rdfDiagramScope': behavior['scope'],
            'defaultGraphTriples': behavior['defaultGraphTriples'],
            'scope': 'Actual Chromium UI reproduction and canonical RDF-term comparison for a bounded reference, not independent arbitrary diagram correctness.',
            'otherReceipts': 'Focused affected-production/blank authoring receipts and historical learning/lab/operator snapshots are separately labeled. Mocked remote acknowledgement is not live Sheets delivery. No final full-suite completion is claimed.'},
        'currentIndependentPhysics': current_physics,
        'independentPhysics': {'caseCount': 8, 'nativeCliSha256': physics_result['nativeCliSha256'],
            'provenanceSha256': physics_result['provenanceSha256'],
            'omcVersion': physics_provenance['version'], 'omcSha256': physics_provenance['omcSha256'],
            'reference15sMaximumAllNodeErrorC': reference_error,
            'regulatedContinuousVsSampledMaximumErrorC': regulated_error,
            'scope': physics_result['scope'],
            'notClaimed': 'Exact transient/closed-loop trajectory equivalence, native arbitrary-high-UA support, arbitrary-network behavior or field calibration.'},
        'nativeOnlyScope': 'WASM parity remains repository/native evidence. The separate independent8-case continuous reference does not certify arbitrary networks or installed calibration.',
        'files': sorted(records, key=lambda row: row['path']),
    }
    output['manifest.json'] = encoded(metadata)
    rows = '\n'.join(f'<li><a href="{html.escape(row["path"])}">{html.escape(row["path"])}</a> <small>{row["bytes"]} bytes · SHA256 <code>{row["sha256"]}</code></small></li>' for row in metadata['files'])
    output['index.html'] = f'''<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Captured independent evidence · ACE S223 Explorer</title><script src="../appearance.js"></script><link rel="stylesheet" href="../ace/system.css"><link rel="stylesheet" href="../ace-document.css"></head><body>
<a class="document-skip" href="#main">Skip to content</a><header class="document-header"><a class="document-brand" href="../#learn">S223 EXPLORER <span>BY ACE IoT</span></a><nav aria-label="Portal"><a href="../model-basis.html">Model basis</a><a href="../agent-guide.html">Agent guide</a></nav></header>
<main id="main" class="document-content card" tabindex="-1"><h1>Captured independent evidence</h1>
<p class="basis">These files preserve exact captured inputs and tool receipts for historical and newly sized designs. They do not certify the currently served module, final source, deployment, installation or physical calibration. The <a href="manifest.json">SHA256 manifest</a> records every copied source, file hash and scope.</p>
<h2 id="semantics">S223 and Brick graph checks</h2><p>The <a href="corpus/result.json">12-project result</a> and <a href="corpus/matrix.json">per-project matrix</a> identify CLI <code>{result['nativeCliSha256']}</code>. <a href="corpus/provenance.json">Captured provenance</a> records actual executable, ontology, adapter and library hashes.</p>
<p>TopBraid SHACL 1.4.4 ran global SHACL-AF closure and all-severity constraints. Exact RDF closure and finding multiplicity were compared with native output. Apache Jena SHACL 5.2.0 independently checked constraints over that TopBraid closure; Jena did not independently execute the AF rules. Both S223 and Brick reports are linked below. A deliberately <a href="negative/invalid-brick-part.ttl">invalid Brick Equipment-to-Point part</a> was rejected by <a href="negative/topbraid/result.json">TopBraid</a> and <a href="negative/jena/result.json">Jena</a>.</p>
<h2 id="controls">CXF and Buildings translation</h2><p>Ten captured controls, including all four authored sequence examples, passed the published cdl-cxf 0.2.0 reader and cdl-model validation against its bundled S231 core. Per-case <code>cxf-validation.log</code> receipts and exact control sources are included. OpenModelica <code>{html.escape(first['version'])}</code> actually loaded, checked and translated these sources with Buildings {tools['buildings']['version']} and Modelica 4.1.0. Translation does not establish whole-plant numerical equivalence.</p>
<h2 id="units">Executed SI unit boundaries</h2><p>The separate <a href="unit-boundaries/result.json">actual Modelica execution</a> checks scalar/vector absolute-temperature and difference-unit boundaries against normalized native outputs. The source, harness, request, CSV and tool receipts are included; this is an interface witness, not plant execution equivalence.</p>
<h2 id="current-independent-physics">Current13°C reference: independently executed balances</h2><p>The <a href="current-physics/result.json">current eight-case result</a>, <a href="current-physics/matrix.json">numeric matrix</a>, <a href="current-physics/provenance.json">tool/component provenance</a> and <a href="current-physics/manifest.json">165-artifact capture manifest</a> describe the explicitly resized design: rated water0.8kg/s, UA/Cmin6 and a14400s run. Independent OpenModelica/MSL balances give a full-open outlet of {current_physics['fullOpenIndependentFinalSupplyAirC']:.5f}°C. The published continuous PID and sampled native controller settle near13°C with intermediate commands; the separate6°C request saturates and remains unreachable. Actual missing-coil and closed-valve leakage negatives are captured.</p><p>Measured15s all-node maximum discrepancies are <strong>{current_physics['reference15sMaximumAllNodeErrorC']:.5f}°C</strong> for full opening and <strong>{current_physics['regulatedContinuousVsSampledMaximumErrorC']:.5f}°C</strong> for the regulated continuous-versus-sampled comparison. These are reported numerical limits, not exact transient agreement. A slow-storage case separately tests step refinement. Current-design model evidence does not establish arbitrary-network validity or installed calibration.</p><p>{'<a href="current-physics/wasm/result.json">Actual WASM replay</a> and its <a href="current-physics/wasm/matrix.json">eight-case matrix</a> preserve complete native result parity for captured module <code>' + current_physics['wasmReplay']['wasmSha256'] + '</code>; that is separate from native/continuous accuracy.' if current_physics['wasmReplay'] else 'An actual WASM replay receipt has not been captured for this archive.'}</p>
<h2 id="independent-physics">Historical21°C reference: independently executed balances</h2><p>The <a href="physics/result.json">eight-case result</a>, <a href="physics/matrix.json">numeric matrix</a>, <a href="physics/provenance.json">actual tool/component provenance</a> and <a href="physics/manifest.json">165-artifact capture manifest</a> describe manually specified reference topology independently solved with OpenModelica DASSL, published Modelica 4.1.0 balance components and Buildings 15.0.0 PID. Read the <a href="physics/basis.md">full basis and limits</a>. Expected trajectories are not supplied by native output.</p>
<p>Full opening, partial/closed valve, zero conductance, reverse heat transfer, storage refinement, 21°C regulation and an unreachable 13°C target have captured native requests/outputs and actual Modelica CSV. Both models settle to 21±0.05°C without saturation over 6600–7200 s; both saturate for 13°C. The <a href="physics/large-conductance-limit/result.json">actual large-UA limit</a> is a Modelica witness, not a native arbitrary-high-UA claim. Actual <a href="physics/negative-missing-coil/result.json">missing-coil</a> and <a href="physics/negative-leaking-closed-valve/result.json">leaking-valve</a> controls detect wrong physics.</p>
<p class="notice">Transient trajectories are not identical: reference 15 s all-node maximum error is <strong>{reference_error:.5f}°C</strong>; the regulated continuous-versus-sampled trajectory differs by up to <strong>{regulated_error:.5f}°C</strong>. The slow-storage case separately demonstrates timestep refinement. These eight bounded cases do not establish arbitrary-network physics, design-grade accuracy, field calibration, RDF-import behavior or diagram routing.</p>
<h2 id="physics">Declared native model basis</h2><p>Reference regulation and conservation are native regressions; the <a href="native-basis/native-regressions.log">native test log</a>, <a href="native-basis/exploratory-reachability.json">earlier exploratory sizing study</a>, <a href="native-basis/wasm-parity.json">WASM trace-parity checkpoint</a> and <a href="native-basis/economizer-parity.json">economizer request parity</a> are distinguished from independent-tool evidence. The WASM checkpoint is <code>{native['wasmSha256']}</code>. The sizing study predates the published-controller integration and is not its final acceptance proof.</p>
<h2 id="browser-behavior">Actual browser behavior receipts</h2><p>The <a href="behavior/rdf-diagram/result.json">bounded Chromium/RDF result</a>, <a href="behavior/rdf-diagram/binary.json">served binary receipt</a> and <a href="behavior/rdf-diagram/browser.log">actual browser log</a> identify module <code>{behavior_binary['sha256']}</code>. Three conforming reference snapshots keep both c5 endpoint optional declarations consistent: editor equipment/control positions and waypoints change while canonical default RDF and SVG stay equal; removing actual c5 changes the graph/drawing and removes its exact engineering line. Projects, SVGs and Turtle are copied below. This does not prove arbitrary imported topology or every route.</p>
<p><a href="behavior/production-affected.log">Fifteen affected production checks</a> cover accessibility, transformed canvas/physical-container movement and actual blank Brick composition. <a href="behavior/blank-authoring.log">Dedicated blank assembly/two-loop authoring</a> has separate <a href="behavior/blank-brick-topbraid.json">TopBraid</a>/<a href="behavior/blank-brick-jena.json">Jena</a> Brick validation and <a href="behavior/two-loop-execution.json">typed control execution</a> receipts. These focused passes do not claim the entire final production suite has passed.</p>
<p><a href="behavior/historical-learning.log">Historical learning</a>, <a href="behavior/historical-labs.log">six frozen lab flows</a> and <a href="behavior/historical-operator.log">native physical-fault/operator reproduction</a> are bounded earlier browser checkpoints; the operator's <a href="behavior/historical-operator-binary.json">own 252a module identity</a> is separate. <a href="behavior/mocked-remote.log">Remote acknowledgement/retry</a> uses a mocked receiver and does not verify a live workbook, hosted deployment or a human review.</p>
<h2>Exact captured files</h2><ul>{rows}</ul></main></body></html>'''.encode()
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    files = package()
    actual = {str(path.relative_to(DEST)): path.read_bytes() for path in DEST.rglob('*') if path.is_file()} if DEST.exists() else {}
    if args.check:
        changed = sorted(name for name in files.keys() | actual.keys() if files.get(name) != actual.get(name))
        if changed:
            raise SystemExit('Public evidence drift: ' + ', '.join(changed))
        print(f'Public evidence matches explicit whitelist: {len(files)} files')
    else:
        if actual.keys() - files.keys():
            raise SystemExit('Unexpected public evidence files; review before removing: ' + ', '.join(sorted(actual.keys() - files.keys())))
        for name, raw in files.items():
            path = DEST / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(raw)
        print(f'Packaged {len(files)} whitelisted evidence files ({sum(map(len, files.values()))} bytes)')


if __name__ == '__main__':
    main()
