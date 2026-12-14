#!/usr/bin/env python3
"""Generate the runtime class/ancestry index from the locally pinned Brick/REC."""
import argparse
import json
from pathlib import Path
from rdflib import Graph, URIRef, RDF, RDFS, OWL

ROOT = Path(__file__).resolve().parents[1]


def generate():
    graph = Graph()
    for name in ["Brick-1.5.0.ttl", "Brick-imports-1.5.0.ttl"]:
        graph.parse(ROOT / "ontology/brick" / name, format="turtle")
    classes = {s for kind in [OWL.Class, RDFS.Class] for s in graph.subjects(RDF.type, kind)
               if isinstance(s, URIRef) and str(s).startswith((
                   "https://brickschema.org/schema/Brick#", "https://w3id.org/rec#"))}
    result = {}
    for subject in sorted(classes):
        seen, pending = set(), [subject]
        while pending:
            node = pending.pop()
            for predicate in [RDFS.subClassOf, OWL.equivalentClass]:
                for parent in graph.objects(node, predicate):
                    if isinstance(parent, URIRef) and parent not in seen and parent != subject:
                        seen.add(parent)
                        pending.append(parent)
        result[str(subject)] = sorted(map(str, seen))
    return json.dumps(result, indent=2, sort_keys=True) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    path = ROOT / "ontology/brick/class-index.json"
    actual = generate()
    if args.check:
        if not path.exists() or path.read_text() != actual:
            raise SystemExit("Pinned Brick class index drift; run scripts/generate-brick-class-index.py")
    else:
        path.write_text(actual)
    print("Pinned Brick/REC class index checked" if args.check else "Pinned Brick/REC class index generated")
