#!/usr/bin/env python3
"""Extract Sensor observed-value classes and EnumerationKinds from the pinned shapes."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
from rdflib import Graph, Namespace, SH

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('catalog_generator', ROOT / 'scripts/generate-catalog.py')
catalog = importlib.util.module_from_spec(spec)
spec.loader.exec_module(catalog)
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--check', action='store_true')
args = parser.parse_args()
graph = Graph().parse(catalog.TTL, format='turtle')
QUDT = Namespace('http://qudt.org/schema/qudt/')
classes = {}
for cls in sorted(catalog.sensor_classes(graph), key=str):
    value_classes, enumeration_kinds, quantity_constraints = set(), set(), []
    for shape in catalog.class_shapes(graph, cls):
        for prop in graph.objects(shape, SH.property):
            if graph.value(prop, SH.path) != catalog.S223.observes:
                continue
            value_classes.update(graph.objects(prop, SH['class']))
            for nested in catalog.nested_properties(graph, prop):
                path = graph.value(nested, SH.path)
                if path == catalog.S223.hasEnumerationKind:
                    enumeration_kinds.update(graph.objects(nested, SH['class']))
                if path == QUDT.hasQuantityKind:
                    allowed = set(graph.objects(nested, SH.hasValue))
                    for head in graph.objects(nested, SH['in']):
                        allowed.update(graph.items(head))
                    if allowed:
                        quantity_constraints.append(allowed)
    quantitative = catalog.S223.QuantifiableObservableProperty in value_classes
    enumerated = catalog.S223.EnumeratedObservableProperty in value_classes
    kind = 'incompatible' if quantitative and enumerated else 'quantifiable' if quantitative else 'enumerated' if enumerated else 'any'
    classes[catalog.local(cls)] = {
        'valueType': kind,
        'enumerationKinds': sorted(catalog.local(item) for item in enumeration_kinds),
        'quantityKinds': sorted(str(item) for item in set.intersection(*quantity_constraints)) if quantity_constraints else [],
    }
payload = {'ontology': 'ontology/223p.ttl', 'ontologySha256': hashlib.sha256(catalog.TTL.read_bytes()).hexdigest(), 'classes': classes}
destination = ROOT / 'ontology/sensor-constraints.json'
text = json.dumps(payload, indent=2, sort_keys=True) + '\n'
if args.check:
    if not destination.exists() or destination.read_text() != text:
        raise SystemExit('Stale pinned Sensor constraints; run scripts/generate-sensor-constraints.py')
else:
    destination.write_text(text)
print(f'Pinned Sensor constraints: {len(classes)} classes')
