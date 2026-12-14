#!/usr/bin/env python3
"""Run Apache Jena SHACL constraints on an explicitly pinned AF-expanded model.

This second constraint engine does not claim independent SHACL-AF execution.
The supplied AF delta must come from the same asserted snapshot, and both hashes
are retained. No shape or severity is omitted and nested value validation stays
inside the unchanged Apache Jena implementation.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import urllib.request
import tempfile
from oracle_tools import pinned_download, pinned_distribution

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("data", type=Path)
    parser.add_argument("--oracle", type=Path, required=True, help="TopBraid directory with inferred.ttl/result.json")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--profile", choices=["s223", "brick"], default="s223")
    parser.add_argument("--allow-nonconforming", action="store_true")
    args = parser.parse_args()
    data = args.data.resolve(strict=True)
    oracle = args.oracle.resolve(strict=True)
    inferred = oracle / "inferred.ttl"
    evidence = json.loads((oracle / "result.json").read_text())
    data_hash = hashlib.sha256(data.read_bytes()).hexdigest()
    if evidence["dataSha256"] != data_hash:
        raise ValueError("AF oracle input differs from the supplied asserted graph")
    topbraid = json.loads((ROOT / "verification/topbraid-toolchain.json").read_text())
    jena = json.loads((ROOT / "verification/followups/toolchain.json").read_text())["jenaShacl"]
    cache = ROOT / "target/reference-tools"
    cache.mkdir(parents=True, exist_ok=True)
    distribution = pinned_distribution(topbraid, cache)
    jar = cache / "jena-shacl-5.2.0.jar"
    pinned_download(jena, jar)
    # Pin every source file used by the selected external validator profile.
    if args.profile == "s223":
        imports = json.loads((ROOT / "ontology/imports/manifest.json").read_text())
        sources = [{"path": "ontology/223p.ttl", "sha256": "08f80bd6e15052f28cdfd354bdf46ff96e5e1afdba36a4dbed5186fc1ea51c41"}, *imports]
    else:
        sources = json.loads((ROOT / "ontology/brick/manifest.json").read_text())["files"]
    for source in sources:
        if hashlib.sha256((ROOT / source["path"]).read_bytes()).hexdigest() != source["sha256"]:
            raise ValueError(f"Pinned ontology changed: {source['path']}")
    homebrew = Path("/opt/homebrew/opt/openjdk@17/bin")
    java = homebrew if homebrew.exists() else Path(shutil.which("java") or "java").parent
    class_directory = tempfile.TemporaryDirectory(prefix="jena-classes-", dir=cache)
    classes = Path(class_directory.name)
    dependencies = str(distribution / "shacl-1.4.4/lib/*") + os.pathsep + str(jar)
    subprocess.run([str(java / "javac"), "--release", "17", "-cp", dependencies, "-d", str(classes),
        str(ROOT / "verification/spikes/topbraid/JenaConstraintRunner.java")], check=True, cwd=ROOT)
    output = args.output.resolve()
    subprocess.run([str(java / "java"), "-Xmx3g", "-cp", str(classes) + os.pathsep + dependencies,
        "JenaConstraintRunner", str(data), str(inferred), str(output), args.profile], check=True, cwd=ROOT)
    class_directory.cleanup()
    result_file = output / "result.json"
    result = json.loads(result_file.read_text())
    result.update(dataSha256=data_hash, inferredSha256=hashlib.sha256(inferred.read_bytes()).hexdigest(),
        inferenceProvider={"validator": evidence["validator"], "version": evidence["version"]},
        shapeProfile=args.profile, allSeverities=True, shapeFiles=sources,
        javaRunnerSha256=hashlib.sha256((ROOT / "verification/spikes/topbraid/JenaConstraintRunner.java").read_bytes()).hexdigest())
    result_file.write_text(json.dumps(result, indent=2) + "\n")
    if not result["conforms"] and not args.allow_nonconforming:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
