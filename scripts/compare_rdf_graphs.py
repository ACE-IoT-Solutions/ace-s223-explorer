#!/usr/bin/env python3
"""Compare complete RDF graphs modulo blank-node names; counts alone do not pass."""
import argparse
import json
from pathlib import Path
from rdflib import Graph
from rdflib.compare import isomorphic

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("reference", type=Path)
parser.add_argument("candidate", type=Path)
parser.add_argument("--output", type=Path, required=True)
args = parser.parse_args()
reference = Graph().parse(args.reference, format="turtle")
candidate = Graph().parse(args.candidate, format="turtle")
result = {"reference": str(args.reference), "candidate": str(args.candidate),
          "referenceTriples": len(reference), "candidateTriples": len(candidate),
          "isomorphic": isomorphic(reference, candidate)}
args.output.write_text(json.dumps(result, indent=2) + "\n")
print(json.dumps(result))
raise SystemExit(0 if result["isomorphic"] else 1)
