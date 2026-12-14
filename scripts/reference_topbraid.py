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
import tempfile
from oracle_tools import pinned_distribution

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("data", type=Path)
parser.add_argument("--output", type=Path, required=True)
parser.add_argument("--rules-only", action="store_true")
parser.add_argument("--java-bin", type=Path)
parser.add_argument("--profile", choices=["s223", "brick"], default="s223")
args = parser.parse_args()
pin = json.loads((ROOT / "verification/topbraid-toolchain.json").read_text())
cache = ROOT / "target/reference-tools"
cache.mkdir(parents=True, exist_ok=True)
distribution = pinned_distribution(pin, cache)
imports = json.loads((ROOT / "ontology/imports/manifest.json").read_text())
for imported in imports:
    content = (ROOT / imported["path"]).read_bytes()
    if hashlib.sha256(content).hexdigest() != imported["sha256"]:
        raise ValueError(f"Pinned import checksum mismatch: {imported['path']}")
if hashlib.sha256((ROOT / "ontology/223p.ttl").read_bytes()).hexdigest() != "08f80bd6e15052f28cdfd354bdf46ff96e5e1afdba36a4dbed5186fc1ea51c41":
    raise ValueError("Pinned root ontology checksum mismatch")
if args.profile == "brick":
    manifest = json.loads((ROOT / "ontology/brick/manifest.json").read_text())
    for item in manifest["files"]:
        if hashlib.sha256((ROOT / item["path"]).read_bytes()).hexdigest() != item["sha256"]:
            raise ValueError(f"Pinned Brick/REC source changed: {item['path']}")
java_bin = args.java_bin
if java_bin is None:
    homebrew = Path("/opt/homebrew/opt/openjdk@17/bin")
    java_bin = homebrew if homebrew.exists() else Path(shutil.which("java") or "java").parent
classpath = str(distribution / "shacl-1.4.4/lib/*")
class_directory = tempfile.TemporaryDirectory(prefix="topbraid-classes-", dir=cache)
classes = Path(class_directory.name)
subprocess.run([str(java_bin / "javac"), "-cp", classpath, "-d", str(classes),
                str(ROOT / "verification/spikes/topbraid/ReferenceRunner.java")], check=True, cwd=ROOT)
command = [str(java_bin / "java"), "-Xmx3g", "-cp", str(classes) + os.pathsep + classpath,
           "ReferenceRunner", str(args.data.resolve()), str(args.output.resolve())]
if not args.rules_only:
    command.append("validate")
elif args.profile == "brick":
    command.append("rules")
if args.profile == "brick":
    command.append("brick")
subprocess.run(command, check=True, cwd=ROOT)

class_directory.cleanup()
