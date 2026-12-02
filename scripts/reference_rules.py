#!/usr/bin/env python3
"""Independent SHACL-AF schedule repeated to a global graph fixed point."""
import argparse
import hashlib
import importlib.metadata
import json
from pathlib import Path
import time
import warnings

from pyshacl import shacl_rules
from rdflib import Graph, RDF, URIRef
from reference_validator import ROOT, load_closure


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("data", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    started = time.monotonic()
    original_bytes = args.data.read_bytes()
    data = Graph().parse(data=original_bytes, format="turtle")
    shapes, imports = load_closure(ROOT / "ontology/223p.ttl", ROOT / "ontology/imports/manifest.json", data)
    data += shapes
    def triples():
        return set(data)
    asserted = triples()
    pass_additions = []
    with warnings.catch_warnings(record=True) as observed:
        warnings.simplefilter("always")
        for iteration in range(20):
            before = triples()
            result = shacl_rules(data, shacl_graph=shapes, inference="none", iterate_rules=True,
                                 inplace=True, do_owl_imports=False)
            if isinstance(result, str) or isinstance(result, Graph) and any(result.subjects(RDF.type, URIRef('http://www.w3.org/ns/shacl#ValidationFailure'))):
                raise RuntimeError(f"Reference rule expansion failed: {result}")
            after = triples()
            if not before <= after:
                raise RuntimeError("Non-monotonic rule expansion")
            added = len(after - before)
            pass_additions.append(added)
            print(json.dumps({"pass": iteration + 1, "added": added}), flush=True)
            if not added:
                break
        else:
            raise RuntimeError("Global rule schedule did not converge within 20 passes")
    args.output.mkdir(parents=True, exist_ok=True)
    delta = triples() - asserted
    (args.output / "inferred.ttl").write_text("\n".join(sorted(f"{s.n3()} {p.n3()} {o.n3()} ." for s, p, o in delta)) + "\n")
    data.serialize(args.output / "expanded.nt", format="nt")
    (args.output / "asserted-input.ttl").write_bytes(original_bytes)
    metadata = {"validator": "pySHACL SHACL-AF rule expander", "version": importlib.metadata.version("pyshacl"),
                "backend": "RDFLib", "imports": imports, "dataSha256": hashlib.sha256(original_bytes).hexdigest(),
                "globalSchedule": True, "passAdditions": pass_additions, "inferredTriples": len(delta),
                "warnings": [{"category": w.category.__name__, "message": str(w.message)} for w in observed],
                "referenceComplete": not observed, "elapsedSeconds": round(time.monotonic() - started, 6)}
    (args.output / "result.json").write_text(json.dumps(metadata, indent=2) + "\n")
    print(json.dumps(metadata))


if __name__ == "__main__":
    main()
