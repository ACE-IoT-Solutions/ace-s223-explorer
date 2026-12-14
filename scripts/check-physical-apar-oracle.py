#!/usr/bin/env python3
"""Replay every archived physical APAR project's S223 graph in pinned external validators.

Identical source projects share a result by content hash; every declared physical
scenario is checked against its archived source and full compressed trace.
The current18-scenario schema and historical56-case schema retain distinct scopes.
Jena supplies independent constraints over the recorded TopBraid AF closure.
"""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(command, log):
    with log.open('w') as stream:
        subprocess.run(list(map(str, command)), cwd=ROOT, stdout=stream,
                       stderr=subprocess.STDOUT, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cli', type=Path, required=True)
    parser.add_argument('--report', type=Path)
    parser.add_argument('--output', type=Path, default=ROOT / 'verification/followups/apar-physical-external')
    args = parser.parse_args()
    cli = args.cli.resolve(strict=True)
    selection = json.loads((ROOT / 'verification/followups/physical-apar-evidence.json').read_text())
    report_path = (args.report or (ROOT / selection['directory'] / 'report.json')).resolve(strict=True)
    if args.report is None and digest(report_path) != selection['reportSha256']:
        raise ValueError('Selected native physical report checksum mismatch')
    report = json.loads(report_path.read_text())
    current = report.get('schema') == 'current-physical-apar-v1'
    if current:
        fixture = json.loads((ROOT/'verification/fixtures/fourth-closed-loop-cases.json').read_text())['cases']
        expected = {case['id'] for case in fixture} | {'thermal-healthy', 'thermal-unstable'}
        if {case['id'] for case in report['cases']} != expected or len(report['cases']) != 18:
            raise ValueError('Current physical report must cover all16 reviewed scenarios and both thermal cases')
    else:
        expected = {(rule, state) for rule in range(1, 29) for state in ['healthy', 'fault']}
        actual = {(case['rule'], case['case']) for case in report['cases']}
        if actual != expected or len(report['cases']) != 56:
            raise ValueError('Historical physical report does not cover all56 rule/state pairs')
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    provenance = {
        'nativeCliSha256': digest(cli), 'physicalReportSha256': digest(report_path),
        'scope': 'Full S223 global AF plus TopBraid constraints; Jena independent constraints consume that AF closure.',
        'adapters': {name: digest(ROOT / 'scripts' / name) for name in [
            'check-physical-apar-oracle.py', 'reference_topbraid.py', 'reference_jena.py', 'oracle_tools.py']},
    }
    (output / 'provenance.json').write_text(json.dumps(provenance, indent=2) + '\n')
    unique = {}
    matrix = []
    for case in report['cases']:
        stem = case['id'] if current else f"rule-{case['rule']:02}-{case['case']}"
        project = report_path.parent / 'projects' / (stem + '.json')
        trace = report_path.parent / case['tracePath']
        source_hash = digest(project)
        if source_hash != case['sourceProjectSha256'] or digest(trace) != case['traceSha256']:
            raise ValueError(f'Archived physical evidence changed: {stem}')
        if (not current and case['selected']['state'] != case['case']) or len(case['allRuleOutcomes']) != 28:
            raise ValueError(f'Incomplete native outcomes: {stem}')
        if current:
            record = json.loads(gzip.decompress(trace.read_bytes()))
            if record['evaluation']['results'] != case['allRuleOutcomes'] or record['project'] != json.loads(project.read_text()):
                raise ValueError(f'Physical record/source/outcomes disagree: {stem}')
            if abs(record['trace']['combinedEnergyBalanceResidualJ']) >= 1e-3:
                raise ValueError(f'Physical conservation bound failed: {stem}')
        if source_hash not in unique:
            target = output / source_hash
            target.mkdir(exist_ok=True)
            captured = target / 'project-input.json'
            captured.write_bytes(project.read_bytes())
            process = subprocess.run([str(cli), 'compile-asserted', str(captured)], cwd=ROOT,
                                     capture_output=True, text=True)
            (target / 'compile.log').write_text(process.stderr)
            process.check_returncode()
            asserted = target / 'asserted.ttl'
            asserted.write_text(process.stdout)
            topbraid, jena = target / 'topbraid', target / 'jena'
            run([sys.executable, ROOT / 'scripts/reference_topbraid.py', asserted,
                 '--output', topbraid], target / 'topbraid.log')
            run([sys.executable, ROOT / 'scripts/reference_jena.py', asserted,
                 '--oracle', topbraid, '--output', jena], target / 'jena.log')
            results = {name: json.loads((directory / 'result.json').read_text())
                       for name, directory in [('topbraid', topbraid), ('jena', jena)]}
            for name, result in results.items():
                if not result['conforms'] or result['reportResults']:
                    raise ValueError(f'External {name} rejected physical project {stem}')
            unique[source_hash] = {'sourceProjectSha256': source_hash,
                                  'assertedSha256': digest(asserted),
                                  'path': str(target.relative_to(output)), 'results': results}
            print(f'{stem}: external validators pass ({len(unique)} unique projects)', flush=True)
        identity = {'id': stem} if current else {'rule': case['rule'], 'case': case['case']}
        matrix.append({**identity,
                       'sourceProjectSha256': source_hash,
                       'oracle': unique[source_hash]['path']})
        (output / 'matrix.json').write_text(json.dumps({'cases': matrix, 'projects': list(unique.values())}, indent=2) + '\n')
    # A malformed declared Fan must trigger real constraints in both validators.
    first = output / next(iter(unique))
    invalid = output / 'invalid-fan.ttl'
    invalid.write_text((first / 'asserted.ttl').read_text() + '\n<urn:ace:oracle:invalid-fan> a <http://data.ashrae.org/standard223#Fan> .\n')
    bad_top, bad_jena = output / 'invalid-topbraid', output / 'invalid-jena'
    run([sys.executable, ROOT / 'scripts/reference_topbraid.py', invalid,
         '--output', bad_top], output / 'invalid-topbraid.log')
    run([sys.executable, ROOT / 'scripts/reference_jena.py', invalid,
         '--oracle', bad_top, '--output', bad_jena, '--allow-nonconforming'], output / 'invalid-jena.log')
    for directory in [bad_top, bad_jena]:
        result = json.loads((directory / 'result.json').read_text())
        if result['conforms'] or result['reportResults'] == 0:
            raise ValueError('External validator missed invalid Fan negative control')
    summary = {'physicalCases': len(matrix), 'uniqueProjects': len(unique),
               'bothConstraintEnginesConform': True, 'negativeControlRejectedByBoth': True,
               'independentSecondAFEngine': False, 'scenarioSchema': report.get('schema', 'historical56'), 'scope': report.get('scope')}
    (output / 'result.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(summary))


if __name__ == '__main__':
    main()
