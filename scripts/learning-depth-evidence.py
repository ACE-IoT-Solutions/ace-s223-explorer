#!/usr/bin/env python3
"""Verify and package C13 ontology, illustrative-dataset and actual query examples."""
import argparse
import hashlib
import json
import re
from pathlib import Path
from rdflib import Graph, Dataset, Namespace, RDF, URIRef
from rdflib.compare import to_canonical_graph, isomorphic

ROOT = Path(__file__).resolve().parents[1]
S = Namespace('http://data.ashrae.org/standard223#')
Q = Namespace('http://qudt.org/schema/qudt/')
PIN = 'ontology/223p.ttl'
APAR = 'verification/followups/notation-generated-conformance/apar-instrumented-ahu/s223-asserted.ttl'
ADDITIONS = 'verification/followups/notation-generated-conformance/apar-instrumented-ahu/s223-inferred.ttl'
ASPECT = '''@prefix ex: <urn:lesson:property:> .
@prefix s223: <http://data.ashrae.org/standard223#> .
@prefix qudt: <http://qudt.org/schema/qudt/> .
@prefix quantitykind: <http://qudt.org/vocab/quantitykind/> .
@prefix unit: <http://qudt.org/vocab/unit/> .

ex:temperature a s223:QuantifiableObservableProperty ;
    qudt:hasQuantityKind quantitykind:Temperature ;
    qudt:hasUnit unit:DEG_C ;
    s223:hasSetpoint ex:desiredTemperature .
ex:desiredTemperature a s223:QuantifiableProperty ;
    s223:hasAspect s223:Aspect-Setpoint ;
    qudt:hasQuantityKind quantitykind:Temperature ;
    qudt:hasUnit unit:DEG_C ;
    s223:hasValue 13.0 .
'''
TRIG = '''@prefix ex: <urn:lesson:dataset:> .
@prefix s223: <http://data.ashrae.org/standard223#> .

# Default graph: building-model assertions.
{ ex:ahu a s223:AirHandlingUnit ; s223:contains ex:fan . }

# Named graph: illustrative application metadata, not S223 vocabulary.
ex:drawing { ex:ahu ex:labelPositionX 80 . }
'''
QUERY = '''PREFIX s223: <http://data.ashrae.org/standard223#>
PREFIX qudt: <http://qudt.org/schema/qudt/>
PREFIX quantitykind: <http://qudt.org/vocab/quantitykind/>
PREFIX rdfs: <http://www.w3.org/2000/01/rdf-schema#>

SELECT ?ahu ?sensor ?property ?location
WHERE {
  ?ahu a s223:AirHandlingUnit ; s223:contains ?sensor .
  ?sensor a/rdfs:subClassOf* s223:Sensor ;
          s223:observes ?property ;
          s223:hasObservationLocation ?location .
  ?location s223:hasProperty ?property .
  ?property qudt:hasQuantityKind quantitykind:Temperature .
}
ORDER BY ?ahu ?location ?sensor
'''


def digest(value):
    return hashlib.sha256(value).hexdigest()


def encoded(value):
    return json.dumps(value, indent=2, ensure_ascii=False) + '\n'


def build():
    ontology = Graph().parse(ROOT / PIN)
    # This is an exact fragment of the pin, including its actual constituent Properties.
    composition = Graph()
    medium = S['GlycolSolution-15Percent']
    for triple in ontology.triples((medium, S.composedOf, None)):
        composition.add(triple)
        for predicate in [RDF.type, S.ofConstituent, S.hasValue, Q.hasQuantityKind, Q.hasUnit]:
            for detail in ontology.triples((triple[2], predicate, None)):
                composition.add(detail)
    assert len(composition) > 6
    canonical = Graph()
    for triple in to_canonical_graph(composition):
        canonical.add(triple)
    for prefix, ns in [('s223', S), ('qudt', Q), ('unit', Namespace('http://qudt.org/vocab/unit/')),
                       ('quantitykind', Namespace('http://qudt.org/vocab/quantitykind/'))]:
        canonical.bind(prefix, ns)
    composition_code = canonical.serialize(format='turtle').strip()
    body = '\n'.join(line for line in composition_code.splitlines() if not line.startswith('@prefix'))
    composition_code = '\n'.join(line for line in composition_code.splitlines() if not (match := re.match(r'@prefix ([\w-]+):', line)) or re.search(r'(?<![\w-])' + re.escape(match[1]) + ':', body)) + '\n'
    assert isomorphic(composition, Graph().parse(data=composition_code, format='turtle'))
    for code in [ASPECT, composition_code]:
        graph = Graph().parse(data=code, format='turtle')
        for triple in graph:
            for term in triple:
                if isinstance(term, URIRef) and str(term).startswith(str(S)):
                    assert any(ontology.triples((term, None, None))), term
    dataset = Dataset().parse(data=TRIG, format='trig')
    assert len(dataset.default_graph) == 2
    assert len(dataset.graph(URIRef('urn:lesson:dataset:drawing'))) == 1
    graph = Graph().parse(ROOT / APAR)
    graph.parse(ROOT / ADDITIONS)
    graph += ontology
    rows = [dict(zip(['ahu', 'sensor', 'property', 'location'], map(str, row))) for row in graph.query(QUERY)]
    assert len(rows) >= 4, rows
    assert len({row['property'] for row in rows}) == len(rows)
    records = {
        'lesson-2-medium-composition': {'caption': 'Selected pinned-model triples, with normalized prefixes: a 15% glycol solution has constituent Property records with a volume-fraction basis.', 'code': composition_code.strip(), 'sourcePath': PIN},
        'lesson-4-dataset-example': {'caption': 'Illustrative partial TriG dataset: the building assertions and drawing metadata occupy different graphs. This is not a complete conforming installation model.', 'code': TRIG.strip(), 'sourcePath': 'verification/c13-third-pass/model-and-drawing.trig', 'format': 'trig'},
        'lesson-5-aspect-example': {'caption': 'Illustrative property pattern: hasAspect qualifies a setpoint, while hasSetpoint links the measured property to that distinct desired-value property. Fragment only, not a complete model.', 'code': ASPECT.strip(), 'sourcePath': 'verification/c13-third-pass/property-aspect.ttl'},
        'lesson-8-temperature-query': {'caption': 'Executable teaching query over emitted instrumented-AHU assertions/inferred additions plus the pinned class hierarchy. It selects temperature observations and exact locations; it is a candidate-binding query, not the complete APAR binder or a fault expression.', 'code': QUERY.strip(), 'sourcePath': 'verification/c13-third-pass/temperature-observations.rq', 'format': 'sparql'},
    }
    primary = json.loads((ROOT / 'web/src/data/lesson-evidence.json').read_text())
    supplements = json.loads((ROOT / 'web/src/data/lesson-supplements.json').read_text())
    seen = set()
    for name, item in primary.items():
        triples = set(Graph().parse(data=item['turtleExample']['code'], format='turtle'))
        assert not seen.intersection(triples), f'{name} repeats a primary-lesson assertion'
        seen.update(triples)
    examples = [item['turtleExample'] for item in primary.values()] + list(supplements.values()) + list(records.values())
    for item in examples:
        code, format_ = item['code'], item.get('format', 'turtle')
        if format_ == 'turtle':
            Graph().parse(data=code, format='turtle')
        elif format_ == 'trig':
            Dataset().parse(data=code, format='trig')
        else:
            assert format_ == 'sparql'
            assert list(graph.query(code))
        body = re.sub(r'(?:@prefix|PREFIX)\s+[^\n]+\n?', '', code)
        for prefix in re.findall(r'(?:@prefix|PREFIX)\s+([\w-]+):', code):
            assert re.search(r'(?<![\w-])' + re.escape(prefix) + ':', body), f'Unused {prefix} prefix'
    manifest = {'scope': 'Exact ontology fragment, explicitly illustrative property/dataset patterns, and query executed against captured emitted RDF; no human or full-installation conformance claim.',
                'typedExamplesVerified': len(examples), 'primaryExcerptAssertionsDisjoint': True,
                'pinnedOntologySha256': digest((ROOT / PIN).read_bytes()), 'queryInput': APAR,
                'queryInputSha256': digest((ROOT / APAR).read_bytes()),
                'inferredAdditions': ADDITIONS, 'inferredAdditionsSha256': digest((ROOT / ADDITIONS).read_bytes()), 'queryRows': rows,
                'examples': {key: {'format': value.get('format', 'turtle'), 'sourcePath': value['sourcePath'],
                                   'codeSha256': digest(value['code'].encode())} for key, value in records.items()}}
    outputs = {'web/src/data/lesson-depth-evidence.json': encoded(records),
               'verification/c13-third-pass/property-aspect.ttl': ASPECT,
               'verification/c13-third-pass/model-and-drawing.trig': TRIG,
               'verification/c13-third-pass/temperature-observations.rq': QUERY,
               'verification/c13-third-pass/evidence.json': encoded(manifest)}
    return outputs, len(rows)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    outputs, rows = build()
    for path, value in outputs.items():
        target = ROOT / path
        if args.check:
            assert target.read_text() == value, f'{path} is stale'
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(value)
    print(f'Four typed examples verified; real emitted query returns{rows} observations.')


if __name__ == '__main__':
    main()
