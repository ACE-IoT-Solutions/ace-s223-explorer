#!/usr/bin/env python3
"""Parse generated Modelica syntax with pinned pymoca (no external library resolution claim).

Run: uv run --with pymoca==0.9.3 python scripts/check-modelica.py
Primary parser documentation: https://github.com/pymoca/pymoca
"""
import json
import pathlib
import subprocess
import os
import sys
import pymoca.parser

root = pathlib.Path(__file__).resolve().parents[1]
project_path = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else root / "examples/single-duct-vav.json"
project = json.loads(project_path.read_text())
rustc = subprocess.check_output(["rustup", "which", "--toolchain", "1.85.0", "rustc"], text=True).strip()
rustdoc = subprocess.check_output(["rustup", "which", "--toolchain", "1.85.0", "rustdoc"], text=True).strip()
environment = dict(os.environ, RUSTC=rustc, RUSTDOC=rustdoc)
environment["PATH"] = str(pathlib.Path(rustc).parent) + os.pathsep + environment.get("PATH", "")
command = ([os.environ["S223_NATIVE_CLI"], "generate-project", str(project_path.resolve())]
           if os.environ.get("S223_NATIVE_CLI") else
           ["cargo", "run", "--release", "--locked", "-q", "-p", "s223-cli", "--", "generate-project", str(project_path.resolve())])
artifact = json.loads(subprocess.check_output(command, cwd=root, env=environment))["cdl"]
source = artifact["modelica"]
ast = pymoca.parser.parse(source)
package = ast.classes.get("S223Generated") if ast is not None else None
control = package.classes.get("GeneratedControl") if package is not None else None
if control is None:
    raise SystemExit("Generated Modelica did not parse as S223Generated.GeneratedControl")
# Compare arbitrary emitted CDL classes with the corresponding CXF declarations;
# class-specific SupplyAirTemperatureControl wrappers are no longer emitted.
cxf = json.loads(artifact["cxfJson"])
composite = next(node for node in cxf["@graph"] if node["@id"] == "urn:ace:s223-cdl:GeneratedControl")
prefix = composite["@id"] + ".instance."
instances = [node["@id"].removeprefix(prefix) for node in composite["S231:containsBlock"]]
if len(instances) != len(set(instances)) or not set(instances) <= set(control.symbols):
    raise SystemExit("Generated Modelica lacks unique CXF block instances")
functions = [name for name in instances if name.startswith("f_")]
if len(functions) != len(project["functionBlocks"]):
    raise SystemExit("Generated Modelica does not cover authored Functions")
for binding in artifact["bindings"]:
    if binding["cdlPort"] not in control.symbols:
        raise SystemExit("Generated binding lacks its Modelica interface connector")
print(f"Generated Modelica passes pymoca 0.9.3 with {len(functions)} Functions and {len(instances)} total CDL instances; external Buildings library resolution remains separate")
