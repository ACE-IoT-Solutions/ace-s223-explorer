#!/usr/bin/env python3
"""Canonicalize RDF terms and keyed context collections for artifact comparison.

Declaration, layout and sample arrays retain their exact order. Context record
values are opaque JSON and are never recursively normalized. Duplicate records
retain their multiplicity.
"""
import json
import sys
from pathlib import Path
import rdflib
from rdflib.compare import to_canonical_graph

rdflib.NORMALIZE_LITERALS = False
RDF_FIELDS = {'turtle', 'assertedTurtle', 'inferredTurtle', 'reportTurtle', 'modelTurtle'}
CONTEXT_FIELDS = {'key', 'label', 'source', 'value'}


def context(value):
    return isinstance(value, dict) and set(value) == CONTEXT_FIELDS


def normalize(value, key=''):
    if context(value):
        return value
    if isinstance(value, str) and key in RDF_FIELDS:
        graph = rdflib.Graph().parse(data=value, format='turtle')
        return sorted(tuple(term.n3() for term in triple) for triple in to_canonical_graph(graph))
    if isinstance(value, list):
        result = [normalize(item) for item in value]
        if key in {'addedContext', 'added', 'removed'} and all(context(item) for item in value):
            result.sort(key=lambda item: json.dumps(item, sort_keys=True))
        return result
    if isinstance(value, dict):
        return {name: normalize(item, name) for name, item in value.items()}
    return value


if __name__ == '__main__':
    with open(sys.argv[1], encoding='utf8') as stream:
        result = normalize(json.load(stream))
    Path(sys.argv[2]).write_text(json.dumps(result), encoding='utf8')
