#!/usr/bin/env python3
"""Archive actual native physical witnesses; reject missing rules or semantic failures."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--output', type=Path, default=ROOT / 'verification/followups/apar-physical-matrix')
args = parser.parse_args()
output = args.output
output.mkdir(parents=True, exist_ok=True)
(output / 'cases').mkdir(exist_ok=True)
(output / 'projects').mkdir(exist_ok=True)
sources = []
for number in range(1, 28):
    for name in ['healthy', 'fault']:
        sources.append((number, name, ROOT / f'target/apar-physical-matrix/rule-{number:02}-{name}.json'))
sources += [(28, 'healthy', ROOT / 'target/apar-physical-instability/healthy.json'),
            (28, 'fault', ROOT / 'target/apar-physical-instability/unstable.json')]
summary = []
for number, name, source in sources:
    record = json.loads(source.read_text())
    selected = record['evaluation']['results'][number - 1]
    assert selected['ruleNumber'] == number
    assert selected['state'] == name, (number, name, selected)
    assert selected['applicability'] == 'applicable'
    semantic = record['semantic']
    assert semantic['complete'] and semantic['applicable'] and semantic['conforms']
    assert not semantic['issues'], (number, name, semantic['issues'])
    assert len(record['evaluation']['results']) == 28
    assert len(record['instances']) == 1 and len(record['instances'][0]['bindings']) == 10
    assert abs(record['trace']['combinedEnergyBalanceResidualJ']) < 1e-3
    stem = f'rule-{number:02}-{name}'
    encoded = json.dumps(record, separators=(',', ':'), allow_nan=False).encode()
    compressed = gzip.compress(encoded, mtime=0)
    destination = output / 'cases' / (stem + '.json.gz')
    destination.write_bytes(compressed)
    project = json.dumps(record['project'], indent=2).encode() + b'\n'
    (output / 'projects' / (stem + '.json')).write_bytes(project)
    summary.append({
        'rule': number, 'case': name,
        'scenarioKind': 'actual closed-loop tuning' if number == 28 else 'executed command sources and physical measurement/actuation/heat scenarios',
        'selected': selected, 'allRuleOutcomes': record['evaluation']['results'],
        'samples': len(record['trace']['samples']),
        'combinedEnergyBalanceResidualJ': record['trace']['combinedEnergyBalanceResidualJ'],
        'sourceProjectSha256': hashlib.sha256(project).hexdigest(),
        'tracePath': str(destination.relative_to(output)),
        'traceSha256': hashlib.sha256(compressed).hexdigest(),
    })
paths = ['Cargo.lock', 'examples/apar-instrumented-ahu.json', 'examples/apar-instrumented-ahu-request.json',
         'verification/fixtures/apar-physical-matrix.json', 'crates/s223-wasm/src/apar_physical_matrix_tests.rs',
         'crates/s223-wasm/src/apar_instability_tests.rs', 'crates/s223-wasm/src/trace_series.rs']
for crate in ['s223-plant-sim', 's223-fdd', 's223-cdl']:
    paths += [str(p.relative_to(ROOT)) for p in sorted((ROOT / 'crates' / crate / 'src').rglob('*.rs'))]
report = {
    'scope': '28 rules, each actual physical healthy/fault witness with exact RDF-bound channels. Rules1–27 include deliberate forced command-source scenarios; these are not all closed-loop PI saturation witnesses. Rule28 is actual thermal feedback instability.',
    'remaining': 'Independent external oracle replay, current browser and final release gates are separate.',
    'commands': [
        'python3 target/run-rust185.py cargo test --release --locked -p s223-wasm --lib apar_physical_matrix_tests',
        'python3 target/run-rust185.py cargo test --release --locked -p s223-wasm --lib apar_instability_tests',
    ],
    'sourceHashes': [{'path': path, 'sha256': hashlib.sha256((ROOT / path).read_bytes()).hexdigest()} for path in paths],
    'cases': summary,
}
(output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
print(f'Archived {len(summary)} actual semantic/physical cases across all28rules in {output}')
