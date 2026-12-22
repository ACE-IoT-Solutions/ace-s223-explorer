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
SOURCE=ROOT/'examples/guideline36-two-zone.json'
OUT=ROOT/'web/src/data/layer-learning-evidence.json'
CAPTURE=ROOT/'verification/communications-rust-review-2026-12-21/running-model'
PUBLIC=ROOT/'web/public/models'
S=Namespace('http://data.ashrae.org/standard223#')
Q=Namespace('http://qudt.org/schema/qudt/')
E=Namespace('urn:pid:guideline36-two-zone:entity:')
P=Namespace('urn:pid:guideline36-two-zone:port:')
sha=lambda data:hashlib.sha256(data).hexdigest()

def main():
    check='--check' in __import__('sys').argv
    if check:
        receipt=json.loads((CAPTURE/'source.json').read_text())
        assert receipt['projectSha256']==sha(SOURCE.read_bytes())
        assert receipt['requestSourceSha256']==sha((ROOT/'examples/guideline36-two-zone-plant-request.json').read_bytes())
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
      'lesson-3':[(E.ahu,S.contains,E.fan),(E.ahu,S.contains,E.coil),(None,S.encloses),(E['zone-1'],S.hasDomain)],
      'lesson-4':[(E.c4,S.connectsAt),(P['fan:air-in'],RDF.type),(P['fan:air-in'],S.hasMedium)],
      'lesson-5':[(E['supply-temp'],RDF.type),(E['supply-temp'],S.hasSetpoint),(E['supply-temp'],Q.hasUnit),(E['supply-temp'],Q.hasQuantityKind),(E['supply-temp-setpoint'],S.hasDeadband),(E['sat-deadband'],RDF.type),(E['sat-deadband'],S.hasValue)],
      'lesson-6':[(E.sensor,S.observes),(E.sensor,S.hasObservationLocation),(P['ahu:supply-air-out'],S.hasProperty)],
      'lesson-7':[(E.sensor,S.observes),(P['ahu:supply-air-out'],S.hasProperty),(P['ahu:supply-air-out'],S.hasRole)],
      'lesson-8':[(E.sensor,S.observes),(E.sensor,S.hasObservationLocation),(E['supply-temp'],S.hasSetpoint)],
      'lesson-9':[(E['ahu-controller'],S.executes)]+[(E['g36.ahu.ahu-controller'],predicate) for predicate in [S.hasInput,S.hasOutput]],
      'lesson-10':[(E.valve,S.actuatedByProperty),(E['cooling-valve-command'],RDF.type),(E['cooling-valve-command'],Q.hasUnit)],
    }
    snippets={}
    for lesson,patterns in selections.items():
        triples=set()
        for pattern in patterns:triples.update(graph.triples((*pattern,*([None]*(3-len(pattern))))))

        if not triples and lesson=='lesson-9':
            triples.update(sorted(graph.triples((None,S.executes,None)),key=lambda row:tuple(str(term) for term in row))[:3])
            triples.update(sorted(graph.triples((None,S.hasInput,E['supply-temp'])),key=lambda row:tuple(str(term) for term in row))[:3])
        if lesson=='lesson-9':
            triples=set(sorted(triples,key=lambda row:tuple(str(term) for term in row))[:3])
            triples.update(sorted(graph.triples((None,S.hasInput,E['supply-temp'])),key=lambda row:tuple(str(term) for term in row))[:2])
        assert triples,lesson
        body='\n'.join(' '.join(term.n3(graph.namespace_manager) for term in triple)+' .' for triple in sorted(triples,key=lambda row:tuple(str(term) for term in row)))
        prefixes='\n'.join(f'@prefix {prefix}: <{uri}> .' for prefix,uri in graph.namespaces() if prefix in ['inst','port','s223','qudt','qk','unit','rdfs','rdf','xsd'])
        code=prefixes+'\n\n'+body
        assert set(Graph().parse(data=code,format='turtle'))<=set(graph)
        snippets[lesson]={'caption':'Selected triples from the running two-zone model','code':code,'sourcePath':'web/public/models/one-model-running.ttl','format':'turtle'}
    CAPTURE.mkdir(parents=True,exist_ok=True)
    request=json.loads((ROOT/'examples/guideline36-two-zone-plant-request.json').read_text());request['durationSeconds']=300
    request_path=CAPTURE/'simulation-request.json';request_path.write_text(json.dumps(request,indent=2)+'\n')
    simulated=json.loads(subprocess.check_output([cli,'simulate-project',str(SOURCE),str(request_path)]))
    (CAPTURE/'simulation.json').write_text(json.dumps(simulated,indent=2)+'\n')
    supply=str(E['supply-temp'])
    assert any(series['propertyId']==supply and series['samples'] for series in simulated['series'])
    assert any(b['propertyId']==supply for b in artifacts['scene']['bindings'])
    assert any(b['propertyId']==supply for b in artifacts['cdl']['bindings'])
    assert any(i['bindings'].get('supply')==supply for i in artifacts['fdd']['aparInstances'])
    assert any(p['sourceId']==supply for p in artifacts['brick']['points'])
    item={'model':'guideline36-two-zone','propertyIri':supply,'label':'Supply air temperature','snippets':snippets,'layerCounts':{layer['id']:{'reads':len(layer['consumed']),'adds':len(layer['addedContext']),'supported':layer['coverage']['supported'],'required':layer['coverage']['total'],'designerInputs':len(layer['designerInputs']),'missing':[{'label':str(graph.value(URIRef(item['iri']),RDFS.label) or item['iri']),'reason':item['reason']} for item in layer['coverage']['missing']]} for layer in artifacts['layers']},
      'trace':[{'layer':'control','use':'Measured temperature entering the heating and cooling controller','source':supply},
       {'layer':'simulation','use':'Temperature sample at the AHU supply-air interface','source':supply},
       {'layer':'hmi','use':'Supply air temperature reading at its sensor','source':supply},
       {'layer':'analytics','use':'APAR supply-temperature signal for this AHU','source':supply},
       {'layer':'brick','use':'Supply-air temperature Point derived from the same Property','source':supply}]}
    control_figure=PUBLIC/'running-control-bindings.svg'
    control_figure.write_text('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 420 360" role="img" aria-label="The AHU Controller executes Functions that read the shared supply temperature Property"><defs><marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto"><path d="M0 0L10 5L0 10z" fill="#a6eeee"/></marker></defs><rect width="420" height="360" rx="12" fill="#202633"/><g fill="none" stroke="#a6eeee" stroke-width="2"><rect x="55" y="20" width="310" height="75" rx="8"/><rect x="55" y="145" width="310" height="65" rx="8"/><rect x="55" y="265" width="310" height="75" rx="8"/><path d="M210 95V145M210 210V265" marker-end="url(#arrow)"/></g><g fill="#ffffff" font-family="sans-serif" font-size="20" text-anchor="middle"><text x="210" y="53">AHU Controller</text><text x="210" y="78">execution host</text><text x="210" y="184">Control Functions</text><text x="210" y="294">Supply air temperature</text><text x="210" y="320">shared Property</text><text x="290" y="126" font-size="17">executes</text><text x="290" y="242" font-size="17">hasInput</text></g></svg>')
    (PUBLIC/'one-model-simulation-request.json').write_text(json.dumps(request,indent=2)+'\n')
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
    files=[control_figure,PUBLIC/'one-model-simulation-request.json',CAPTURE/'single-observation-triple.json',OUT,CAPTURE/'artifacts.json',CAPTURE/'simulation.json',request_path,PUBLIC/'one-model-running.trig',PUBLIC/'one-model-running.ttl']
    receipt={'scope':'Actual native graph/artifact capture; excerpts are asserted triples, not universal conformance or human acceptance','project':str(SOURCE.relative_to(ROOT)),'projectSha256':sha(SOURCE.read_bytes()),'requestSourceSha256':sha((ROOT/'examples/guideline36-two-zone-plant-request.json').read_bytes()),'nativeCliSha256':sha(Path(cli).read_bytes()),'generatorSha256':sha(Path(__file__).read_bytes()),'assertedTriples':len(graph),'propertyIri':supply,'allFiveUsesSharePropertyIri':True,'files':{str(path.relative_to(ROOT)):sha(path.read_bytes()) for path in files}}
    (CAPTURE/'source.json').write_text(json.dumps(receipt,indent=2)+'\n')
    print(f'Captured one running AHU graph ({len(graph)} triples) and ten source-exact lesson excerpts.')

if __name__=='__main__':main()
