#!/usr/bin/env python3
"""Compare general native thermal networks with unchanged published VDI 6007 runs.

Requires the earlier independently executed source receipts (or freshly rerun
check-vdi-building-admission.py output). Never regenerates expected data from
the native solver. The earlier air/water API admission remains blocked.
"""
import argparse
import copy
import csv
import gzip
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CADENCES = (300, 150, 60, 30)
# Declared before executing the comparison: point/mean continuous-model error
# at 60s, published rounded hourly table error, and integrated energy residual.
CRITERIA = {'referenceError60sK': 0.02, 'publishedHourlyErrorK': 0.15,
            'energyResidualJ': 0.05, 'minimumRefinementRatio': 1.6}


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def write(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False) + '\n')


def signal(value):
    return {'points': [{'timeSeconds': 0, 'value': value}], 'interpolation': 'step'}


def gain(scale=1):
    return {'points': [{'timeSeconds': t, 'value': v * scale}
                       for t, v in [(0, 0), (21600, 1000), (64800, 0)]],
            'interpolation': 'step', 'periodSeconds': 86400}


def request(number, source_url):
    """Faithful RC translation of the two published models, not fitted parameters."""
    capacities = {'air': 0, 'exterior-surface': 0, 'interior-surface': 0,
                  'exterior-mass': 1600848.94, 'interior-mass': 14836354.6282,
                  'outside-surface': 0, 'outdoor': 0}
    nodes = [{'id': id, 'spaceId': 'urn:pid:room-validation:entity:room-a',
              'capacityJPerK': capacity, 'initialTemperatureC': 22}
             for id, capacity in capacities.items()]
    by_id = {n['id']: n for n in nodes}
    by_id['outdoor']['prescribedTemperatureC'] = signal(22)
    if number == 1:
        by_id['air']['heatInputW'] = gain()
    else:
        by_id['exterior-surface']['heatInputW'] = gain(10.5 / 86)
        by_id['interior-surface']['heatInputW'] = gain(75.5 / 86)
    paths = [('air', 'exterior-surface', 2.7 * 10.5, 'convection'),
             ('air', 'interior-surface', 2.24 * 75.5, 'convection'),
             ('exterior-surface', 'interior-surface', 5 * min(10.5, 75.5), 'linearizedRadiation'),
             ('exterior-surface', 'exterior-mass', 1 / 0.00436791293674, 'conduction'),
             ('interior-surface', 'interior-mass', 1 / 0.000595693407511, 'conduction'),
             ('exterior-mass', 'outside-surface', 1 / 0.03895919557, 'conduction'),
             ('outside-surface', 'outdoor', 25 * 10.5, 'convection')]
    return {'parameterSource': source_url, 'durationSeconds': 5184000,
            'timestepSeconds': 60, 'outputIntervalSeconds': 3600, 'nodes': nodes,
            'links': [{'id': f'{a}-{b}', 'from': a, 'to': b,
                       'conductanceWPerK': g, 'kind': kind} for a, b, g, kind in paths]}


def compare(result, reference):
    means, points, published = [], [], []
    for sample in result['samples'][1:]:
        time = sample['timeSeconds']
        row = reference[time]
        mean = sample['intervalMeanTemperaturesC']['air']
        means.append(abs(mean - (float(row['mean.y']) - 273.15)))
        points.append(abs(sample['temperaturesC']['air'] - (float(row['thermalZoneTwoElements.TAir']) - 273.15)))
        if 3600 <= time <= 86400 or 781200 <= time <= 864000 or 5101200 <= time <= 5184000:
            published.append(abs(mean - (float(row['reference.y[1]']) - 273.15)))
    return {'maximumHourlyMeanErrorK': max(means), 'maximumPointErrorK': max(points),
            'maximumPublishedHourlyErrorK': max(published), 'hoursCompared': len(means),
            'publishedHoursCompared': len(published),
            'maximumNodeEnergyResidualJ': max(abs(b['residualJ']) for b in result['balances'].values()),
            'globalEnergyResidualJ': result['energyResidualJ']}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reference', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--cli', type=Path, default=ROOT / 'target/release/s223-cli')
    parser.add_argument('--graph', type=Path, default=ROOT / 'target/building-validation-2026-12-14/driver/rooms/model-without-source-project.trig')
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=False)
    receipts = json.loads((args.reference / 'result.json').read_text())
    pin = json.loads((ROOT / 'data/g36/source-pin.json').read_text())
    assert receipts['buildingsCommit'] == pin['commit']
    graph = args.graph.resolve()
    (args.output / 'model.trig').write_bytes(graph.read_bytes())
    summaries = {}
    for number in (1, 2):
        name = f'TestCase{number}'
        source = receipts['results'][name]
        assert source['referenceStatus'] == 'pass' and source['sourceTerminalAssertionsPassed']
        csv_path = args.reference / name / 'reference.csv.gz'
        csv_bytes = gzip.decompress(csv_path.read_bytes())
        assert hashlib.sha256(csv_bytes).hexdigest() == source['csvSha256']
        # Last duplicate event row is the source's right limit and completed hourly mean.
        reference = {float(row['time']): row for row in csv.DictReader(csv_bytes.decode().splitlines())}
        folder = args.output / name
        folder.mkdir()
        (folder / 'reference.csv.gz').write_bytes(csv_path.read_bytes())
        write(folder / 'source-receipt.json', source)
        cases = {}
        for dt in CADENCES:
            req = request(number, source['sourceUrl'])
            req['timestepSeconds'] = dt
            path = folder / f'dt{dt}-request.json'
            write(path, req)
            run = subprocess.run([str(args.cli.resolve()), 'simulate-thermal-graph', str(graph), str(path.resolve())], capture_output=True, timeout=120)
            (folder / f'dt{dt}-stderr.log').write_bytes(run.stderr)
            actual = json.loads(run.stdout)
            assert run.returncode == 0 and actual['result'] is not None, actual.get('diagnostics')
            (folder / f'dt{dt}-native.json.gz').write_bytes(gzip.compress(run.stdout, mtime=0))
            result = actual['result']
            measured = compare(result, reference)
            assert measured['hoursCompared'] == 1440 and measured['publishedHoursCompared'] == 72
            assert max(abs(measured['globalEnergyResidualJ']), measured['maximumNodeEnergyResidualJ']) < CRITERIA['energyResidualJ'], measured
            assert measured['maximumPublishedHourlyErrorK'] < CRITERIA['publishedHourlyErrorK'], measured
            if dt <= 60:
                assert max(measured['maximumHourlyMeanErrorK'], measured['maximumPointErrorK']) < CRITERIA['referenceError60sK'], measured
            cases[str(dt)] = measured
            print(name, dt, measured, flush=True)
        for coarse, fine in zip(CADENCES, CADENCES[1:]):
            ratio = cases[str(coarse)]['maximumHourlyMeanErrorK'] / cases[str(fine)]['maximumHourlyMeanErrorK']
            # Expected first-order refinement scaled for the actual cadence ratio.
            assert ratio > 1 + (coarse / fine - 1) * (CRITERIA['minimumRefinementRatio'] - 1), ratio
        # Deliberately remove radiation or substitute the Case 1 air-gain path
        # for Case 2. Conserving a wrong model must not be enough to pass.
        bad = request(number, source['sourceUrl'])
        if number == 1:
            bad['nodes'][3]['capacityJPerK'] *= 3
        else:
            bad = request(1, source['sourceUrl'])
        path = folder / 'wrong-physics-request.json'
        write(path, bad)
        run = subprocess.run([str(args.cli.resolve()), 'simulate-thermal-graph', str(graph), str(path.resolve())], capture_output=True, timeout=120, check=True)
        wrong = compare(json.loads(run.stdout)['result'], reference)
        (folder / 'wrong-physics-native.json.gz').write_bytes(gzip.compress(run.stdout, mtime=0))
        assert wrong['maximumHourlyMeanErrorK'] > CRITERIA['referenceError60sK'] * 10
        summaries[name] = {'status': 'pass', 'cadences': cases, 'negativeControl': wrong,
                           'sourceSha256': source['sourceSha256'], 'referenceCsvSha256': source['csvSha256']}
    write(args.output / 'result.json', {'status': 'pass', 'scope': 'standalone-linear-sensible-room-envelope',
          'wholeBuildingValidated': False, 'hvacCoupled': False,
          'criteria': CRITERIA, 'buildingsCommit': pin['commit'],
          'nativeCliSha256': sha(args.cli), 'graphSha256': sha(graph),
          'checkerSha256': sha(__file__), 'cases': summaries,
          'criterionScope': 'All 1440 hourly means and point temperatures against actual Modelica; 72 raw hourly comparisons to the original rounded published table (stricter than filtered tolerance at these times). Original continuous filtered/hysteresis assertion was executed externally, not reimplemented natively.'})


if __name__ == '__main__':
    main()
