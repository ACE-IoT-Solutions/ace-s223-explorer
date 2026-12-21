#!/usr/bin/env python3
"""Compare freshly imported validation graphs with pinned published Buildings results.

This is control trajectory verification, not whole-building/BOPTEST validation.
Never rewrites expected values or historical evidence. Nonmatching cases exit 1.
"""
import argparse
import bisect
import csv
import gzip
import hashlib
import json
import math
from pathlib import Path
import re
import subprocess
import tarfile
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
CASES = {
    'trim-respond': ('trim', 'Generic.Validation.TrimAndRespond'),
    'supply-temperature': ('supply', 'AHUs.MultiZone.VAV.SetPoints.Validation.SupplyTemperature'),
    'supply-fan': ('pressure', 'AHUs.MultiZone.VAV.SetPoints.Validation.SupplyFan'),
    'vav-reheat': ('reheat', 'TerminalUnits.Reheat.Validation.Controller'),
}


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def read_reference(text):
    """BuildingsPy reference series have their own uniform endpoint-based grid."""
    arrays = {}
    for line in text.splitlines():
        match = re.fullmatch(r'([^=\s]+)=(\[.*\])', line.strip())
        if not match:
            continue
        name, encoded = match.groups()
        if name in arrays:
            raise ValueError('Duplicate reference variable: ' + name)
        values = json.loads(encoded)
        if len(values) < 2 or any(type(v) not in (int, float) or not math.isfinite(v) for v in values):
            raise ValueError('Invalid reference values: ' + name)
        arrays[name] = values
    endpoints = arrays.pop('time')
    if len(endpoints) != 2 or endpoints[0] != 0 or endpoints[1] <= 0 or not arrays:
        raise ValueError('Expected a nonempty, zero-origin endpoint-based reference')
    return endpoints, arrays


def compare(samples, endpoints, series, step, *, exact_discrete=False):
    if not samples:
        raise ValueError('Native run returned no samples')
    times = [row['timeSeconds'] for row in samples]
    if any(not math.isfinite(t) for t in times) or any(b <= a for a, b in zip(times, times[1:])):
        raise ValueError('Native time grid must be finite and strictly increasing')
    checks = []
    for name, values in series.items():
        native_values = [row[name] for row in samples]  # Missing variables fail, never disappear.
        if any(type(v) not in (bool, int, float) or not math.isfinite(v) for v in native_values):
            raise ValueError('Invalid native values: ' + name)
        kind = type(native_values[0])
        if any(type(v) is not kind for v in native_values):
            raise ValueError('Native variable changes type: ' + name)
        # Published BuildingsPy vectors are resampled floating-point data even
        # for integer/Boolean signals. Raw Modelica CSVs also get a separate
        # exact-discrete check; do not round or edit either reference.
        tolerance = 0 if exact_discrete and kind is not float else .001
        errors = []
        for i, expected in enumerate(values):
            t = endpoints[0] + (endpoints[1] - endpoints[0]) * i / (len(values) - 1)
            lo, hi = bisect.bisect_left(times, t-step-1e-7), bisect.bisect_right(times, t+step+1e-7)
            if lo == hi:
                raise ValueError(f'No native observation within one step of {name} at {t}')
            nearest = min(range(lo, hi), key=lambda j: abs(times[j]-t))
            best = min(range(lo, hi), key=lambda j: abs(float(native_values[j])-expected))
            errors.append({'time': t, 'reference': expected, 'nativeAtNearestTime': native_values[nearest],
                           'nearestTime': times[nearest], 'absoluteError': abs(float(native_values[nearest])-expected),
                           'errorWithinOneStep': abs(float(native_values[best])-expected), 'matchedTime': times[best]})
        failed = [row for row in errors if row['errorWithinOneStep'] > tolerance]
        checks.append({'variable': name, 'kind': kind.__name__, 'samples': len(values),
                       'valueTolerance': tolerance, 'timeToleranceSeconds': step,
                       'maxAbsoluteError': max(row['absoluteError'] for row in errors),
                       'maxErrorWithinOneStep': max(row['errorWithinOneStep'] for row in errors),
                       'maxReferenceDistanceFromInteger': max(abs(v-round(v)) for v in values) if kind is not float else None,
                       'failedSamples': len(failed), 'pass': not failed,
                       'worst': max(errors, key=lambda row: row['errorWithinOneStep']), 'comparisons': errors})
    return checks


def run_case(name, args, pin, tools):
    stem, relative = CASES[name]
    cls = 'Buildings.Controls.OBC.ASHRAE.G36.' + relative
    folder = args.output / name
    folder.mkdir(parents=True, exist_ok=True)
    reference_path = 'Buildings/Resources/ReferenceResults/Dymola/' + cls.replace('.', '_') + '.txt'
    url = f"https://raw.githubusercontent.com/lbl-srg/modelica-buildings/{pin['commit']}/{reference_path}"
    with urllib.request.urlopen(url, timeout=60) as response:
        published = response.read()
    local = Path(tools['buildingsRoot']) / reference_path
    if published != local.read_bytes():
        raise ValueError('Published reference differs from pinned local source')
    (folder / 'published-reference.txt').write_bytes(published)
    endpoints, series = read_reference(published.decode())
    document = args.validation / ('validation-' + stem) / 'document.json'
    evidence_path = document.with_name('import.json')
    evidence = json.loads(evidence_path.read_text())
    source_root = Path(tools['buildingsRoot'])
    archive_path = ROOT / 'target/followup-tools/modelica-buildings-d3d8e6f.tar.gz'
    with tarfile.open(archive_path) as archive:
        prefix = 'modelica-buildings-' + pin['commit'] + '/'
        # Verify every imported source file and the expected vector against the pinned archive.
        for path in [*evidence['sources'], reference_path]:
            archived = archive.extractfile(prefix + path).read()
            if archived != (source_root / path).read_bytes():
                raise ValueError('Source differs from pinned archive: ' + path)
    shutil_copy = lambda src, dst: Path(dst).write_bytes(Path(src).read_bytes())
    shutil_copy(document, folder / 'document.json')
    shutil_copy(evidence_path, folder / 'import.json')
    count = round(endpoints[1] / args.step)
    if abs(count * args.step - endpoints[1]) > 1e-7:
        raise ValueError('Step must divide the reference duration')
    record = set()
    for values in series.values():
        for i in range(len(values)):
            t = endpoints[1]*i/(len(values)-1)
            center = round(t/args.step)
            record.update(j for j in range(center-1, center+2) if 0 <= j <= count)
    if args.modelica_references:
        for t in range(0, round(endpoints[1])+1, 30):
            center = round(t/args.step)
            record.update(j for j in range(center-1, center+2) if 0 <= j <= count)
    request = {'frames': [{'dt': 0 if i == 0 else args.step, 'time': round(i*args.step, 9),
                          'inputs': {}, 'record': i in record} for i in range(count+1)],
               'outputs': list(series)}
    request_path = folder / 'request.json'
    request_path.write_text(json.dumps(request))
    run = subprocess.run([str(args.native), 'run', str(document), str(request_path)],
                         capture_output=True, text=True, timeout=600)
    (folder / 'native-stderr.log').write_text(run.stderr)
    if run.returncode:
        raise ValueError('Native execution failed: ' + run.stderr[-2000:])
    samples = json.loads(run.stdout)
    (folder / 'native.json.gz').write_bytes(gzip.compress(run.stdout.encode(), mtime=0))
    checks = compare(samples, endpoints, series, args.step)
    source_checks = []
    source_receipt = None
    if args.modelica_references:
        reference_dir = args.modelica_references / name
        source_path = reference_dir / 'reference.csv'
        source_receipt = json.loads((reference_dir/'execution.json').read_text())
        if source_receipt['sourceSha256'] != digest(source_root/(cls.replace('.', '/')+'.mo')) or source_receipt['csvSha256'] != digest(source_path):
            raise ValueError('Fresh Modelica source/CSV receipt mismatch')
        rows = {}
        with source_path.open() as stream:
            for row in csv.DictReader(stream):
                t = float(row['time'])
                if abs(t-round(t/30)*30) < 1e-7:
                    rows[round(t/30)*30] = row
        expected_times = list(range(0, round(endpoints[1])+1, 30))
        if sorted(rows) != expected_times:
            raise ValueError('Modelica CSV does not cover every regular reference time')
        source_series = {key:[float(rows[t][key]) for t in expected_times] for key in series}
        source_checks = compare(samples, endpoints, source_series, args.step, exact_discrete=True)
        (folder/'modelica-comparison.json').write_text(json.dumps({'checks':source_checks,'execution':source_receipt},indent=2)+'\n')
    result = {'status': 'pass' if all(c['pass'] for c in [*checks,*source_checks]) else 'fail',
              'class': cls, 'publishedReferenceUrl': url, 'publishedReferenceSha256': digest(local),
              'sourceClassSha256': digest(source_root / (cls.replace('.', '/')+'.mo')),
              'documentSha256': digest(document), 'importSha256': digest(evidence_path),
              'requestSha256': digest(request_path), 'nativeSha256': digest(args.native),
              'nativeStepSeconds': args.step, 'publishedVariables': len(series),
              'publishedValueTolerance': .001, 'publishedPolicy': 'Absolute 0.001 in source units on every published floating-point reference vector; at most one native step of time alignment. No relative-value tolerance. Not a certification or a claim to execute BuildingsPy/funnel.',
              'freshModelicaComparison': source_receipt,
              'freshModelicaExactDiscretePass': all(c['pass'] for c in source_checks if c['kind']!='float') if source_checks else None,
              'publishedSamples': sum(len(v) for v in series.values()), 'nativeRecordedSamples': len(samples),
              'scope': 'Every variable in the pinned published Dymola reference, including inputs, internal signals and outputs; complete unmodified validation graph via current CXF codec and CDL execution engine. No variable or event-grid sample excluded.',
              'checks': checks}
    (folder / 'result.json').write_text(json.dumps(result, indent=2)+'\n')
    return result


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--output', required=True, type=Path)
    p.add_argument('--validation', required=True, type=Path, help='Fresh build-g36-import.py --validation-output directory')
    p.add_argument('--native', type=Path, default=ROOT/'target/release/g36-tools')
    p.add_argument('--tools', type=Path, default=ROOT/'target/followup-tools/tool-paths.json')
    p.add_argument('--step', type=float, default=1)
    p.add_argument('--case', choices=CASES, action='append')
    p.add_argument('--modelica-references', type=Path, help='Optional fresh check-g36-buildings-reference.py outputs, one directory per case; also enforce exact raw discrete values')
    args = p.parse_args()
    if not math.isfinite(args.step) or not 0 < args.step <= 1:
        p.error('step must be finite, positive and at most one second')
    args.output = args.output.resolve(); args.validation = args.validation.resolve(); args.native = args.native.resolve()
    args.output.mkdir(parents=True, exist_ok=True)
    pin = json.loads((ROOT/'data/g36/source-pin.json').read_text())
    tools = json.loads(args.tools.read_text())
    if digest(ROOT/'target/followup-tools/modelica-buildings-d3d8e6f.tar.gz') != pin['sha256']:
        raise ValueError('Buildings archive checksum mismatch')
    results = {}
    for name in args.case or CASES:
        try:
            result = run_case(name, args, pin, tools)
            results[name] = {key: value for key, value in result.items() if key != 'checks'}
            print(name, result['status'], 'variables', result['publishedVariables'],
                  'failed samples', sum(c['failedSamples'] for c in result['checks']), flush=True)
        except Exception as error:
            results[name] = {'status': 'error', 'diagnostic': str(error)}
            print(name, 'error', str(error), flush=True)
    summary = {'status': 'pass' if all(r['status']=='pass' for r in results.values()) else 'fail',
               'buildingsVersion': pin['version'], 'buildingsCommit': pin['commit'],
               'buildingsArchiveSha256': pin['sha256'], 'checkerSha256': digest(__file__),
               'importerSha256': digest(ROOT/'scripts/import-buildings-g36.py'),
               'nativeSha256': digest(args.native), 'results': results,
               'notClaimed': 'BOPTEST scores, field calibration, complete S223-to-plant equivalence, whole-building energy/comfort validation, or agreement between unspecified Buildings editions.'}
    (args.output/'result.json').write_text(json.dumps(summary, indent=2)+'\n')
    raise SystemExit(0 if summary['status']=='pass' else 1)

if __name__ == '__main__':
    main()
