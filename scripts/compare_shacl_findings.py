#!/usr/bin/env python3
"""Compare actionable SHACL findings, retaining duplicate finding multiplicity.

Anonymous source-shape identity is not compared: different validators serialize
equivalent path witnesses with different blank-node sharing. Paths are resolved
structurally; missing or cyclic path metadata fails rather than being ignored.
"""
import argparse
from collections import Counter
import json
from pathlib import Path
import re

from rdflib import BNode, Graph, RDF, SH, URIRef
from rdf_terms import load_graph


def path_text(graph, node, visited=None):
    if node is None:
        return ""
    if isinstance(node, URIRef):
        return str(node)
    if not isinstance(node, BNode):
        raise ValueError("Invalid SHACL result path term")
    visited = set(visited or ())
    if node in visited:
        raise ValueError("Cyclic SHACL result path")
    visited.add(node)
    for predicate, name in [(SH.inversePath, "inverse"), (SH.alternativePath, "alternative"),
                            (SH.zeroOrMorePath, "zeroOrMore"), (SH.oneOrMorePath, "oneOrMore"),
                            (SH.zeroOrOnePath, "zeroOrOne")]:
        value = graph.value(node, predicate)
        if value is not None:
            return f"{name}({path_text(graph, value, visited)})"
    if graph.value(node, RDF.first) is not None:
        items = []
        current = node
        seen = set()
        while current != RDF.nil:
            if current in seen:
                raise ValueError("Cyclic path list")
            seen.add(current)
            item, rest = graph.value(current, RDF.first), graph.value(current, RDF.rest)
            if item is None or rest is None:
                raise ValueError("Incomplete path list")
            items.append(path_text(graph, item, visited - {node}))
            current = rest
        return "sequence(" + ",".join(items) + ")"
    raise ValueError("Missing complex-path RDF structure")


def findings(path):
    graph = load_graph(path)
    namespaces = dict(graph.namespaces())
    named_terms = {str(term) for triple in graph for term in triple if isinstance(term, URIRef)}
    def message_text(message):
        def expand(match):
            prefix, local = match.group(1), match.group(2)
            iri = str(namespaces[prefix]) + local if prefix in namespaces else None
            return iri if iri in named_terms else match.group(0)
        text = re.sub(r"(?<![A-Za-z0-9_:/#])([A-Za-z_][A-Za-z0-9_.-]*):([A-Za-z_][A-Za-z0-9_.~-]*)", expand, str(message))
        return re.sub(r"<((?:https?://|urn:)[^<>]+)>", r"\1", text)
    roots = set(graph.subjects(RDF.type, SH.ValidationReport))
    typed = set(graph.subjects(RDF.type, SH.ValidationResult))
    linked = {result for root in roots for result in graph.objects(root, SH.result)}
    if not roots or typed != linked:
        raise ValueError("Malformed report: orphaned or untyped results")
    result = Counter()
    for node in typed:
        focus = graph.value(node, SH.focusNode)
        component = graph.value(node, SH.sourceConstraintComponent)
        if focus is None or component is None:
            raise ValueError("Finding lacks required focus/component")
        messages = tuple(sorted(message_text(message) for message in graph.objects(node, SH.resultMessage)))
        value = graph.value(node, SH.value)
        source = graph.value(node, SH.sourceShape)
        result[(focus.n3(), path_text(graph, graph.value(node, SH.resultPath)),
                "" if value is None else value.n3(), str(component),
                str(graph.value(node, SH.resultSeverity)),
                "anonymous" if isinstance(source, BNode) else str(source), messages)] += 1
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    reference, candidate = findings(args.reference), findings(args.candidate)
    result = {"actionableFindingsMatch": reference == candidate,
              "scope": "focus/path/value/component/severity/message multiplicity; declared QName and angle-bracket URI display normalized; named source-shape identity; anonymous shape identity not compared",
              "referenceCount": sum(reference.values()), "candidateCount": sum(candidate.values()),
              "referenceOnly": [{"finding": row, "count": count} for row, count in (reference - candidate).items()],
              "candidateOnly": [{"finding": row, "count": count} for row, count in (candidate - reference).items()]}
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result))
    if reference != candidate:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
