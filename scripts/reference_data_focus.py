#!/usr/bin/env python3
"""Independent all-shapes validation, selecting entry foci from named model data.

Uses pySHACL's supported combined shape/focus selection, which leaves nested
constraint evaluation unrestricted. It never uses the broad focus_nodes filter
alone (that would also filter nested literal/property evaluations).
"""
import argparse
import hashlib
import importlib.metadata
import json
from pathlib import Path
import time
import warnings

from pyshacl import validate
from pyshacl.graph_abstraction import DataGraph
from pyshacl.shapes_graph import ShapesGraph
from rdflib import Graph, RDF, SH, BNode, URIRef, Literal
from reference_validator import ROOT, load_closure


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("data", type=Path)
    parser.add_argument("--expanded", type=Path, required=True)
    parser.add_argument("--inferred", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    started = time.monotonic()
    original = args.data.read_bytes()
    asserted = Graph().parse(data=original, format="turtle")
    inferred = Graph().parse(args.inferred, format="turtle")
    model = asserted + inferred
    nodes = {node for s, _, o in model for node in (s, o)}
    if any(isinstance(node, BNode) for node in nodes):
        raise ValueError("This reference profile currently requires named model resources; do not infer blank-node coverage")
    shapes, imports = load_closure(ROOT / "ontology/223p.ttl", ROOT / "ontology/imports/manifest.json", asserted)
    data = Graph().parse(args.expanded, format="nt")
    scope = DataGraph.from_rdflib(data)
    shape_catalog = ShapesGraph(shapes)
    combined = Graph()
    report_root = URIRef("urn:s223-reference:data-focus-report")
    combined.add((report_root, RDF.type, SH.ValidationReport))
    selected = []
    results = []
    conforms = True
    with warnings.catch_warnings(record=True) as captured:
        warnings.simplefilter("always")
        for shape in shape_catalog.shapes:
            foci = set(shape.focus_nodes(scope)) & nodes
            if not foci:
                continue
            if not isinstance(shape.node, URIRef) or any(not isinstance(node, URIRef) for node in foci):
                raise ValueError("Unsupported reference entry shape/focus; scope must not silently shrink")
            selected.append({"shape": str(shape.node), "focusCount": len(foci)})
            ok, report, _ = validate(data, shacl_graph=shapes, use_shapes=[shape.node],
                                     focus_nodes=sorted(foci), advanced=False, inference="none",
                                     inplace=True, do_owl_imports=False)
            if not isinstance(report, Graph):
                raise RuntimeError(f"Reference constraint failure: {report}")
            conforms = conforms and bool(ok)
            for result in report.subjects(RDF.type, SH.ValidationResult):
                results.append(result)
                combined.add((report_root, SH.result, result))
            for triple in report:
                if triple[0] not in set(report.subjects(RDF.type, SH.ValidationReport)):
                    combined.add(triple)
    if not selected:
        raise ValueError("No applicable shapes; this is not a coverage proof")
    combined.add((report_root, SH.conforms, Literal(conforms)))
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / "report.ttl").write_text(combined.serialize(format="turtle"))
    result = {"validator": "pySHACL", "version": importlib.metadata.version("pyshacl"),
              "scope": "All root and imported shapes; entry foci from asserted/inferred named model nodes; full ontology readable; nested validation unrestricted",
              "rules": "Run independently to global fixed point before this command", "imports": imports,
              "dataSha256": hashlib.sha256(original).hexdigest(), "expandedSha256": hashlib.sha256(args.expanded.read_bytes()).hexdigest(),
              "conforms": conforms, "reportResults": len(results), "selectedShapes": selected,
              "warnings": [{"category": w.category.__name__, "message": str(w.message)} for w in captured],
              "referenceComplete": not captured, "elapsedSeconds": round(time.monotonic() - started, 6)}
    (args.output / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({k: v for k, v in result.items() if k not in ("selectedShapes", "warnings")}))


if __name__ == "__main__":
    main()
