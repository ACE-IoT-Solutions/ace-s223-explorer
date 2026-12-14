#!/usr/bin/env python3
"""Require entry scoping to retain nested blank-node/literal constraints."""
import argparse
import json
from pathlib import Path

from pyshacl import validate
from rdflib import Graph, Namespace, URIRef
from reference_pyshacl import validate_entry_nodes

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--output", type=Path, required=True)
args = parser.parse_args()
SH = Namespace("http://www.w3.org/ns/shacl#")
shapes = Graph().parse(data='''@prefix sh:<http://www.w3.org/ns/shacl#>.
<urn:s> a sh:NodeShape; sh:targetNode <urn:model>;
 sh:property [sh:path <urn:child>; sh:node [sh:property [sh:path <urn:value>;
 sh:datatype <http://www.w3.org/2001/XMLSchema#integer>]]].
<urn:otherShape> a sh:NodeShape; sh:targetNode <urn:ontology>;
 sh:property [sh:path <urn:missing>; sh:minCount 1].''', format="turtle")
bad = Graph().parse(data='<urn:model> <urn:child> [<urn:value> "wrong"] .', format="turtle")
good = Graph().parse(data='<urn:model> <urn:child> [<urn:value> 42] .', format="turtle")
invalid = validate_entry_nodes(bad, shapes, {URIRef("urn:model")})
valid = validate_entry_nodes(good, shapes, {URIRef("urn:model")})
assert invalid[0] is False and valid[0] is True
assert any(invalid[1].objects(None, SH.detail)), "Nested failure details were lost"
assert not any(focus == URIRef("urn:ontology") for focus in invalid[1].objects(None, SH.focusNode))
public_focus = validate(bad, shacl_graph=shapes, advanced=True, focus_nodes=["urn:model"])
result = {"nestedBlankNodeAndLiteralViolationDetected": True,
    "unrelatedOntologyFocusExcluded": True, "healthyNestedValueConforms": True,
    "publicFocusOptionIncorrectlySkipsNestedViolation": public_focus[0] is True,
    "entrySelection": "pySHACL Shape.focus_nodes intersection; unchanged Shape.validate for all nested constraints",
    "pyshaclVersion": __import__("pyshacl").__version__}
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps(result, indent=2))
