#!/usr/bin/env python3
"""Reproduce the optional backend's official-rule prebinding defect."""
import importlib.metadata
import json
from pathlib import Path
import pyoxigraph
from pyshacl.graph_abstraction import DataGraph
from rdflib import Graph, Namespace, URIRef

root = Path(__file__).resolve().parent.parent
sh = Namespace('http://www.w3.org/ns/shacl#')
ontology = Graph().parse(root / 'ontology/223p.ttl')
rule = next(subject for subject in ontology.subjects(sh.name, None)
            if str(ontology.value(subject, sh.name)) == 'AddLabelFromLocalName')
query = 'PREFIX rdfs: <http://www.w3.org/2000/01/rdf-schema#>\n' + str(ontology.value(rule, sh.construct))
bindings = {'this': URIRef('urn:pid:reference-vav:entity:c1')}
counts = {}
for name, graph in [('RDFLib', DataGraph.from_rdflib(Graph())),
                    ('pyoxigraph', DataGraph.from_oxigraph_store(pyoxigraph.Store()))]:
    counts[name] = len(graph.query(query, initBindings=bindings).graph)
if counts['RDFLib'] != 1:
    raise RuntimeError('The expected official label-rule result is missing')
result = {'pyshacl': importlib.metadata.version('pyshacl'),
          'pyoxigraph': importlib.metadata.version('pyoxigraph'),
          'resultTriples': counts, 'optionalBackendUsableForThisCorpus': counts['RDFLib'] == counts['pyoxigraph']}
(root / 'verification/backend-prebinding-probe.json').write_text(json.dumps(result, indent=2) + '\n')
print(json.dumps(result))
