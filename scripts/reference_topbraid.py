#!/usr/bin/env python3
"""Fetch a checksum-pinned independent oracle and run it without ontology networking."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("data", type=Path)
parser.add_argument("--output", type=Path, required=True)
parser.add_argument("--rules-only", action="store_true")
parser.add_argument("--java-bin", type=Path)
args = parser.parse_args()
pin = json.loads((ROOT / "verification/topbraid-toolchain.json").read_text())
cache = ROOT / "target/reference-tools"
cache.mkdir(parents=True, exist_ok=True)
archive = cache / "shacl-1.4.4-bin.zip"
if not archive.exists():
    with urllib.request.urlopen(pin["source"], timeout=60) as response:
        archive.write_bytes(response.read())
if hashlib.sha256(archive.read_bytes()).hexdigest() != pin["sha256"]:
    raise ValueError("Independent tool archive checksum mismatch")
distribution = cache / "topbraid-1.4.4"
with zipfile.ZipFile(archive) as bundle:
    for entry in bundle.namelist():
        if not (distribution / entry).resolve().is_relative_to(distribution.resolve()):
            raise ValueError("Unsafe archive path")
    bundle.extractall(distribution)
imports = json.loads((ROOT / "ontology/imports/manifest.json").read_text())
for imported in imports:
    content = (ROOT / imported["path"]).read_bytes()
    if hashlib.sha256(content).hexdigest() != imported["sha256"]:
        raise ValueError(f"Pinned import checksum mismatch: {imported['path']}")
if hashlib.sha256((ROOT / "ontology/223p.ttl").read_bytes()).hexdigest() != "08f80bd6e15052f28cdfd354bdf46ff96e5e1afdba36a4dbed5186fc1ea51c41":
    raise ValueError("Pinned root ontology checksum mismatch")
java_bin = args.java_bin
if java_bin is None:
    homebrew = Path("/opt/homebrew/opt/openjdk@17/bin")
    java_bin = homebrew if homebrew.exists() else Path(shutil.which("java") or "java").parent
classpath = str(distribution / "shacl-1.4.4/lib/*")
classes = cache / "classes"
classes.mkdir(exist_ok=True)
subprocess.run([str(java_bin / "javac"), "-cp", classpath, "-d", str(classes),
                str(ROOT / "verification/spikes/topbraid/ReferenceRunner.java")], check=True, cwd=ROOT)
command = [str(java_bin / "java"), "-Xmx3g", "-cp", str(classes) + os.pathsep + classpath,
           "ReferenceRunner", str(args.data.resolve()), str(args.output.resolve())]
if not args.rules_only:
    command.append("validate")
subprocess.run(command, check=True, cwd=ROOT)
