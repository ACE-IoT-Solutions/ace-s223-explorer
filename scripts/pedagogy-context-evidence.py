#!/usr/bin/env python3
"""Capture/check the actual PI teaching contrast, without certifying physics."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'verification/pedagogy-review-2026-12-20/context-experiment'
MODEL = ROOT / 'web/public/models/one-model-running.trig'
REQUEST = ROOT / 'web/public/models/one-model-simulation-request.json'
SETTING = ROOT / 'web/src/data/lesson-context-experiment.json'
PROPERTY = 'urn:pid:guideline36-two-zone:entity:supply-temp'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    if '--check' in sys.argv:
        receipt = json.loads((OUT / 'source.json').read_text())
        for path, digest in receipt['files'].items():
            assert sha(ROOT / path) == digest, path
        print('PI teaching contrast matches its captured inputs and outputs.')
        return
    setting = json.loads(SETTING.read_text())
    def statement(value):
        return f'<{setting["parameter"]}> <{setting["predicate"]}> "{value}"^^<{setting["datatype"]}> .'
    source = MODEL.read_text()
    old, new = statement(setting['before']), statement(setting['after'])
    assert source.count(old) == 1
    changed = source.replace(old, new)
    assert source.replace(old, '') == changed.replace(new, '')
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / 'before.trig').write_text(source)
    (OUT / 'changed.trig').write_text(changed)
    cli = Path(os.environ.get('S223_NATIVE_CLI', str(ROOT / 'target/release/s223-cli')))
    final = []
    for input_name, output_name in [('before.trig', 'before.json'), ('changed.trig', 'after.json')]:
        run = json.loads(subprocess.check_output([str(cli), 'simulate-graph', str(OUT / input_name), str(REQUEST)]))
        assert run['result'] is not None, run['diagnostics']
        final.append(next(series for series in run['series'] if series['propertyId'] == PROPERTY)['samples'][-1]['value'])
        (OUT / output_name).write_text(json.dumps(run, indent=2) + '\n')
    assert final[0] != final[1], 'This captured experiment must demonstrate a response contrast'
    result = {'scope': 'Functional native teaching contrast; not independent physics validation or human lab acceptance',
              's223BuildingFactsUnchanged': True, 'allOtherDatasetLinesUnchanged': True,
              'changedS231Statements': 1, 'supplyPropertyIri': PROPERTY,
              'finalSupplyTemperaturesC': final, 'requestSha256': sha(REQUEST)}
    (OUT / 'result.json').write_text(json.dumps(result, indent=2) + '\n')
    files = [MODEL, REQUEST, SETTING, Path(__file__).resolve()] + [OUT / name for name in ['before.trig', 'changed.trig', 'before.json', 'after.json', 'result.json']]
    receipt = {'capturedOn': '2026-12-20', 'nativeCliSha256': sha(cli),
               'files': {str(path.relative_to(ROOT)): sha(path) for path in files}}
    (OUT / 'source.json').write_text(json.dumps(receipt, indent=2) + '\n')
    print('Captured PI teaching contrast:', final)


if __name__ == '__main__':
    main()
