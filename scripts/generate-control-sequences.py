"""Generate four explicitly wired control/physical examples using the pinned CDL0.2 registry.

All commands, boundary samples and assumptions are authored teaching inputs;
no sequence is derived from Guideline36 or silently treated as plant physics.
"""
import argparse, copy, json
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description='Generate graph-wired CDL0.2 sequence examples from actual physical fixtures')
parser.add_argument('--check', action='store_true')
parser.add_argument('--output', type=Path, default=ROOT / 'examples')
args = parser.parse_args()
CHECK = args.check
OUT = args.output
if not CHECK:
    OUT.mkdir(parents=True, exist_ok=True)
CATALOG = {t['id']: t for t in json.load(open(ROOT / 'ontology/catalog.json'))['templates']}

def write(name, text):
    target = OUT / name
    if CHECK:
        if not target.exists() or target.read_text() != text:
            raise SystemExit('Generated sequence differs: ' + str(target))
    else:
        target.write_text(text)
CORE = 'http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.'
Q = 'http://qudt.org/vocab/quantitykind/'
U = 'http://qudt.org/vocab/unit/'

def value(x):
    if isinstance(x, bool):
        return {'type': 'boolean', 'value': x}
    if isinstance(x, int):
        return {'type': 'integer', 'value': x}
    if isinstance(x, float):
        return {'type': 'real', 'value': x}
    if isinstance(x, list):
        return {'type': 'array', 'value': [value(y) for y in x]}
    return {'type': 'enumeration', 'value': x}

def fn(id, cls, params=None, bindings=None, x=0, y=0):
    return {'id': id, 'equipment': 'ahu', 'classIri': CORE + cls, 'parameters': {k: value(v) for k, v in (params or {}).items()}, 'bindings': [{'port': a, 'property': b} for a, b in (bindings or {}).items()], 'layout': {'x': x, 'y': y}}

def wire(p, id, src, sp, dst, dp):
    p.setdefault('functionWires', []).append({'id': id, 'from': {'functionId': src, 'port': sp}, 'to': {'functionId': dst, 'port': dp}})

def prop(p, id, owner, kind='DimensionlessRatio', unit='UNITLESS', v=None, behavior=None, aspects=None):
    d = {'id': id, 'owner': owner, 'name': id.replace('-', ' ').capitalize(), 'quantityKind': Q + kind, 'unit': U + unit, 'value': str(v) if v is not None else None}
    if behavior:
        d['behavior'] = behavior
    if aspects:
        d['aspects'] = aspects
    p['properties'].append(d)
    return d

def base(name, source='single-duct-vav'):
    p = json.load(open(ROOT / 'examples' / f'{source}.json'))
    p['project']['name'] = name
    p['functionBlocks'] = []
    p['functionWires'] = []
    for c in p['connections']:
        c['route'] = []
    return p
PI = {'controllerType': 'PI', 'k': 0.5, 'Ti': 60.0, 'r': 1.0, 'yMin': 0.0, 'yMax': 1.0, 'reverseActing': False}

def mark(p, id):
    next((x for x in p['properties'] if x['id'] == id))['behavior'] = 'actuatable'

def save(name, p, request, description):
    connected = {(end['equipment'], end['port']) for c in p['connections'] for end in [c['from'], c['to']]}
    for equipment in p['equipment']:
        template = CATALOG.get(equipment['template'], {})
        if template.get('equipmentRoles'):
            equipment['roles'] = template['equipmentRoles']
        for port in equipment['ports']:
            for a, b in template.get('pairedPorts', []):
                if port['id'] in [a, b]:
                    port['pairedWith'] = b if port['id'] == a else a
            if equipment['template'] == 'zone-air-space' and port['id'] == 'exhaust-out' and (equipment['id'], port['id']) not in connected:
                port['isOptional'] = True
    write(f'{name}.json', json.dumps(p, indent=2) + '\n')
    write(f'{name}-request.json', json.dumps(request, indent=2) + '\n')
    write(f'{name}.md', description + '\n')

def frames(p, steps, overrides):
    return {'timestepSeconds': 1, 'steps': steps, 'inputs': {key: [value(v) for v in vals] for key, vals in overrides.items()}}
p = base('Heating and cooling valve sequencing')
coil = copy.deepcopy(next((e for e in p['equipment'] if e['id'] == 'coil')))
coil.update(id='heating-coil', template='heating-coil', name='Heating coil', layout={'x': 500, 'y': 100})
for port in coil['ports']:
    if 'water' in port['id']:
        port['medium'] = 'hot-water'
        port.pop('mapsTo', None)
valve = copy.deepcopy(next((e for e in p['equipment'] if e['id'] == 'valve')))
valve.update(id='heating-valve', name='Heating valve', layout={'x': 400, 'y': 400})
for port in valve['ports']:
    port['medium'] = 'hot-water'
    port.pop('mapsTo', None)
    if port['id'] == 'water-in':
        port['mapsTo'] = {'equipment': 'ahu', 'port': 'hot-water-in'}
pump = copy.deepcopy(next((e for e in p['equipment'] if e['id'] == 'chw-pump')))
pump.update(id='heating-pump', name='Heating loop pump', layout={'x': 100, 'y': 500})
for port in pump['ports']:
    port['medium'] = 'hot-water'
    port.pop('mapsTo', None)
next((x for x in coil['ports'] if x['id'] == 'water-out'))['mapsTo'] = {'equipment': 'ahu', 'port': 'hot-water-out'}
p['equipment'] += [coil, valve, pump]
ahu = next((e for e in p['equipment'] if e['id'] == 'ahu'))
ahu['ports'] += [{'id': 'hot-water-in', 'role': 'inlet', 'medium': 'hot-water'}, {'id': 'hot-water-out', 'role': 'outlet', 'medium': 'hot-water'}]
connection = next((c for c in p['connections'] if c['from'] == {'equipment': 'filter', 'port': 'air-out'} and c['to']['equipment'] == 'coil'))
connection['to'] = {'equipment': 'heating-coil', 'port': 'air-in'}

def connect(p, id, a, ap, b, bp, medium):
    p['connections'].append({'id': id, 'from': {'equipment': a, 'port': ap}, 'to': {'equipment': b, 'port': bp}, 'route': []})
connect(p, 'heating-air', 'heating-coil', 'air-out', 'coil', 'air-in', 'air')
connect(p, 'heating-supply', 'heating-pump', 'water-out', 'ahu', 'hot-water-in', 'hot-water')
connect(p, 'heating-valve-coil', 'heating-valve', 'water-out', 'heating-coil', 'water-in', 'hot-water')
connect(p, 'heating-return', 'ahu', 'hot-water-out', 'heating-pump', 'water-in', 'hot-water')
prop(p, 'heating-setpoint', 'ahu', 'Temperature', 'DEG_C', aspects=['Aspect-Setpoint'])
prop(p, 'cooling-setpoint', 'ahu', 'Temperature', 'DEG_C', aspects=['Aspect-Setpoint'])
prop(p, 'sat-deadband', 'ahu', 'TemperatureDifference', 'DEG_C', 2)
next((x for x in p['properties'] if x['id'] == 'supply-temp'))['deadband'] = 'sat-deadband'
prop(p, 'heating-valve-command', 'heating-valve', behavior='actuatable')
mark(p, 'cooling-valve-command')
p['functionBlocks'] = [fn('heating-pi', 'Reals.PID', {**PI, 'reverseActing': True, 'k': 0.1, 'Ti': 300.0}, {'u_m': 'supply-temp'}, 100, 100), fn('cooling-pi', 'Reals.PID', {**PI, 'k': 0.3, 'Ti': 120.0}, {'u_m': 'supply-temp'}, 100, 320), fn('heating-limit', 'Reals.Limiter', {'uMin': 0.0, 'uMax': 1.0}, {'y': 'heating-valve-command'}, 500, 100), fn('cooling-limit', 'Reals.Limiter', {'uMin': 0.0, 'uMax': 1.0}, {'y': 'cooling-valve-command'}, 500, 320)]
p['functionBlocks'] += [fn('half-deadband', 'Reals.MultiplyByParameter', {'k': 0.5}, {'u': 'sat-deadband'}, 0, 600), fn('negative-deadband', 'Reals.MultiplyByParameter', {'k': -1.0}, None, 300, 600), fn('heating-setpoint-block', 'Reals.Add', {}, {'u1': 'supply-temp-setpoint', 'y': 'heating-setpoint'}, 600, 600), fn('cooling-setpoint-block', 'Reals.Add', {}, {'u1': 'supply-temp-setpoint', 'y': 'cooling-setpoint'}, 600, 850)]
for id, a, ap, b, bp in [('negative-band', 'half-deadband', 'y', 'negative-deadband', 'u'), ('lower-band', 'negative-deadband', 'y', 'heating-setpoint-block', 'u2'), ('upper-band', 'half-deadband', 'y', 'cooling-setpoint-block', 'u2'), ('heating-sp', 'heating-setpoint-block', 'y', 'heating-pi', 'u_s'), ('cooling-sp', 'cooling-setpoint-block', 'y', 'cooling-pi', 'u_s')]:
    wire(p, id, a, ap, b, bp)
wire(p, 'heating-chain', 'heating-pi', 'y', 'heating-limit', 'u')
wire(p, 'cooling-chain', 'cooling-pi', 'y', 'cooling-limit', 'u')
steps = 360
request = frames(p, steps, {'supply-temp-setpoint': [21.0] * steps, 'sat-deadband': [2.0] * steps, 'supply-temp': [30.0] * 120 + [21.0] * 120 + [14.0] * 120})
save('sequence-heating-cooling', p, request, 'Independent heating/cooling PI loops with a 20–22 C deadband, exact shared SAT observation, limiter interoperation, and distinct physical coil/valve circuits. Standalone request supplies explicit temperature samples; no G36 claim.')
p = base('Economizer damper interoperation', 'economizer-dual-path')
steps = 240
prop(p, 'mixed-air-setpoint', 'ahu', 'Temperature', 'DEG_C', 21, aspects=['Aspect-Setpoint'])
next((x for x in p['properties'] if x['id'] == 'mixed-temperature'))['setpoint'] = 'mixed-air-setpoint'
next((x for x in p['properties'] if x['id'] == 'supply-temp-setpoint'))['value'] = '21.0'
for id, owner in [('outdoor-damper-command', 'outdoor-air-damper'), ('return-damper-command', 'return-air-damper'), ('relief-damper-command', 'relief-damper')]:
    prop(p, id, owner, behavior='actuatable')
p['functionBlocks'] = [fn('outdoor-favorable', 'Reals.Less', {'h': 0.5}, {'u1': 'outdoor-temperature', 'u2': 'return-temperature'}, 0, 0), fn('outdoor-above-freeze', 'Reals.GreaterThreshold', {'t': 5.0, 'h': 0.5}, {'u': 'outdoor-temperature'}, 0, 220), fn('economizer-enable', 'Logical.And', {}, None, 320, 100), fn('mixed-air-pi', 'Reals.PID', {**PI, 'k': 0.1, 'Ti': 300.0, 'yMin': 0.2}, {'u_s': 'mixed-air-setpoint', 'u_m': 'mixed-temperature'}, 320, 360), fn('minimum-outdoor', 'Reals.Sources.Constant', {'k': 0.2}, None, 320, 560), fn('outdoor-select', 'Reals.Switch', {}, {'y': 'outdoor-damper-command'}, 700, 100), fn('negate-outdoor', 'Reals.MultiplyByParameter', {'k': -1.0}, None, 1040, 100), fn('return-complement', 'Reals.AddParameter', {'p': 1.0}, {'y': 'return-damper-command'}, 1380, 100), fn('relief-follow', 'Reals.MultiplyByParameter', {'k': 1.0}, {'y': 'relief-damper-command'}, 1040, 380)]
for id, a, ap, b, bp in [('favorable', 'outdoor-favorable', 'y', 'economizer-enable', 'u1'), ('freeze', 'outdoor-above-freeze', 'y', 'economizer-enable', 'u2'), ('enable', 'economizer-enable', 'y', 'outdoor-select', 'u2'), ('free-cooling', 'mixed-air-pi', 'y', 'outdoor-select', 'u1'), ('minimum', 'minimum-outdoor', 'y', 'outdoor-select', 'u3'), ('opposed', 'outdoor-select', 'y', 'negate-outdoor', 'u'), ('return', 'negate-outdoor', 'y', 'return-complement', 'u'), ('relief', 'outdoor-select', 'y', 'relief-follow', 'u')]:
    wire(p, id, a, ap, b, bp)
request = frames(p, steps, {'outdoor-temperature': [10.0] * 120 + [32.0] * 120, 'return-temperature': [25.0] * steps, 'mixed-temperature': [24.0] * steps, 'mixed-air-setpoint': [21.0] * steps})
save('sequence-economizer', p, request, 'Temperature-based economizer selection with a 5 C lower enable threshold, 20% minimum position, inverse return damper and relief following. This is explicit educational logic, not G36 or a calibrated damper-flow model.')
p = base('Supply fan static-pressure control')
p['equipment'].append({'id': 'duct-static-pressure-sensor', 'template': 'differential-pressure-sensor', 'name': 'Supply duct static pressure sensor', 'containedIn': 'ahu', 'layout': {'x': 800, 'y': 300}, 'ports': []})
pressure = prop(p, 'duct-static-pressure', 'ahu:supply-air-out', 'Pressure', 'PA', behavior='observable')
pressure['ofMedium'] = 'air'
pressure['setpoint'] = 'duct-static-pressure-setpoint'
prop(p, 'duct-static-pressure-setpoint', 'fan', 'Pressure', 'PA', 250, aspects=['Aspect-Setpoint'])
prop(p, 'fan-speed-command', 'fan', behavior='actuatable')
p['sensors'].append({'id': 'duct-static-pressure-observation', 'equipment': 'duct-static-pressure-sensor', 'observes': 'duct-static-pressure', 'property': 'duct-static-pressure', 'observationLocation': 'ahu:supply-air-out', 'referenceLocation': 'zone-air-space'})
p['functionBlocks'] = [fn('pressure-pi', 'Reals.PID', {**PI, 'reverseActing': True, 'r': 250.0, 'yMin': 0.2}, {'u_s': 'duct-static-pressure-setpoint', 'u_m': 'duct-static-pressure'}, 0, 0), fn('fan-slew', 'Reals.LimitSlewRate', {'raisingSlewRate': 0.05, 'fallingSlewRate': -0.05}, {'y': 'fan-speed-command'}, 420, 0)]
# The pinned inference can classify a speed-controlled fan as g36:FanWithVFD.
# Its inherited Fan constraint requires a distinct binary start/stop command.
# Author that enabled operating assumption as an actual Boolean source block.
p['properties'].append({'id': 'fan-enable-command', 'owner': 'fan', 'name': 'Fan enable command', 'quantityKind': '', 'unit': '', 'enumerationKind': 'Binary-OnOff', 'behavior': 'actuatable'})
p['functionBlocks'].append(fn('fan-enable', 'Logical.Sources.Constant', {'k': True}, {'y': 'fan-enable-command'}, 420, 220))
wire(p, 'pressure-to-fan', 'pressure-pi', 'y', 'fan-slew', 'u')
steps = 240
request = frames(p, steps, {'duct-static-pressure-setpoint': [250.0] * steps, 'duct-static-pressure': [100.0] * 120 + [400.0] * 120})
save('sequence-fan-pressure', p, request, 'Reverse-acting pressure PID scaled by250 Pa, minimum20% command, and explicit rate limiter. Pressure samples are declared inputs; the thermal model does not pretend to solve fan pressure from speed.')
p = base('Zone demand supply-air temperature reset', 'branched-air-water')
old = json.load(open(ROOT / 'examples/branched-air-water.json'))['functionBlocks']
steps = 240
zone2 = copy.deepcopy(next(e for e in p['equipment'] if e['id'] == 'zone-air-space'))
zone2.update(id='zone-2-air-space', name='Second zone air domain', layout={'x': 2550, 'y': 750})
p['equipment'].append(zone2)
p['zones'].append({'id': 'zone-2', 'name': 'Second demand zone', 'airSpace': 'zone-2-air-space'})
for node, ports in [('zone-supply-split', [('in', 'inlet'), ('a', 'outlet'), ('b', 'outlet')]), ('zone-return-merge', [('a', 'inlet'), ('b', 'inlet'), ('out', 'outlet')])]:
    p['equipment'].append({'id': node, 'template': 'junction', 'name': node, 'ports': [{'id': id, 'medium': 'air', 'role': role} for id, role in ports], 'layout': {'x': 2350, 'y': 500}})
p['connections'] = [c for c in p['connections'] if c['id'] not in ['c10', 'c11']]
for id, src, sp, dst, dp in [('vav-to-zones', 'vav', 'air-out', 'zone-supply-split', 'in'), ('zone-one-supply', 'zone-supply-split', 'a', 'zone-air-space', 'supply-in'), ('zone-two-supply', 'zone-supply-split', 'b', 'zone-2-air-space', 'supply-in'), ('zone-one-return', 'zone-air-space', 'return-out', 'zone-return-merge', 'a'), ('zone-two-return', 'zone-2-air-space', 'return-out', 'zone-return-merge', 'b'), ('zones-to-ahu', 'zone-return-merge', 'out', 'ahu', 'return-air-in')]:
    p['connections'].append({'id': id, 'from': {'equipment': src, 'port': sp}, 'to': {'equipment': dst, 'port': dp}, 'route': []})
spaces = ['zone-air-space', 'zone-2-air-space']
for i, owner in enumerate(spaces[:2], 1):
    prop(p, f'zone-demand-{i}', owner, v=0.5)  # Declared external demand input, without an invented Sensor
prop(p, 'reset-supply-setpoint', 'ahu', 'Temperature', 'DEG_C', aspects=['Aspect-Setpoint'])
p['functionBlocks'] = [fn('maximum-zone-demand', 'Reals.MultiMax', {'nin': 2}, {'u[1]': 'zone-demand-1', 'u[2]': 'zone-demand-2'}, 0, 0), fn('reset-line', 'Reals.Line', {'limitBelow': True, 'limitAbove': True}, {'y': 'reset-supply-setpoint'}, 400, 0)]
for id, k in [('reset-x-low', 0.0), ('reset-x-high', 1.0), ('reset-warm', 23.0), ('reset-cool', 21.0)]:
    p['functionBlocks'].append(fn(id, 'Reals.Sources.Constant', {'k': k}, None, 0, 250 + len(p['functionBlocks']) * 100))
for id, source, target in [('reset-demand', 'maximum-zone-demand', 'u'), ('reset-low', 'reset-x-low', 'x1'), ('reset-high', 'reset-x-high', 'x2'), ('reset-warm-edge', 'reset-warm', 'f1'), ('reset-cool-edge', 'reset-cool', 'f2')]:
    wire(p, id, source, 'y', 'reset-line', target)
for i, block in enumerate(old, 1):
    b = {v['port']: v['property'] for v in block['bindings']}
    mark(p, b['y'])
    p['functionBlocks'].append(fn(f'branch-{i}-pi', 'Reals.PID', PI, {'u_m': b['u_m']}, 850, (i - 1) * 300))
    p['functionBlocks'].append(fn(f'branch-{i}-limit', 'Reals.Limiter', {'uMin': 0.0, 'uMax': 1.0}, {'y': b['y']}, 1250, (i - 1) * 300))
    wire(p, f'reset-to-branch-{i}', 'reset-line', 'y', f'branch-{i}-pi', 'u_s')
    wire(p, f'branch-{i}-actuation', f'branch-{i}-pi', 'y', f'branch-{i}-limit', 'u')
    next((x for x in p['properties'] if x['id'] == b['u_m']))['setpoint'] = 'reset-supply-setpoint'
request = frames(p, steps, {'zone-demand-1': [0.0] * 120 + [0.2] * 120, 'zone-demand-2': [0.0] * 120 + [1.0] * 120, **{next((v['property'] for v in b['bindings'] if v['port'] == 'u_m')): [21.5] * steps for b in old}})
save('sequence-supply-reset', p, request, 'Indexed zone-demand inputs feed a standard MultiMax, explicit bounded affine23→21 C reset and both branch PI/limiter/physical-valve outputs. No trim-and-respond or G36 claim; demand samples are declared boundary inputs.')
print('Control sequence artifacts verified' if CHECK else 'Control sequence artifacts generated')
