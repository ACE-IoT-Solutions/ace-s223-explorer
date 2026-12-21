"""Load exact pinned MSL sources without compiler-dependent package discovery."""
import json
from pathlib import Path
import re


def load_pinned_modelica(root, expected_version='4.1.0'):
    root = Path(root).resolve(strict=True)
    files = [root/'Complex.mo', root/'ModelicaServices/package.mo', root/'Modelica/package.mo']
    for path in files:
        path.resolve(strict=True)
    package = files[-1].read_text(encoding='utf8')
    version = re.search(r'(?m)^\s*version\s*=\s*"([^"]+)"', package)
    if not version or version.group(1) != expected_version:
        raise ValueError(f'Pinned Modelica version does not match {expected_version}')
    variables = ['pinnedComplexLoaded', 'pinnedServicesLoaded', 'pinnedModelicaLoaded']
    script = ''.join(f'{name} := loadFile({json.dumps(str(path))});\n' for name, path in zip(variables, files))
    script += ('if not (' + ' and '.join(variables) + ') or getVersion(Modelica) <> '
               + json.dumps(expected_version) + ' then\n'
               + '  print("Pinned Modelica library loading/version check failed\\n");\n'
               + '  exit(1);\nend if;\n')
    return script
