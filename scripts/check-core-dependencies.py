#!/usr/bin/env python3
"""Enforce the one-way core/browser dependency boundary from the roadmap."""
import json
import pathlib
import subprocess
import sys

root = pathlib.Path(__file__).resolve().parents[1]
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=root
))
packages = {p["name"]: p for p in metadata["packages"]}
forbidden_core = {"wasm-bindgen", "js-sys", "web-sys"}
errors = []
for name, package in packages.items():
    dependencies = {d["name"] for d in package["dependencies"] if d["kind"] != "dev"}
    if name not in {"s223-wasm", "s223-cli"}:
        for dependency in dependencies & forbidden_core:
            errors.append(f"{name} must not directly depend on browser binding {dependency}")
        for dependency in dependencies & {"s223-wasm", "s223-cli"}:
            errors.append(f"{name} must not depend on boundary {dependency}")
    if name == "s223-rdf":
        for dependency in dependencies & set(packages):
            errors.append(f"RDF foundation depends on higher-level crate {dependency}")
if errors:
    print("\n".join(errors), file=sys.stderr)
    sys.exit(1)
print(f"Core dependency boundary passed for {len(packages)} workspace packages")
