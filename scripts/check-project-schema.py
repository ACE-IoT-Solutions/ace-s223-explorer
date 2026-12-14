#!/usr/bin/env python3
"""Validate shipped project inputs and typed negatives against both generated schemas."""
import argparse
import hashlib
import importlib.metadata
import json
import os
from pathlib import Path
import subprocess
import jsonschema

ROOT = Path(__file__).resolve().parents[1]

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--output', type=Path, default=ROOT/'verification/third-pass/project-schema.json')
    args = parser.parse_args()
    contract = ROOT/'contracts/pid-project-v1.schema.json'
    public = ROOT/'web/public/project-schema.json'
    assert contract.read_bytes() == public.read_bytes(), 'Contract/public project schemas differ'
    schema = json.loads(contract.read_text())
    jsonschema.Draft202012Validator.check_schema(schema)
    validator = jsonschema.Draft202012Validator(schema)
    rows = []
    for path in sorted((ROOT/'examples').glob('*.json')):
        doc = json.loads(path.read_text())
        if not isinstance(doc, dict) or 'schema' not in doc:
            continue
        migrated = doc['schema'] == 'pid-project-v0'
        if migrated:
            cli = os.environ.get('S223_NATIVE_CLI', str(ROOT/'target/release/s223-cli'))
            result = subprocess.run([cli,'normalize-project',str(path)],check=True,capture_output=True,text=True)
            doc = json.loads(result.stdout)
        errors = sorted(validator.iter_errors(doc),key=lambda error:str(list(error.path)))
        assert not errors, '\n'.join(f'{path.name} {list(e.path)}: {e.message}' for e in errors)
        rows.append({'path':str(path.relative_to(ROOT)),'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'legacyMigratedBeforeV1Validation':migrated})
    reference = json.loads((ROOT/'examples/single-duct-vav.json').read_text())
    negatives = {}
    for name, mutate in [
        ('unknown-field',lambda d:d.update(unrecognized=True)),
        ('semantic-role-type',lambda d:d['equipment'][0]['ports'][0].update(semanticRole=17)),
        ('function-wire-type',lambda d:d.update(functionWires=[{'from':17,'to':False}])),
        ('parameter-type',lambda d:d['functionBlocks'][0].update(parameters={'k':'untyped'})),
    ]:
        invalid = json.loads(json.dumps(reference)); mutate(invalid)
        errors = list(validator.iter_errors(invalid)); assert errors,name
        negatives[name] = len(errors)
    args.output.parent.mkdir(parents=True,exist_ok=True)
    result = {'validator':'jsonschema','version':importlib.metadata.version('jsonschema'),'draft':'2020-12','schemaSha256':hashlib.sha256(contract.read_bytes()).hexdigest(),'projects':rows,'rejectedNegatives':negatives}
    args.output.write_text(json.dumps(result,indent=2)+'\n')
    print(f'{len(rows)} shipped project inputs conform; {len(negatives)} malformed controls rejected.')

if __name__ == '__main__':
    main()
