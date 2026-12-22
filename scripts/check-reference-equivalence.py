#!/usr/bin/env python3
"""Compare complete current authored and immutable published RDF against pinned oracles.

Current fixture assertions are checked against the native compiler, then independently
expanded/validated by TopBraid. A historical inferred-triple count cannot pass this gate.
"""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = Path(os.environ.get('S223_REFERENCE_EQ_OUTPUT', ROOT / 'verification/followups/current-reference-equivalence')).resolve()
ARTIFACT_OUTPUT = Path(os.environ.get('S223_VERIFICATION_OUTPUT', ROOT / 'verification')).resolve()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(command, log=None):
    if log is None:
        subprocess.run(list(map(str, command)), cwd=ROOT, check=True)
    else:
        with log.open('w') as stream:
            subprocess.run(list(map(str, command)), cwd=ROOT, stdout=stream,
                           stderr=subprocess.STDOUT, check=True)


def compare(oracle, candidate, target):
    for script, reference_name, candidate_name, output_name in [
        ('compare_rdf_graphs.py', 'inferred.ttl', 'inferred.ttl', 'inference-comparison.json'),
        ('compare_shacl_findings.py', 'report.ttl', 'report.ttl', 'findings-comparison.json'),
    ]:
        run([sys.executable, ROOT / 'scripts' / script, oracle / reference_name,
             Path(str(candidate) + '-' + candidate_name), '--output', target / output_name])


def main():
    OUTPUT.mkdir(parents=True, exist_ok=True)
    cli = Path(os.environ.get('S223_NATIVE_CLI', ROOT / 'target/release/s223-cli')).resolve(strict=True)
    cases = []
    for name, fixture, prefix in [
        ('reference', 'single-duct-vav.json', 'release-reference'),
        ('branched', 'branched-air-water.json', 'a9-branched'),
    ]:
        target = OUTPUT / name
        target.mkdir(exist_ok=True)
        project = target / 'project-input.json'
        project.write_bytes((ROOT / 'examples' / fixture).read_bytes())
        native = subprocess.run([str(cli), 'generate-project', str(project)],
                                cwd=ROOT, capture_output=True, text=True)
        (target / 'compile.log').write_text(native.stderr)
        native.check_returncode()
        asserted = target / 'native-asserted.ttl'
        # Match the editor's layer-aware refresh/prepare boundary. The raw
        # pid-model compiler intentionally preserves unrefreshed authored layers.
        generated = json.loads(native.stdout)
        semantic = generated['semantic']
        assert semantic['complete'] and semantic['conforms'] and semantic['applicable']
        assert not any(item['severity'] == 'error' for item in generated['diagnostics'])
        (target / 'native-artifacts.json').write_text(native.stdout)
        asserted.write_text(semantic['assertedTurtle'])
        candidate = ARTIFACT_OUTPUT / prefix
        run([sys.executable, ROOT / 'scripts/compare_rdf_graphs.py', asserted,
             Path(str(candidate) + '-asserted.ttl'), '--output', target / 'assertions-comparison.json'])
        oracle = target / 'topbraid'
        run([sys.executable, ROOT / 'scripts/reference_topbraid.py', asserted,
             '--output', oracle], target / 'topbraid.log')
        result = json.loads((oracle / 'result.json').read_text())
        if not (result['validationRun'] and result['globalSchedule'] and result['conforms']
                and result['reportResults'] == 0 and result['dataSha256'] == digest(asserted)):
            raise ValueError(f'Independent current authored model failed: {name}')
        compare(oracle, candidate, target)
        cases.append({'model': name, 'projectSha256': digest(project),
                      'assertedSha256': digest(asserted), 'oracle': result})
    for model in ['A1', 'A2', 'A11']:
        oracle = ROOT / 'verification' / ('published-vav-topbraid' if model == 'A1'
                                         else f'published-g36-{model}-topbraid')
        candidate = ARTIFACT_OUTPUT / ('a4-published' if model == 'A1'
                                            else f'a4-published-{model}')
        target = OUTPUT / model
        target.mkdir(exist_ok=True)
        pin = json.loads((ROOT / f'verification/corpus/open223-g36-A-{model[1:]}.json').read_text())
        result = json.loads((oracle / 'result.json').read_text())
        if result['dataSha256'] != pin['sha256'] or not result['validationRun'] or not result['globalSchedule']:
            raise ValueError(f'Published oracle provenance mismatch: {model}')
        compare(oracle, candidate, target)
        cases.append({'model': model, 'publishedInputSha256': pin['sha256'], 'oracle': result})
    summary = {'scope': 'Exact RDF1.1 graphs and full SHACL finding multiplicity, not counts',
               'nativeCliSha256': digest(cli), 'adapterSha256': digest(Path(__file__)),
               'oracleCacheAdapterSha256': digest(ROOT / 'scripts/oracle_tools.py'),
               'allFiveModelsEquivalent': True, 'models': cases}
    (OUTPUT / 'result.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps({'allFiveModelsEquivalent': True}))


if __name__ == '__main__':
    main()
