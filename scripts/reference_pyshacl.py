#!/usr/bin/env python3
"""Independent offline pySHACL validation with the production entry-node scope.

All pinned shapes and severities participate. No shape/constraint is removed.
The tool receives a standards-only asserted graph plus the complete pinned source
closure, executes SHACL-AF rules to a global fixed point, and validates all model
entry terms and inferred resources. Entry filtering happens only at target
selection; nested value shapes still evaluate literals and blank nodes normally.
"""
import argparse
import hashlib
import json
import time
from pathlib import Path

import pyshacl
import rdflib
from pyshacl import shacl_rules
from pyshacl.functions import apply_functions, gather_functions, unapply_functions
from pyshacl.graph_abstraction import DataGraph
from pyshacl.target import apply_target_types, gather_target_types
from pyshacl.validator import Validator
from pyoxigraph import RdfFormat, parse
from rdflib import Dataset, Graph, Literal, URIRef, XSD

rdflib.NORMALIZE_LITERALS = False

ROOT = Path(__file__).resolve().parents[1]
ROOT_HASH = "08f80bd6e15052f28cdfd354bdf46ff96e5e1afdba36a4dbed5186fc1ea51c41"


def exact_graph(path, format_="turtle"):
    """Read RDF 1.1 terms without numeric lexical or string-term coercion."""
    format_ = RdfFormat.RDF_XML if format_ == "xml" else RdfFormat.TURTLE
    triples = "\n".join(f"{quad} ." for quad in parse(input=path.read_bytes(), format=format_))
    raw = Graph().parse(data=triples, format="nt")
    graph = Graph()
    for subject, predicate, value in raw:
        if isinstance(value, Literal):
            if value.language:
                value = Literal(str(value), lang=value.language.lower(), normalize=False)
            elif value.datatype is None:
                value = Literal(str(value), datatype=XSD.string, normalize=False)
        graph.add((subject, predicate, value))
    return graph


def pinned_sources():
    imports = json.loads((ROOT / "ontology/imports/manifest.json").read_text())
    files = [{"path": "ontology/223p.ttl", "sha256": ROOT_HASH}, *imports]
    graph = Graph()
    for item in files:
        path = ROOT / item["path"]
        if hashlib.sha256(path.read_bytes()).hexdigest() != item["sha256"]:
            raise ValueError(f"Pinned source changed: {path}")
        for triple in exact_graph(path, item.get("format", "turtle")):
            graph.add(triple)
    if len(graph) != 141904:
        raise ValueError(f"Pinned RDF 1.1 closure has changed: {len(graph)} triples")
    return graph


def validate_entry_nodes(data, shapes, entry_nodes):
    """Call the unchanged external constraint engine with entry-target scoping.

    The public focus_nodes option filters nested value shapes too and accepts only
    IRIs. Instead select targets using pySHACL's own Shape.focus_nodes, intersect
    at the top level (as in the TopBraid adapter), then let Shape.validate evaluate
    every nested value shape with an unrestricted executor. No shape, severity,
    constraint evaluator or target expression is replaced.
    """
    graph = data if isinstance(data, DataGraph) else DataGraph.from_rdflib(data)
    validator = Validator(graph, shacl_graph=shapes, options={
        "advanced": True, "inplace": True, "inference": "none",
        "allow_infos": False, "allow_warnings": False, "abort_on_first": False})
    executor = validator.make_executor()
    functions = gather_functions(executor, validator.shacl_graph)
    apply_target_types(gather_target_types(validator.shacl_graph))
    compiled_shapes = list(validator.shacl_graph.shapes)
    for shape in compiled_shapes:
        shape.set_advanced(True)
    if functions:
        apply_functions(executor, functions, graph)
    reports = []
    conforms = True
    try:
        for shape in compiled_shapes:
            targets = shape.focus_nodes(graph).intersection(entry_nodes)
            if not targets:
                continue
            print(f"Checking {shape.node}: {len(targets)} entry targets", flush=True)
            valid, findings = shape.validate(executor, graph, focus=list(targets))
            conforms = conforms and valid
            reports.extend(findings)
    finally:
        if functions:
            unapply_functions(functions, graph)
    report, text = validator.create_validation_report(validator.shacl_graph, conforms, reports)
    return conforms, report, text


def run(data_path, output):
    started = time.monotonic()
    runner_hash = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    model = exact_graph(data_path)
    shapes = pinned_sources()
    print(f"Loaded {len(shapes)} exact RDF 1.1 source triples", flush=True)
    data = Graph()
    for triple in shapes:
        data.add(triple)
    for triple in model:
        data.add(triple)
    before = set(data)
    # pySHACL iterates each shape locally. Repeat the whole shape schedule too,
    # matching TopBraid/production global rule closure rather than one traversal.
    # No RDFS/OWL inference beyond rules declared in the pinned shape closure.
    expanded = data
    additions = []
    for _ in range(20):
        old_size = len(set(expanded.triples((None, None, None))))
        expanded = shacl_rules(expanded, shacl_graph=shapes, advanced=True,
                               iterate_rules=True, inplace=True, do_owl_imports=False)
        if isinstance(expanded, Dataset):
            expanded.default_union = True
        new_size = len(set(expanded.triples((None, None, None))))
        additions.append(new_size - old_size)
        print(f"global pass {len(additions)}: {additions[-1]} additions", flush=True)
        if new_size == old_size:
            break
    else:
        raise RuntimeError("Independent rules did not reach a global fixed point")
    delta = Graph()
    for triple in expanded.triples((None, None, None)):
        if triple not in before:
            delta.add(triple)
    entry_nodes = set(model.all_nodes()).union(delta.all_nodes())
    # Rules have already reached their fixed point; this call validates constraints.
    print(f"Validating {len(entry_nodes)} entry terms with all pinned shapes", flush=True)
    conforms, report, text = validate_entry_nodes(expanded, shapes, entry_nodes)
    if len(set(expanded.triples((None, None, None)))) != new_size:
        raise RuntimeError("Constraint pass added rules after purported fixed point")
    if not isinstance(report, Graph):
        raise RuntimeError(f"Independent validator could not evaluate shapes: {report}")
    output.mkdir(parents=True, exist_ok=True)
    delta.serialize(output / "inferred.ttl", format="turtle")
    report.serialize(output / "report.ttl", format="turtle")
    (output / "report.txt").write_text(text)
    result = {"validator": "pySHACL", "version": pyshacl.__version__,
        "runnerSha256": runner_hash,
        "rdflibVersion": rdflib.__version__, "dataSha256": hashlib.sha256(data_path.read_bytes()).hexdigest(),
        "sourceTriples": len(shapes), "assertedTriples": len(model), "inferredTriples": len(delta),
        "entryTerms": len(entry_nodes), "conforms": bool(conforms),
        "reportResults": len(set(report.objects(None, URIRef("http://www.w3.org/ns/shacl#result")))),
        "globalSchedule": True, "passAdditions": additions,
        "allPinnedShapes": True, "allSeverities": True,
        "elapsedSeconds": round(time.monotonic() - started, 3)}
    (output / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2), flush=True)
    return bool(conforms)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("data", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if not run(args.data.resolve(), args.output.resolve()):
        raise SystemExit(1)
