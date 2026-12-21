#!/usr/bin/env python3
"""Fail before tool installation if a clean checkout lacks an oracle input."""
import hashlib
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read(relative):
    path = (ROOT / relative).resolve(strict=True)
    assert path.is_relative_to(ROOT), relative
    return path.read_bytes()


def checked(relative, expected):
    assert hashlib.sha256(read(relative)).hexdigest() == expected, relative


def main():
    for name in ['ReferenceRunner', 'JenaConstraintRunner', 'ClosureInventory', 'ReferenceGraphComparison']:
        read(f'verification/spikes/topbraid/{name}.java')
    for path in ['verification/topbraid-toolchain.json', 'verification/followups/toolchain.json',
                 'verification/followups/physical-apar-evidence.json',
                 'verification/fixtures/independent-physics/GraphReferenceBalances.mo',
                 'verification/fixtures/independent-physics/current-reference-cases.json',
                 'verification/fixtures/building-thermal/RoomReference.mo',
                 'verification/fixtures/building-thermal/CoupledReference.mo',
                 'verification/fixtures/building-thermal/project.json',
                 'verification/fixtures/building-thermal/cases.json']:
        read(path)
    seeds = json.loads(read('verification/followups/a20-contextual-sensors/native-matrix.json'))
    for case in seeds['cases']:
        checked(case['path'], case['sha256'])
    selection = json.loads(read('verification/publish-2026-12-13/closed-loop-evidence.json'))
    folder = selection['directory']
    checked(f'{folder}/result.json', selection['resultSha256'])
    checked(f'{folder}/manifest.json', selection['manifestSha256'])
    for record in json.loads(read(f'{folder}/manifest.json'))['files']:
        checked(f"{folder}/{record['path']}", record['sha256'])
    subprocess.run([sys.executable, str(ROOT / 'scripts/package-public-evidence.py'), '--check'], cwd=ROOT, check=True)
    subprocess.run([sys.executable, str(ROOT / 'scripts/package-validation-status.py'), '--check'], cwd=ROOT, check=True)
    subprocess.run([sys.executable, str(ROOT / 'scripts/check-thermal-input-assets.py')], cwd=ROOT, check=True)
    print('Release oracle sources, contextual seeds and simulation receipt inputs are present and intact')


if __name__ == '__main__':
    main()
