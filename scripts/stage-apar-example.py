"""Stage an explicitly instrumented APAR teaching model; do not mutate live imports."""
import argparse
import json
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument('--output', type=Path, default=ROOT / 'target/a21-apar-ready')
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=True)
p = json.loads((ROOT / 'examples/sequence-heating-cooling.json').read_text())
p['project']['name'] = 'Instrumented heating/cooling AHU with graph-bound APAR'
for owner, location, signal in [('ahu', 'outdoor-air-in', 'outdoor-temperature'), ('ahu', 'return-air-in', 'return-temperature'), ('mixing-box', 'mixed-out', 'mixed-temperature')]:
    sensor = signal + '-sensor'
    p['equipment'].append({'id': sensor, 'template': 'temperature-sensor', 'name': signal.replace('-', ' ').title() + ' sensor', 'containedIn': 'ahu', 'layout': {'x': 900, 'y': 300}, 'brickContainer': None, 'ports': []})
    cp = owner + ':' + location
    p['properties'].append({'id': signal, 'name': signal.replace('-', ' ').title(), 'owner': cp, 'quantityKind': 'http://qudt.org/vocab/quantitykind/Temperature', 'unit': 'http://qudt.org/vocab/unit/DEG_C', 'behavior': 'observable', 'ofMedium': 'air'})
    p['sensors'].append({'id': signal + '-observation', 'equipment': sensor, 'observes': signal, 'property': signal, 'observationLocation': cp})
p['properties'].extend([
    {'id': 'outdoor-damper-command', 'owner': 'outdoor-air-damper', 'name': 'Declared minimum outdoor damper command', 'quantityKind': 'http://qudt.org/vocab/quantitykind/DimensionlessRatio', 'unit': 'http://qudt.org/vocab/unit/UNITLESS', 'behavior': 'actuatable'},
    {'id': 'fan-running-proof', 'owner': 'fan', 'name': 'Declared fan running proof', 'enumerationKind': 'Binary-OnOff', 'enumerationValue': 'OnOff-On', 'aspects': ['Aspect-OperatingStatus']},
    {'id': 'occupied-proof', 'owner': 'ahu', 'name': 'Declared occupied operating period', 'enumerationKind': 'Occupancy-Occupied', 'enumerationValue': 'Occupied-True'},
])
p['functionBlocks'].append({'id': 'minimum-outdoor-command', 'equipment': 'ahu', 'classIri': 'http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.Sources.Constant', 'parameters': {'k': {'type': 'real', 'value': 0.2}}, 'bindings': [{'port': 'y', 'property': 'outdoor-damper-command'}], 'layout': {'x': 900, 'y': 600}})
# This is an explicit authored choice for this shipped office-domain example.
for equipment in p['equipment']:
    if equipment['id'] == 'zone-air-space':
        for port in equipment['ports']:
            if port['id'] == 'exhaust-out':
                port['isOptional'] = True
catalog = {t['id']: t for t in json.loads((ROOT / 'ontology/catalog.json').read_text())['templates']}
for equipment in p['equipment']:
    roles = catalog.get(equipment['template'], {}).get('equipmentRoles', [])
    if roles:
        equipment['roles'] = roles
deadband = next(prop for prop in p['properties'] if prop['id'] == 'sat-deadband')
deadband['unit'] = 'http://qudt.org/vocab/unit/DEG_C'
deadband['quantityKind'] = 'http://qudt.org/vocab/quantitykind/TemperatureDifference'
request = json.loads((ROOT / 'examples/simulation-request.json').read_text())
request.update(durationSeconds=18000, timestepSeconds=15)
request['network'] = {'boundaryTemperaturesC': {'heating-pump': 45.0, 'chw-pump': 6.0}, 'boundaryFlowsKgS': {}, 'splitWeights': {}, 'nodeVolumesM3': {}, 'coilConductanceRatios': {}, 'defaultFlowKgS': None, 'pumpRatedFlowsKgS': {}, 'edgeResistances': {}, 'pumpHeads': {}, 'nodeThroughflowsKgS': {}}
parameters = {'samplePeriodSeconds': 15, 'smoothing': 1 - 0.9 ** 0.25, 'minimumOutdoorFraction': 0.2, 'minimumDamperPosition': 0.2, 'coolingChangeoverC': 20.0}
for name, value in [('apar-instrumented-ahu.json', p), ('apar-instrumented-ahu-request.json', request), ('apar-instrumented-ahu-parameters.json', parameters)]:
    (args.output / name).write_text(json.dumps(value, indent=2) + '\n')
(args.output / 'apar-instrumented-ahu.md').write_text('''This instrumented educational AHU has actual outdoor, return, mixed and supply temperature measurement CPs, graph-bound heating/cooling valve commands, a declared minimum outdoor damper command, and explicitly authored fan-running/occupied proofs. APAR bindings are discovered from those facts, without injected bindings or a canned controller-class requirement.

The independent hot/cold pump reservoirs are45°C and6°C. Minimum outside fraction and minimum damper command are both declared0.2. The thermal model uses the declared outside fraction; no calibrated command-to-damper-flow relationship is claimed. Fan-running and occupancy are explicit scenario proofs, not inferred from missing data or simulated fan/occupancy dynamics. APAR uses its cited default delays and uncertainties. The15-second data cadence uses the equivalent per-sample EWMA coefficient for the original60-second filter response; the configuration values in the parameters file are commissioned teaching assumptions.

A physical warm-water fault changes only the cold reservoir to24°C. Actual mechanical-cooling output saturates and the exact downstream supply measurement persistently misses setpoint, making APAR25 reachable from the shipped graph. This demonstrates that rule only; every other rule retains its own applicability and acceptance requirements.
''')
print(f'Staged APAR model/request/parameters in {args.output}; live examples unchanged')
