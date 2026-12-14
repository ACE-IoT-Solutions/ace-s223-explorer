#!/usr/bin/env python3
"""Publish A13's authored coverage evidence without maintaining a second class list."""
import argparse
import json
from pathlib import Path
ROOT = Path(__file__).resolve().parent.parent
source = ROOT / 'verification/a13-catalog.json'
target = ROOT / 'web/public/supported-subset.json'
source_data = json.loads(source.read_text())
keys = ['ontology', 'counts', 'catalog_template_count', 'automatic_template_count',
        'supported_equipment_classes', 'supported_sensor_classes',
        'unsupported_equipment_classes', 'unsupported_sensor_classes',
        'unsupported_template_defaults', 'simulation_support']
result = {'sourcePath': str(source.relative_to(ROOT)), **{key: source_data[key] for key in keys}}
content = json.dumps(result, indent=2, ensure_ascii=False) + '\n'
parser = argparse.ArgumentParser()
parser.add_argument('--check', action='store_true')
args = parser.parse_args()
if args.check:
    if not target.exists() or target.read_text() != content:
        raise SystemExit('Public coverage is stale; run scripts/generate-public-coverage.py')
else:
    target.write_text(content)
