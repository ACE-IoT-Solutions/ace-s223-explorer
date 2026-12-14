#!/usr/bin/env python3
"""Capture one running model and extract lesson triples from its actual emitted graph."""
import hashlib
import json
import os
import subprocess
from pathlib import Path
import rdflib
from rdflib import Dataset, Graph, Namespace, RDF, RDFS, URIRef
rdflib.NORMALIZE_LITERALS=False  # Preserve source lexical forms, not only numeric values.

ROOT=Path(__file__).resolve().parents[1]
SOURCE=ROOT/'examples/apar-instrumented-ahu.json'
OUT=ROOT/'web/src/data/layer-learning-evidence.json'
CAPTURE=ROOT/'verification/sixth-pass/learning'
PUBLIC=ROOT/'web/public/models'
S=Namespace('http://data.ashrae.org/standard223#')
Q=Namespace('http://qudt.org/schema/qudt/')
E=Namespace('urn:pid:apar-instrumented-ahu:entity:')
P=Namespace('urn:pid:apar-instrumented-ahu:port:')
sha=lambda data:hashlib.sha256(data).hexdigest()

def main():
    check='--check' in __import__('sys').argv
    if check:
        receipt=json.loads((CAPTURE/'source.json').read_text())
        assert receipt['projectSha256']==sha(SOURCE.read_bytes())
        assert receipt['requestSourceSha256']==sha((ROOT/'examples/apar-instrumented-ahu-request.json').read_bytes())
        assert receipt.get('generatorSha256')==sha(Path(__file__).read_bytes()),'Regenerate after changing the evidence generator'
        for path,digest in receipt['files'].items():assert sha((ROOT/path).read_bytes())==digest,path
        print('One running-model lesson evidence is source-bound and current.')
        return
    cli=os.environ.get('S223_NATIVE_CLI',str(ROOT/'target/release/s223-cli'))
    artifacts=json.loads(subprocess.check_output([cli,'generate-project',str(SOURCE)]))
    dataset=subprocess.check_output([cli,'compile-dataset',str(SOURCE)]).decode()
    graph=Graph().parse(data=artifacts['semantic']['assertedTurtle'],format='turtle')
    for prefix,uri in [('inst',E),('port',P),('s223',S),('qudt',Q),('qk','http://qudt.org/vocab/quantitykind/'),('unit','http://qudt.org/vocab/unit/'),('rdfs',RDFS),('rdf',RDF)]:graph.bind(prefix,uri,replace=True)
    selections={
      'lesson-1':[(E.sensor,S.observes),(E.sensor,S.hasObservationLocation),(P['ahu:supply-air-out'],S.hasProperty)],
      'lesson-2':[(P['fan:air-out'],RDF.type),(P['fan:air-out'],S.hasMedium),(P['fan:air-out'],S.mapsTo),(E.c5,S.connectsAt)],
      'lesson-3':[(E.ahu,S.contains,E.fan),(E.ahu,S.contains,E.coil),(E['zone-1'],S.encloses),(E['zone-air-space'],S.hasDomain)],
      'lesson-4':[(E.c4,S.connectsAt),(P['fan:air-in'],RDF.type),(P['fan:air-in'],S.hasMedium)],
      'lesson-5':[(E['supply-temp'],RDF.type),(E['supply-temp'],S.hasSetpoint),(E['supply-temp'],Q.hasUnit),(E['supply-temp'],Q.hasQuantityKind),(E['supply-temp-setpoint'],S.hasDeadband),(E['sat-deadband'],RDF.type),(E['sat-deadband'],S.hasValue)],
      'lesson-6':[(E.sensor,S.observes),(E.sensor,S.hasObservationLocation),(P['ahu:supply-air-out'],S.hasProperty)],
      'lesson-7':[(E.sensor,S.observes),(P['ahu:supply-air-out'],S.hasProperty),(P['ahu:supply-air-out'],S.hasRole)],
      'lesson-8':[(E.sensor,S.observes),(E.sensor,S.hasObservationLocation),(E['supply-temp'],S.hasSetpoint)],
      'lesson-9':[(E['ahu-controller'],S.executes,E[name]) for name in ['cooling-setpoint-block','cooling-pi-hold','cooling-pi','cooling-pi-enable']]+[(E[name],predicate) for name in ['cooling-setpoint-block','cooling-pi-hold','cooling-pi','cooling-pi-enable'] for predicate in [S.hasInput,S.hasOutput]],
      'lesson-10':[(E.valve,S.actuatedByProperty),(E['cooling-valve-command'],RDF.type),(E['cooling-valve-command'],Q.hasUnit)],
    }
    snippets={}
    for lesson,patterns in selections.items():
        triples=set()
        for pattern in patterns:triples.update(graph.triples((*pattern,*([None]*(3-len(pattern))))))
        assert triples,lesson
        body='\n'.join(' '.join(term.n3(graph.namespace_manager) for term in triple)+' .' for triple in sorted(triples,key=lambda row:tuple(str(term) for term in row)))
        prefixes='\n'.join(f'@prefix {prefix}: <{uri}> .' for prefix,uri in graph.namespaces() if prefix in ['inst','port','s223','qudt','qk','unit','rdfs','rdf','xsd'])
        code=prefixes+'\n\n'+body
        assert set(Graph().parse(data=code,format='turtle'))<=set(graph)
        snippets[lesson]={'caption':'Selected triples from the running instrumented AHU model','code':code,'sourcePath':'web/public/models/one-model-running.ttl','format':'turtle'}
    CAPTURE.mkdir(parents=True,exist_ok=True)
    request=json.loads((ROOT/'examples/apar-instrumented-ahu-request.json').read_text());request['durationSeconds']=300
    request_path=CAPTURE/'simulation-request.json';request_path.write_text(json.dumps(request,indent=2)+'\n')
    simulated=json.loads(subprocess.check_output([cli,'simulate-project',str(SOURCE),str(request_path)]))
    (CAPTURE/'simulation.json').write_text(json.dumps(simulated,indent=2)+'\n')
    supply=str(E['supply-temp'])
    assert any(series['propertyId']==supply and series['samples'] for series in simulated['series'])
    assert any(b['propertyId']==supply for b in artifacts['scene']['bindings'])
    assert any(b['propertyId']==supply for b in artifacts['cdl']['bindings'])
    assert any(i['bindings'].get('supply')==supply for i in artifacts['fdd']['aparInstances'])
    assert any(p['sourceId']==supply for p in artifacts['brick']['points'])
    item={'model':'apar-instrumented-ahu','propertyIri':supply,'label':'Supply air temperature','snippets':snippets,'layerCounts':{layer['id']:{'reads':len(layer['consumed']),'adds':len(layer['addedContext']),'supported':layer['coverage']['supported'],'required':layer['coverage']['total']} for layer in artifacts['layers']},
      'trace':[{'layer':'control','use':'Measured temperature entering the heating and cooling controller','source':supply},
       {'layer':'simulation','use':'Temperature sample at the AHU supply-air interface','source':supply},
       {'layer':'hmi','use':'Supply air temperature reading at its sensor','source':supply},
       {'layer':'analytics','use':'APAR supply-temperature signal for this AHU','source':supply},
       {'layer':'brick','use':'Supply-air temperature Point derived from the same Property','source':supply}]}
    OUT.write_text(json.dumps(item,indent=2)+'\n')
    CAPTURE.mkdir(parents=True,exist_ok=True);PUBLIC.mkdir(parents=True,exist_ok=True)
    (CAPTURE/'artifacts.json').write_text(json.dumps(artifacts,indent=2)+'\n')
    parsed=Dataset();parsed.parse(data=dataset,format='trig')
    contexts=[]
    for context in sorted(parsed.contexts(),key=lambda item:str(item.identifier)):
        statements='\n'.join(sorted(' '.join(term.n3() for term in triple)+' .' for triple in context))
        if not statements:continue
        contexts.append(statements if context.identifier==parsed.default_context.identifier else context.identifier.n3()+' {\n'+statements+'\n}')
    (PUBLIC/'one-model-running.trig').write_text('\n'.join(contexts)+'\n')
    # N-Triples keeps the exact observation statement independently replaceable in the live demo.
    nt='\n'.join(sorted(' '.join(term.n3() for term in triple)+' .' for triple in graph))+'\n'
    (PUBLIC/'one-model-running.ttl').write_text(nt)
    observation=f'<{E.sensor}> <{S.hasObservationLocation}> <{P["ahu:supply-air-out"]}> .'
    layer_source=(PUBLIC/'one-model-running.trig').read_text()
    assert layer_source.count(observation)==1
    changed_source=layer_source.replace(observation,f'<{E.sensor}> <{S.hasObservationLocation}> <{P["ahu:return-air-in"]}> .')
    before_dataset=Dataset();before_dataset.parse(data=layer_source,format='trig')
    after_dataset=Dataset();after_dataset.parse(data=changed_source,format='trig')
    before_quads=set(before_dataset.quads((None,None,None,None)));after_quads=set(after_dataset.quads((None,None,None,None)))
    assert len(before_quads-after_quads)==1 and len(after_quads-before_quads)==1,'Observation demo must change exactly one RDF statement'
    proof={'removed':[[str(term) for term in quad] for quad in before_quads-after_quads],'added':[[str(term) for term in quad] for quad in after_quads-before_quads],'otherDatasetQuadsUnchanged':True}
    (CAPTURE/'single-observation-triple.json').write_text(json.dumps(proof,indent=2)+'\n')
    files=[CAPTURE/'single-observation-triple.json',OUT,CAPTURE/'artifacts.json',CAPTURE/'simulation.json',request_path,PUBLIC/'one-model-running.trig',PUBLIC/'one-model-running.ttl']
    receipt={'scope':'Actual native graph/artifact capture; excerpts are asserted triples, not universal conformance or human acceptance','project':str(SOURCE.relative_to(ROOT)),'projectSha256':sha(SOURCE.read_bytes()),'requestSourceSha256':sha((ROOT/'examples/apar-instrumented-ahu-request.json').read_bytes()),'nativeCliSha256':sha(Path(cli).read_bytes()),'generatorSha256':sha(Path(__file__).read_bytes()),'assertedTriples':len(graph),'propertyIri':supply,'allFiveUsesSharePropertyIri':True,'files':{str(path.relative_to(ROOT)):sha(path.read_bytes()) for path in files}}
    (CAPTURE/'source.json').write_text(json.dumps(receipt,indent=2)+'\n')
    print(f'Captured one running AHU graph ({len(graph)} triples) and ten source-exact lesson excerpts.')

if __name__=='__main__':main()
