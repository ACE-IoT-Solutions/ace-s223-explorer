#!/usr/bin/env python3
"""Offline pySHACL oracle; it never substitutes for the production WASM engine."""

import argparse
import hashlib
import importlib.metadata
import json
from pathlib import Path
import time
import warnings

from pyshacl import validate
from rdflib import Graph, OWL, RDF, SH
from rdflib.compare import to_canonical_graph

ROOT = Path(__file__).resolve().parent.parent


def canonical_nt(graph):
    """Canonicalize blank nodes before producing deterministic comparison input."""
    canonical = to_canonical_graph(graph)
    return "\n".join(sorted(canonical.serialize(format="nt").splitlines())) + "\n"


def load_closure(shapes_path, manifest_path, data_graph):
    """Load only locally pinned imports and reject missing or changed artifacts."""
    shapes = Graph().parse(shapes_path, format="turtle")
    pins = json.loads(manifest_path.read_text())
    by_iri = {row["iri"]: row for row in pins}
    loaded = {str(subject) for subject in shapes.subjects(RDF.type, OWL.Ontology)}
    pending = list(shapes.objects(None, OWL.imports)) + list(data_graph.objects(None, OWL.imports))
    imported_iris = set()
    while pending:
        iri = str(pending.pop())
        if iri in loaded:
            continue
        if iri not in by_iri:
            raise ValueError(f"Unpinned ontology import: {iri}")
        row = by_iri[iri]
        path = ROOT / row["path"]
        if hashlib.sha256(path.read_bytes()).hexdigest() != row["sha256"]:
            raise ValueError(f"Checksum mismatch: {row['path']}")
        imported = Graph().parse(path, format=row.get("format", "turtle"))
        pending.extend(imported.objects(None, OWL.imports))
        shapes += imported
        loaded.add(iri)
        imported_iris.add(iri)
    return shapes, sorted(imported_iris)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("data", type=Path)
    parser.add_argument("--shapes", type=Path, default=ROOT / "ontology/223p.ttl")
    parser.add_argument("--manifest", type=Path, default=ROOT / "ontology/imports/manifest.json")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--inventory-only", action="store_true")
    args = parser.parse_args()
    started = time.monotonic()
    data = Graph().parse(args.data, format="turtle")
    shapes, imports = load_closure(args.shapes, args.manifest, data)
    metadata = {
        "validator": "pySHACL",
        "version": importlib.metadata.version("pyshacl"),
        "rdflibVersion": importlib.metadata.version("rdflib"),
        "scriptSha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "shapesSha256": hashlib.sha256(args.shapes.read_bytes()).hexdigest(),
        "dataSha256": hashlib.sha256(args.data.read_bytes()).hexdigest(),
        "imports": imports,
        "closureTriples": len(shapes),
        "semantics": "data union pinned ontology closure; advanced rules to fixed point; no RDFS/OWL pre-inference",
    }
    args.output.mkdir(parents=True, exist_ok=True)
    if not args.inventory_only:
        data += shapes
        before = len(data)
        with warnings.catch_warnings(record=True) as observed_warnings:
            warnings.simplefilter("always")
            conforms, report, report_text = validate(
                data, shacl_graph=shapes, inference="none", advanced=True,
                iterate_rules=True, inplace=True, do_owl_imports=False,
            )
        if not isinstance(report, Graph):
            raise RuntimeError(f"Reference validator failure: {report}")
        metadata.update({
            "conforms": bool(conforms),
            "inputUnionTriples": before,
            "outputTriples": len(data),
            "resultCount": len(list(report.subjects(RDF.type, SH.ValidationResult))),
            "warnings": [
                {"category": warning.category.__name__, "message": str(warning.message)}
                for warning in observed_warnings
            ],
            "referenceComplete": not observed_warnings,
        })
        (args.output / "report.ttl").write_text(report.serialize(format="turtle"))
        (args.output / "report.txt").write_text(report_text)
        (args.output / "inferred.nt").write_text(canonical_nt(data))
        (args.output / "report.nt").write_text(canonical_nt(report))
    metadata["elapsedSeconds"] = round(time.monotonic() - started, 6)
    (args.output / "result.json").write_text(json.dumps(metadata, indent=2) + "\n")
    print(json.dumps(metadata))


if __name__ == "__main__":
    main()
