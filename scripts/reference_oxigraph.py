#!/usr/bin/env python3
"""Run independent pySHACL semantics with its supported Oxigraph storage backend."""
import argparse
import hashlib
import importlib.metadata
import json
from pathlib import Path
import time
import warnings

import pyoxigraph
from pyshacl import validate
from rdflib import Graph, RDF, SH
from reference_validator import ROOT, canonical_nt, load_closure


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("data", type=Path)
    parser.add_argument("--shapes", type=Path, default=ROOT / "ontology/223p.ttl")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    started = time.monotonic()
    data = Graph().parse(args.data, format="turtle")
    shapes, imports = load_closure(args.shapes, ROOT / "ontology/imports/manifest.json", data)
    closure_triples = len(shapes)
    data += shapes
    store = pyoxigraph.Store()
    store.load(input=data.serialize(format="nt"), format=pyoxigraph.RdfFormat.N_TRIPLES)
    before = len(store)
    with warnings.catch_warnings(record=True) as observed:
        warnings.simplefilter("always")
        conforms, report, text = validate(
            store, shacl_graph=shapes, inference="none", advanced=True,
            iterate_rules=True, inplace=True, do_owl_imports=False,
        )
    if not isinstance(report, Graph):
        raise RuntimeError(f"Reference validator failure: {report}")
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / "report.ttl").write_text(report.serialize(format="turtle"))
    (args.output / "report.txt").write_text(text)
    data = Graph().parse(data=store.dump(format=pyoxigraph.RdfFormat.N_TRIPLES, from_graph=pyoxigraph.DefaultGraph()), format="nt")
    (args.output / "inferred.nt").write_text(canonical_nt(data))
    (args.output / "report.nt").write_text(canonical_nt(report))
    result = {
        "validator": "pySHACL", "version": importlib.metadata.version("pyshacl"),
        "backend": "pyoxigraph", "backendVersion": importlib.metadata.version("pyoxigraph"),
        "scriptSha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "shapesSha256": hashlib.sha256(args.shapes.read_bytes()).hexdigest(),
        "dataSha256": hashlib.sha256(args.data.read_bytes()).hexdigest(),
        "imports": imports, "closureTriples": closure_triples,
        "semantics": "data union pinned ontology closure; advanced rules to fixed point; no RDFS/OWL pre-inference",
        "conforms": bool(conforms), "inputUnionTriples": before, "outputTriples": len(data),
        "resultCount": len(list(report.subjects(RDF.type, SH.ValidationResult))),
        "warnings": [{"category": w.category.__name__, "message": str(w.message)} for w in observed],
        "referenceComplete": not observed,
        "elapsedSeconds": round(time.monotonic() - started, 6),
    }
    (args.output / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({k: v for k, v in result.items() if k != "warnings"}))


if __name__ == "__main__":
    main()
