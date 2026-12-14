#!/usr/bin/env python3
"""Execute the emitted SI-boundary Modelica and compare manual normalized native outputs."""
import argparse
import csv
import hashlib
import json
import math
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
from modelica_libraries import load_pinned_modelica
from modelica_results import export_mat_csv


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('model', type=Path)
    parser.add_argument('witness', type=Path)
    parser.add_argument('--omc', required=True)
    parser.add_argument('--buildings-root', type=Path, required=True)
    parser.add_argument('--modelica-root', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    args.omc = str(Path(shutil.which(args.omc) or args.omc).resolve(strict=True))
    model = args.model.resolve(strict=True)
    witness_file = args.witness.resolve(strict=True)
    witness = json.loads(witness_file.read_text())
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    (output / 'result.json').unlink(missing_ok=True)
    (output / 'simulation.csv').unlink(missing_ok=True)

    def identifier(value):
        if not re.fullmatch(r'[A-Za-z_]\w*', value):
            raise ValueError('Unsafe Modelica connector identifier')
        return value

    def literal(value):
        if isinstance(value, list):
            return '{' + ', '.join(map(literal, value)) + '}'
        if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
            raise ValueError('Witness inputs must be finite Real scalars/nested arrays')
        return repr(float(value))

    harness = output / 'UnitBoundaryHarness.mo'
    equations = '\n'.join(f'  control.{identifier(port)} = {literal(value)};'
                          for port, value in witness['siInputs'].items())
    harness.write_text('within;\nmodel UnitBoundaryHarness\n'
                       '  S223Generated.GeneratedControl control;\nequation\n'
                       + equations + '\nend UnitBoundaryHarness;\n')
    variables = ['time'] + ['control.' + identifier(port) for port in witness['siExpectedOutputs']]
    script = output / 'execute.mos'
    quote = json.dumps
    script.write_text(f'''setModelicaPath({quote(str(args.modelica_root.resolve()) + os.pathsep)} + getModelicaPath());
{load_pinned_modelica(args.modelica_root)}
loadFile({quote(str((args.buildings_root / 'Buildings/package.mo').resolve(strict=True)))});
loadFile({quote(str(model))});
loadFile({quote(str(harness))});
simulate(UnitBoundaryHarness, startTime=0, stopTime=2, numberOfIntervals=2, tolerance=1e-10, outputFormat="mat");
getErrorString();
''')
    scratch = Path(__file__).resolve().parents[1] / 'target/followup-tools/unit-execution'
    scratch.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=scratch) as work:
        process = subprocess.run([args.omc, str(script)], cwd=work,
                                 capture_output=True, text=True, timeout=300)
        (output / 'compiler.log').write_text(process.stdout + process.stderr)
        result = Path(work) / 'UnitBoundaryHarness_res.csv'
        mat = Path(work)/'UnitBoundaryHarness_res.mat'
        if process.returncode != 0 or not mat.exists():
            raise SystemExit('Actual Modelica execution failed; see compiler.log')
        export_mat_csv(mat, result, variables)
        shutil.copy2(result, output / 'simulation.csv')
    rows = list(csv.DictReader((output / 'simulation.csv').open()))
    checks = []
    for port, expected in witness['siExpectedOutputs'].items():
        name = 'control.' + identifier(port)
        if not rows or name not in rows[0]:
            raise SystemExit(f'Missing executed output {name}')
        actual = [float(row[name]) for row in rows]
        if not math.isfinite(expected) or not all(map(math.isfinite, actual)):
            raise SystemExit(f'Nonfinite normalized output {name}')
        errors = [abs(value - expected) for value in actual]
        maximum = max(errors)
        checks.append({'port': port, 'expectedSi': expected, 'samples': len(rows), 'maximumAbsoluteError': maximum})
    version = subprocess.run([args.omc, '--version'], check=True, capture_output=True, text=True).stdout.strip()
    summary = {'tool': 'OpenModelica', 'version': version, 'executed': True,
               'normalizedEquivalent': all(check['maximumAbsoluteError'] <= 1e-8 for check in checks),
               'modelSha256': hashlib.sha256(model.read_bytes()).hexdigest(),
               'witnessSha256': hashlib.sha256(witness_file.read_bytes()).hexdigest(),
               'harnessSha256': hashlib.sha256(harness.read_bytes()).hexdigest(),
               'checks': checks, 'scope': 'Actual scalar/vector absolute-Celsius and Fahrenheit-difference SI boundary execution against manually normalized native outputs; no plant-physics equivalence claim'}
    (output / 'result.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(summary, indent=2))
    if not summary['normalizedEquivalent']:
        raise SystemExit('Actual Modelica execution disagrees with manually normalized native outputs')


if __name__ == '__main__':
    main()
