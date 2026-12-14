"""Compare frozen before/after RDF, preserving literal lexical forms and graph scope."""
from pathlib import Path
import gzip,json
import rdflib
from rdflib import Graph,Dataset,BNode
from rdflib.compare import isomorphic
rdflib.NORMALIZE_LITERALS=False
OUT=Path(__file__).resolve().parent
read=lambda name:json.loads(gzip.decompress((OUT/f'{name}.json.gz').read_bytes()))
a=json.loads(gzip.decompress((OUT/'../performance-review/compile-after.json.gz').read_bytes()))
b=read('compile-after')
assert a['document']==b['document']
assert a['diagnostics']==b['diagnostics']
for name in ['conforms','complete','applicable','issues']:assert a['semantic'][name]==b['semantic'][name]
proof={}
for name in ['assertedTurtle','inferredTurtle','modelTurtle','reportTurtle']:
 before=Graph().parse(data=a['semantic'][name],format='turtle')
 after=Graph().parse(data=b['semantic'][name],format='turtle')
 assert isomorphic(before,after),name
 proof[name]={'before':len(before),'after':len(after),'isomorphic':True}
(OUT/'compile-parity.json').write_text(json.dumps({'documentsEqual':True,'diagnosticsEqual':True,'semanticMetadataEqual':True,'literalLexicalFormsPreserved':True,'graphs':proof},indent=2)+'\n')
contexts=[]
for value in [a,b]:
 dataset=Dataset();dataset.parse(data=value['dataset'],format='trig')
 graphs={str(g.identifier):g for g in dataset.graphs()};contexts.append(graphs)
 scopes={name:{term for triple in graph for term in triple if isinstance(term,BNode)} for name,graph in graphs.items()}
 names=list(scopes)
 for i,name in enumerate(names):
  for peer in names[i+1:]:assert not scopes[name]&scopes[peer],'Cross-graph blank identities require global dataset canonicalization'
assert sorted(contexts[0])==sorted(contexts[1])
for name,graph in contexts[0].items():assert isomorphic(graph,contexts[1][name]),name
(OUT/'dataset-parity.json').write_text(json.dumps({'graphNames':sorted(contexts[0]),'graphs':{name:{'triples':len(graph),'isomorphic':True} for name,graph in contexts[1].items()},'literalLexicalFormsPreserved':True,'noCrossGraphBlankNodes':True},indent=2)+'\n')
print('Before/after documents, diagnostics, semantic graphs and all named dataset graphs agree; literal lexical forms retained.')
