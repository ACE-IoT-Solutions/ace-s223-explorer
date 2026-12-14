#!/usr/bin/env python3
"""Deterministic editor choices from the pinned QUDT graph, never inferred in JS."""
import argparse
import hashlib
import json
import math
import re
from pathlib import Path
from rdflib import Graph, Literal, Namespace, RDF, RDFS, OWL, URIRef

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / 'ontology/imports/qudt-all-3.4.0.ttl'
OUTPUT = ROOT / 'ontology/editor-qudt.json'
PIN = 'fc7ab1041a382e18fccdda7a99bd2c2a5a3d27e2aaa407561d68c3cf089b562c'
QUDT = Namespace('http://qudt.org/schema/qudt/')


def label(graph, resource, predicate=RDFS.label):
    values = [value for value in graph.objects(resource, predicate)
              if isinstance(value, Literal) and value.language in (None, '', 'en', 'en-US')]
    if values:
        return str(sorted(values, key=lambda value: (value.language != 'en', str(value)))[0])
    tail = str(resource).rsplit('/', 1)[-1]
    return re.sub(r'(?<=[a-z])(?=[A-Z])', ' ', tail).replace('_', ' ')


def numeric(graph, resource, predicate):
    values = list(graph.objects(resource, predicate))
    if not values:
        return None
    try:
        value = float(str(sorted(values, key=str)[0]))
        return value if math.isfinite(value) else None
    except (ValueError, TypeError):
        return None


def generate():
    digest = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    if digest != PIN:
        raise SystemExit(f'QUDT source pin changed: {digest}')
    graph = Graph().parse(SOURCE, format='turtle')
    quantities, referenced_units = [], set()
    for kind in set(graph.subjects(RDF.type, QUDT.QuantityKind)):
        units = set(graph.objects(kind, QUDT.applicableUnit))
        units.update(graph.subjects(QUDT.hasQuantityKind, kind))
        units = sorted(str(unit) for unit in units if isinstance(unit, URIRef)
                       and (unit, RDF.type, QUDT.Unit) in graph
                       and not any(str(value).lower() in ('true', '1')
                                   for value in graph.objects(unit, OWL.deprecated)))
        if not units:
            continue
        referenced_units.update(units)
        dimensions = sorted(str(value) for value in graph.objects(kind, QUDT.hasDimensionVector))
        quantities.append({'value': str(kind), 'label': label(graph, kind), 'units': units, 'dimensionVector': dimensions[0] if len(dimensions) == 1 else None})
    quantities.sort(key=lambda item: (item['label'].lower(), item['value']))
    units = []
    for iri in sorted(referenced_units):
        resource = URIRef(iri)
        title = label(graph, resource)
        symbols = sorted(str(value) for value in graph.objects(resource, QUDT.symbol)
                         if isinstance(value, Literal))
        if symbols and symbols[0] and symbols[0] != title:
            title += f' ({symbols[0]})'
        dimensions = sorted(str(value) for value in graph.objects(resource, QUDT.hasDimensionVector))
        multiplier = numeric(graph, resource, QUDT.conversionMultiplier)
        offset = numeric(graph, resource, QUDT.conversionOffset)
        nonlinear = any((resource, RDF.type, kind) in graph
                        for kind in (QUDT.LogarithmicUnit, QUDT.CurrencyUnit))
        units.append({'value': iri, 'label': title, 'sourceId': iri,
                      'symbol': symbols[0] if symbols else None,
                      'dimensionVector': dimensions[0] if dimensions else None,
                      'conversionMultiplier': multiplier, 'conversionOffset': offset,
                      'linear': not nonlinear and multiplier is not None and multiplier > 0})
    payload = {'source': {'path': str(SOURCE.relative_to(ROOT)), 'sha256': digest},
               'quantities': quantities, 'units': units}
    return json.dumps(payload, ensure_ascii=False, separators=(',', ':')) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    generated = generate()
    if args.check:
        if not OUTPUT.exists() or OUTPUT.read_text() != generated:
            raise SystemExit('Pinned editor QUDT artifact has drifted; run this generator.')
    else:
        OUTPUT.write_text(generated)
    parsed = json.loads(generated)
    print(f"QUDT choices: {len(parsed['quantities'])} quantity kinds, {len(parsed['units'])} units; {len(generated.encode())} bytes")


if __name__ == '__main__':
    main()
