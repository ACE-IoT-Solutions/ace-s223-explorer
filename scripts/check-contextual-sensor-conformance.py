#!/usr/bin/env python3
"""Replay all19 contextual Sensor recipes in full pinned independent validators."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys
from rdflib import Namespace, RDF, URIRef
from rdf_terms import load_graph

ROOT = Path(__file__).resolve().parents[1]
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def run(command, log):
    with log.open('w') as stream:
        subprocess.run(list(map(str, command)), cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT, check=True)
def oracle(data, target, expected):
    topbraid, jena = target / 'topbraid', target / 'jena'
    run([sys.executable, ROOT / 'scripts/reference_topbraid.py', data, '--output', topbraid], target / 'topbraid.log')
    run([sys.executable, ROOT / 'scripts/reference_jena.py', data, '--oracle', topbraid, '--output', jena, '--allow-nonconforming'], target / 'jena.log')
    results = {name: json.loads((path / 'result.json').read_text()) for name, path in [('topbraid',topbraid),('jena',jena)]}
    assert all(result['conforms'] == expected for result in results.values()), results
    if expected:
        assert all(result['reportResults'] == 0 for result in results.values()), results
    else:
        assert all(result['reportResults'] > 0 for result in results.values()), results
    return results
def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cli', type=Path, required=True)
    parser.add_argument('--input', type=Path, help='Captured legacy source matrix; omit to exercise fresh native Create operations')
    parser.add_argument('--exporter', type=Path, default=ROOT / 'target/release/export-contextual-sensor-creates')
    parser.add_argument('--output', type=Path, default=ROOT / 'verification/followups/a20-contextual-sensor-oracles')
    args = parser.parse_args()
    cli, output = args.cli.resolve(strict=True), args.output.resolve()
    output.mkdir(parents=True,exist_ok=True)
    if args.input:
        input_path = args.input.resolve(strict=True)
        native = json.loads(input_path.read_text())
        fresh_authoring = False
    else:
        receipts = output / 'native-creates'
        seeds = ROOT / 'verification/followups/a20-contextual-sensors/native-matrix.json'
        run([args.exporter.resolve(), seeds, receipts], output / 'native-create-export.log')
        input_path = receipts / 'manifest.json'
        exported = json.loads(input_path.read_text())
        assert exported['binarySha256'] == digest(args.exporter.resolve())
        native = {'cases': []}
        for case in exported['cases']:
            assert case['exactSeedRecreated'] is True
            for path_key, hash_key in [('contextPath','contextSha256'), ('operationPath','operationSha256'), ('projectPath','projectSha256')]:
                actual = (receipts / case[path_key]).resolve(strict=True)
                assert actual.is_relative_to(receipts.resolve())
                assert digest(actual) == case[hash_key]
            native['cases'].append({'template':case['template'], 'path':str(receipts/case['projectPath']),
                                    'sha256':case['projectSha256'], 'classIri':case['classIri']})
        fresh_authoring = True
    templates = [entry for entry in json.loads((ROOT / 'ontology/catalog.json').read_text())['templates'] if entry['sensor']]
    assert {entry['id'] for entry in templates} == {case['template'] for case in native['cases']}
    if fresh_authoring:
        expected_classes = {entry['id']:'http://data.ashrae.org/standard223#'+entry['s223_class'] for entry in templates}
        assert all(case['classIri'] == expected_classes[case['template']] for case in native['cases'])
    assert len(templates) == 19 and len({entry['s223_class'] for entry in templates}) == 18
    provenance = {'nativeCliSha256': digest(cli), 'sourceMatrixSha256':digest(input_path),
                  'freshNativeCreateInvoked':fresh_authoring,
                  'nativeExporterSha256':digest(args.exporter.resolve()) if fresh_authoring else None,
                  'scope':'Full TopBraid global AF+constraints; independent Jena constraints over that closure; exact native/TopBraid expanded graphs.',
                  'adapters':{name:digest(ROOT / 'scripts' / name) for name in ['check-contextual-sensor-conformance.py','reference_topbraid.py','reference_jena.py','oracle_tools.py']}}
    (output / 'provenance.json').write_text(json.dumps(provenance,indent=2)+'\n')
    matrix=[]
    for case in native['cases']:
        source=ROOT/case['path'];assert digest(source)==case['sha256']
        target=output/case['template'];target.mkdir(exist_ok=True)
        captured=target/'project-input.json';captured.write_bytes(source.read_bytes())
        asserted=target/'asserted.ttl'
        run([cli,'compile-asserted',captured],asserted)
        results=oracle(asserted,target,True)
        native_expanded=target/'native-expanded.ttl'
        run([cli,'compile-project',captured],native_expanded)
        expanded=load_graph(asserted)+load_graph(target/'topbraid/inferred.ttl')
        expanded.serialize(destination=str(target/'oracle-expanded.nt'),format='nt')
        run([sys.executable,ROOT/'scripts/compare_rdf_graphs.py',target/'oracle-expanded.nt',native_expanded,'--output',target/'inference-comparison.json'],target/'comparison.log')
        matrix.append({'template':case['template'],'sourceSha256':digest(captured),'assertedSha256':digest(asserted),'results':results,'exactExpandedGraphEquivalent':True})
        (output/'matrix.json').write_text(json.dumps(matrix,indent=2)+'\n')
        print(f"{case['template']}: both validators0findings; exact native closure",flush=True)
    # Deliberately bypass the authoring guard to prove both external engines reject
    # a second physical entity setting the same observable Property.
    negative=output/'invalid-second-observer';negative.mkdir(exist_ok=True)
    graph=load_graph(output/'temperature-sensor/asserted.ttl')
    S=Namespace('http://data.ashrae.org/standard223#')
    extra=URIRef('urn:ace:negative:second-temperature-sensor')
    graph.add((extra,RDF.type,S.TemperatureSensor))
    graph.add((extra,S.observes,URIRef('urn:pid:reference-vav:entity:commissioning-temperature-sensor')))
    graph.add((extra,S.hasObservationLocation,URIRef('urn:pid:reference-vav:port:ahu:supply-air-out')))
    bad=negative/'asserted.ttl';graph.serialize(destination=str(bad),format='turtle')
    rejected=oracle(bad,negative,False)
    SH=Namespace('http://www.w3.org/ns/shacl#')
    observed=URIRef('urn:pid:reference-vav:entity:commissioning-temperature-sensor')
    for engine in ['topbraid','jena']:
        report=load_graph(negative/engine/'report.ttl')
        assert any((finding,SH.sourceConstraintComponent,SH.MaxCountConstraintComponent) in report
                   and (finding,SH.focusNode,observed) in report
                   for finding in report.subjects(RDF.type,SH.ValidationResult)), f'{engine}: duplicate observer finding missing'
    (output/'result.json').write_text(json.dumps({'freshNativeCreateInvoked':fresh_authoring,'recipeCount':len(matrix),'sensorClassCount':18,'allRecipesConform':True,'exactNativeClosures':True,'negativeSecondObserverRejected':True,'negativeResults':rejected},indent=2)+'\n')
    print('All19 contextual recipes/18Sensorclasses pass; duplicate observer negative rejected',flush=True)
if __name__=='__main__':
    main()
