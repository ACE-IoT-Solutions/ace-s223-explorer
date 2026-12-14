#!/usr/bin/env python3
"""Run two full pinned constraint engines; retain their distinct reports.

TopBraid independently computes the global SHACL-AF delta. Apache Jena checks
that expanded graph using its own Core/SPARQL constraint implementation. This
checks conformance outcomes, not exact cross-engine report equality or a second
AF implementation. Native/TopBraid exact inference/report gates remain separate.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def run(script, args, log):
    with log.open("w") as stream:
        subprocess.run([sys.executable, str(ROOT / "scripts" / script), *map(str, args)],
                       check=True, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "target/independent-constraints")
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    cases = []
    for item in json.loads((ROOT / "verification/a13-inputs.json").read_text()):
        data = ROOT / item["path"]
        if hashlib.sha256(data.read_bytes()).hexdigest() != item["sha256"]:
            raise ValueError(f"Asserted snapshot changed: {item['model']}")
        cases.append((item["model"], data, True))
    for name in ["published-vav", "published-g36-A2", "published-g36-A11"]:
        cases.append((name, ROOT / "verification" / f"{name}-topbraid/asserted-input.ttl", False))
    cases.append(("invalid-medium", ROOT / "verification/corpus/a19-invalid-medium-control.ttl", False))
    results = []
    for name, data, expected in cases:
        topbraid = output / f"{name}-topbraid"
        jena = output / f"{name}-jena"
        run("reference_topbraid.py", [data, "--output", topbraid], output / f"{name}-topbraid.log")
        run("reference_jena.py", [data, "--oracle", topbraid, "--output", jena,
                                  "--allow-nonconforming"], output / f"{name}-jena.log")
        a = json.loads((topbraid / "result.json").read_text())
        b = json.loads((jena / "result.json").read_text())
        passed = a["conforms"] == b["conforms"] == expected
        results.append({"model": name, "assertedSha256": hashlib.sha256(data.read_bytes()).hexdigest(),
                        "expectedConforms": expected, "passed": passed,
                        "topbraid": a, "jena": b})
        (output / "matrix.json").write_text(json.dumps(results, indent=2) + "\n")
        print(f"{name}: TopBraid {a['reportResults']} / Jena {b['reportResults']} findings; expected conforms={expected}; passed={passed}", flush=True)
        if not passed:
            raise SystemExit(f"Independent constraint outcome mismatch: {name}")


if __name__ == "__main__":
    main()
