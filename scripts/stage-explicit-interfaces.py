"""Stage authored example interface choices without changing live browser imports.

The shipped office-domain exhaust outlet is intentionally unused in these examples.
Its optional connection is now an explicit authored choice, not inferred by Rust
from disconnected topology. External/imported/saved models receive no such default.
"""
import argparse
import json
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument('--output', type=Path, default=ROOT / 'target/a20-authored-examples')
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=True)
catalog = {t["id"]: t for t in json.loads((ROOT / "ontology/catalog.json").read_text())["templates"]}
changes = []
for source in sorted((ROOT / 'examples').glob('*.json')):
    document = json.loads(source.read_text())
    if document.get('schema') != 'pid-project-v1':
        continue
    changed = []
    connected = {(end['equipment'], end['port']) for c in document['connections'] for end in [c['from'], c['to']]}
    for equipment in document['equipment']:
        template = catalog.get(equipment['template'], {})
        if template.get('equipmentRoles') and 'roles' not in equipment:
            equipment['roles'] = template['equipmentRoles']
        for port in equipment['ports']:
            if 'pairedWith' not in port:
                for a, b in template.get('pairedPorts', []):
                    if port['id'] in [a, b]:
                        port['pairedWith'] = b if port['id'] == a else a
        if equipment['template'] != 'zone-air-space':
            continue
        for port in equipment['ports']:
            if (port['id'] == 'exhaust-out' or source.stem in ['hot-water-plant', 'chilled-water-plant'] and port['id'] == 'return-out') and (equipment['id'], port['id']) not in connected:
                port['isOptional'] = True
                changed.append(f"{equipment['id']}:{port['id']}")
    (args.output / source.name).write_text(json.dumps(document, indent=2) + '\n')
    changes.append({'file': source.name, 'explicitOptionalExhaustInterfaces': changed})
(args.output / 'interface-choices.json').write_text(json.dumps(changes, indent=2) + '\n')
print(f'Staged {len(changes)} examples in {args.output}; live examples unchanged')
