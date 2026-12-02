#!/usr/bin/env python3
"""Parse generated Modelica syntax with pinned pymoca (no external library resolution claim).

Run: uv run --with pymoca==0.9.3 python scripts/check-modelica.py
Primary parser documentation: https://github.com/pymoca/pymoca
"""
import json
import pathlib
import subprocess
import os
import re
import sys
import pymoca.parser

root = pathlib.Path(__file__).resolve().parents[1]
project_path = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else root / "examples/single-duct-vav.json"
project = json.loads(project_path.read_text())
rustc = subprocess.check_output(["rustup", "which", "--toolchain", "1.85.0", "rustc"], text=True).strip()
rustdoc = subprocess.check_output(["rustup", "which", "--toolchain", "1.85.0", "rustdoc"], text=True).strip()
environment = dict(os.environ, RUSTC=rustc, RUSTDOC=rustdoc)
environment["PATH"] = str(pathlib.Path(rustc).parent) + os.pathsep + environment.get("PATH", "")
artifact = json.loads(subprocess.check_output([
    "cargo", "run", "--release", "-q", "-p", "s223-cli", "--", "generate-project",
    str(project_path.resolve()),
], cwd=root, env=environment))["cdl"]
source = artifact["modelica"]
ast = pymoca.parser.parse(source)
if ast is None or "GeneratedControl" not in ast.classes:
    raise SystemExit("Generated Modelica did not parse as the control block")
instances = re.findall(r"^\s*SupplyAirTemperatureControl\s+(\w+)\s*;", source, re.MULTILINE)
if len(set(instances)) != len(project["functionBlocks"]):
    raise SystemExit("Generated Modelica lacks unique controller instances")
if len({binding["functionId"] for binding in artifact["bindings"]}) != len(instances):
    raise SystemExit("Generated control bindings do not cover every instance")
print(f"Generated Modelica passes pymoca 0.9.3 with {len(instances)} unique controller instances; external Buildings library resolution remains separate")
