#!/usr/bin/env python3
"""Parse generated Modelica syntax with pinned pymoca (no external library resolution claim).

Run: uv run --with pymoca==0.9.3 python scripts/check-modelica.py
Primary parser documentation: https://github.com/pymoca/pymoca
"""
import json
import pathlib
import subprocess
import pymoca.parser

root = pathlib.Path(__file__).resolve().parents[1]
source = json.loads(subprocess.check_output([
    "cargo", "run", "--release", "-q", "-p", "s223-cli", "--", "generate-project",
    str(root / "examples/single-duct-vav.json"),
], cwd=root))["cdl"]["modelica"]
ast = pymoca.parser.parse(source)
if ast is None or "GeneratedControl" not in ast.classes:
    raise SystemExit("Generated Modelica did not parse as the control block")
print("Generated Modelica syntax passes pymoca 0.9.3; external Buildings library resolution remains separate")
