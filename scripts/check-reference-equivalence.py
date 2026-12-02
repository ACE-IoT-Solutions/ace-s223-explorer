#!/usr/bin/env python3
"""Require exact published/branched RDF and SHACL findings after WASM checks."""
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
for model in ("reference", "A1", "A2", "A11", "branched"):
    oracle = ROOT / "verification" / (
        "portal-4beb-topbraid" if model == "reference" else
        "branched-network-final-topbraid" if model == "branched" else
        "published-vav-topbraid" if model == "A1" else f"published-g36-{model}-topbraid"
    )
    candidate = ROOT / "verification" / (
        "release-reference" if model == "reference" else
        "a9-branched" if model == "branched" else
        "a4-published" if model == "A1" else f"a4-published-{model}"
    )
    for comparison, reference_name, candidate_suffix, output_suffix in (
        ("compare_rdf_graphs.py", "inferred.ttl", "inferred.ttl", "inference-comparison.json"),
        ("compare_shacl_findings.py", "report.ttl", "report.ttl", "findings-comparison.json"),
    ):
        subprocess.run(
            [sys.executable, str(ROOT / "scripts" / comparison),
             str((oracle / reference_name).relative_to(ROOT)),
             str(candidate.relative_to(ROOT)) + "-" + candidate_suffix,
             "--output", str(candidate.relative_to(ROOT)) + "-" + output_suffix],
            check=True, cwd=ROOT,
        )
for pin, candidate in (
    ("portal-reference-production-4beb8ae7cbf8", "release-reference"),
    ("portal-branched-network-fa44cbf27131", "a9-branched"),
):
    subprocess.run(
        [sys.executable, str(ROOT / "scripts/compare_rdf_graphs.py"),
         f"verification/corpus/{pin}.ttl", f"verification/{candidate}-asserted.ttl",
         "--output", f"verification/{candidate}-assertions-comparison.json"],
        check=True, cwd=ROOT,
    )
