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
    return ''.join(f'loadFile({json.dumps(str(path))});\n' for path in files)
