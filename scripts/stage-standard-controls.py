"""Stage primary fixtures using the actual published PID, retaining legacy alias support."""
import argparse
import hashlib
import json
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument('--output', type=Path, default=ROOT / 'target/a21-standard-primaries')
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=True)
parameters = {name: {'type': kind, 'value': value} for name, kind, value in [
    ('controllerType', 'enumeration', 'PI'), ('r', 'real', 1.0), ('k', 'real', 0.5),
    ('Ti', 'real', 60.0), ('yMin', 'real', 0.0), ('yMax', 'real', 1.0),
    ('reverseActing', 'boolean', False),
]}
manifest = []
for name in ['single-duct-vav', 'branched-air-water', 'system-only-air-handler', 'economizer-dual-path']:
    document = json.loads((ROOT / 'examples' / f'{name}.json').read_text())
    changed = []
    for function in document['functionBlocks']:
        if function['classIri'] != 'urn:ace:s223-cdl:SupplyAirTemperatureControl':
            continue
        function['classIri'] = 'http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.PID'
        function['parameters'] = parameters
        changed.append(function['id'])
        for binding in function['bindings']:
            if binding['port'] == 'y':
                prop = next(p for p in document['properties'] if p['id'] == binding['property'])
                prop['behavior'] = 'observable-actuatable' if prop.get('behavior') in ['observable', 'observable-actuatable'] else 'actuatable'
    path = args.output / f'{name}.json'
    path.write_text(json.dumps(document, indent=2) + '\n')
    manifest.append({'source': str(path.relative_to(ROOT)), 'destination': f'examples/{name}.json', 'sha256': hashlib.sha256(path.read_bytes()).hexdigest(), 'standardizedFunctions': changed})
(args.output / 'manifest.json').write_text(json.dumps({'status': 'Staged only; primary reference uses actual standard PID with exact compatibility tuning', 'files': manifest, 'legacyPreserved': 'physical-air-handler-legacy.json and saved documents retain supported private alias'}, indent=2) + '\n')
print(json.dumps(manifest, indent=2))
