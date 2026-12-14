#!/usr/bin/env python3
"""Fetch checksum-pinned external Modelica tools/libraries into ignored target/.

Linux installs OpenModelica through the pinned CI action; macOS uses the official
CLI archive. Neither path installs a replacement system compiler or application.
"""
import argparse
import hashlib
import json
import shutil
import sys
import tarfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def digest(path):
    hasher = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def fetch(pin, archive, destination):
    if not archive.exists():
        temporary = archive.with_suffix(archive.suffix + ".part")
        with urllib.request.urlopen(pin["source"], timeout=60) as response, temporary.open("wb") as stream:
            shutil.copyfileobj(response, stream)
        if digest(temporary) != pin["sha256"]:
            raise ValueError(f"Downloaded archive checksum mismatch: {archive.name}")
        temporary.replace(archive)
    if digest(archive) != pin["sha256"]:
        raise ValueError(f"Cached archive checksum mismatch: {archive.name}")
    destination.mkdir(parents=True, exist_ok=True)
    with tarfile.open(archive) as bundle:
        for member in bundle.getmembers():
            if not (destination / member.name).resolve().is_relative_to(destination.resolve()):
                raise ValueError(f"Unsafe external archive member: {member.name}")
        bundle.extractall(destination, filter="data")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, default=ROOT / "target/followup-tools")
    args = parser.parse_args()
    cache = args.cache.resolve()
    cache.mkdir(parents=True, exist_ok=True)
    pins = json.loads((ROOT / "verification/followups/toolchain.json").read_text())
    fetch(pins["buildings"], cache / "modelica-buildings-d3d8e6f.tar.gz", cache)
    fetch(pins["modelicaStandardLibrary"], cache / "modelica-standard-library-8df0769a.tar.gz", cache)
    omc = shutil.which("omc")
    if sys.platform == "darwin":
        fetch(pins["openmodelica"], cache / pins["openmodelica"]["archive"], cache / "openmodelica-mac")
        omc = str(cache / "openmodelica-mac/bin/omc")
    if not omc:
        raise RuntimeError("Install the pinned OpenModelica compiler before running the Linux gate")
    result = {"omc": omc,
        "buildingsRoot": str(cache / ("modelica-buildings-" + pins["buildings"]["commit"])),
        "modelicaRoot": str(cache / ("OpenModelica-ModelicaStandardLibrary-" + pins["modelicaStandardLibrary"]["commit"])),
        "checksumsVerified": True}
    (cache / "tool-paths.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
