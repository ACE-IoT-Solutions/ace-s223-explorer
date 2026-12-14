#!/usr/bin/env python3
"""Check scoped terminal receipts and write the third-pass review summary."""
import base64
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'verification/third-pass'

def read(path):
    return json.loads((ROOT / path).read_text())

def digest(path):
    return hashlib.sha256((ROOT / path).read_bytes()).hexdigest()

ledger = read('verification/third-pass/requirements.json')
assert len(ledger['requirements']) == 47
human = {'A24.5', 'C13.8'}
for item in ledger['requirements']:
    mark = '[ ]' if item['id'] in human else '[x]'
    assert f'- {mark} {item["requirement"]}' in (ROOT / item['workplan']).read_text(), item['id']

build = read('web/pkg/engine-build.json')
assert digest('web/pkg/s223_wasm_bg.wasm') == build['wasmSha256']
assert (ROOT / 'web/pkg/s223_wasm_bg.wasm').stat().st_size == build['bytes']
artifacts = read('verification/followups/current-artifact-replay/result.json')
physics = read('verification/followups/third-pass-simulation/independent-current-wasm/result.json')
faults = read('verification/followups/third-pass-simulation/closed-loop-wasm-final/result.json')
for proof in [artifacts, physics, faults]:
    assert proof['wasmSha256'] == build['wasmSha256']
assert len(artifacts['cases']) == 14
assert all(row['fullNativeArtifactEqual'] and row['fullWasmArtifactEqual'] for row in artifacts['cases'])
assert physics['cases'] == 8 and physics['allFullNativeTracesMatch']
assert faults['cases'] == 9 and all(faults[key] for key in [
    'allFullSimulationResultsMatch', 'allBoundObservationSeriesMatch',
    'allAparOutcomesMatch', 'unchangedRealControllers',
    'outdoorStuckClosedRemainsExplicitlyUndetected'])

reports = {
    'production': 'verification/third-pass/browser-verified-results.json',
    'mockedDeliveryFixture': 'verification/third-pass/browser-fixture-results.json',
    'finalAceAndParameterControls': 'verification/third-pass/browser-controls-final-results.json',
}
checks = {}
for name, path in reports.items():
    stats = read(path)['stats']
    assert stats['unexpected'] == 0 and stats['flaky'] == 0, path
    checks[name] = {key: stats[key] for key in ['expected', 'skipped', 'unexpected', 'flaky']}
    checks[name].update({'receipt': path, 'sha256': digest(path)})
assert checks['production']['expected'] == 117 and checks['production']['skipped'] == 1
assert checks['mockedDeliveryFixture']['expected'] == 1 and checks['mockedDeliveryFixture']['skipped'] == 0

native_log = 'verification/third-pass/native-workspace-5534.log'
native = (ROOT / native_log).read_text()
assert 'FAILED' not in native
native_count = sum(map(int, re.findall(r'test result: ok. (\d+) passed', native)))
assert native_count == 401
unit_log = 'verification/third-pass/web-unit-ace-controls-final.log'
unit = (ROOT / unit_log).read_text()
assert 'pass 49' in unit and 'fail 0' in unit
for path in ['verification/third-pass/palette-visual-identities.json',
             'verification/third-pass/zone-authoring-placement.json']:
    assert read(path)['allPass'] is True
    assert read(path)['wasmSha256'] == build['wasmSha256']

source_paths = [
    'web/src/components/EditorPage.vue', 'web/src/lib/project.ts',
    'web/src/components/native-editor/NativeCanvas.vue',
    'web/src/components/generated/FaultExperiment.vue',
    'web/src/components/generated/FddView.vue',
    'web/src/components/generated/NetworkResults.vue',
    'web/src/components/generated/TrendChart.vue',
    'web/src/data/apar-tutorial-parameters.json',
    'scripts/check-current-artifact-replay.mjs',
    'scripts/check-current-closed-loop-wasm.mjs',
    'scripts/check-independent-physics-wasm.mjs',
    'scripts/generate-public-schema.mjs', 'scripts/package-public-evidence.py',
]
summary = {
    'scope': '47 third-pass findings; technical implementation and scoped verification, with required human reviews left open.',
    'technicalFindingsVerified': 45,
    'humanReviewsOutstanding': [{'id': item['id'], 'requirement': item['requirement']}
                               for item in ledger['requirements'] if item['id'] in human],
    'engine': build, 'nativeTestsPassed': native_count, 'frontendUnitTestsPassed': 49,
    'browser': checks, 'independentlyValidatedModelArtifactReplays': 14,
    'publishedCxfAndBuildingsControlArtifacts': 12,
    'independentlyComparedPhysicalCaseReplays': 8, 'realControllerFaultCaseReplays': 9,
    'outdoorStuckClosedDetectionLimitRetained': True,
    'keyReviewedSourceSha256': {path: digest(path) for path in source_paths},
    'reviewUrl': 'http://127.0.0.1:4186/verification/third-pass/index.html',
}
(OUT / 'result.json').write_text(json.dumps(summary, indent=2) + '\n')
receipt_paths = [native_log, unit_log, *reports.values(),
                 'verification/third-pass/requirements.json',
                 'verification/followups/current-artifact-replay/result.json',
                 'verification/followups/third-pass-simulation/independent-current-wasm/result.json',
                 'verification/followups/third-pass-simulation/closed-loop-wasm-final/result.json',
                 'verification/third-pass/palette-visual-identities.json',
                 'verification/third-pass/zone-authoring-placement.json',
                 'verification/third-pass/drag-stability-final.json',
                 'verification/c13-third-pass/result.json',
                 'verification/c13-third-pass-independent/result.json',
                 'verification/third-pass/result.json']
(OUT / 'manifest.json').write_text(json.dumps({'files': [
    {'path': path, 'bytes': (ROOT / path).stat().st_size, 'sha256': digest(path)}
    for path in receipt_paths]}, indent=2) + '\n')
print(f'45 technical findings verified; {native_count} native tests; 49 frontend tests; 117 production browser cases plus mocked delivery. Two human reviews remain open.')
