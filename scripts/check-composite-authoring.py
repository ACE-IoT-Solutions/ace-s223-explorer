#!/usr/bin/env python3
"""Replay real native composite/context recipes through complete independent oracles."""
import argparse
import hashlib
import json
from pathlib import Path
from compare_shacl_findings import findings
import shutil
import subprocess
import sys
from rdflib import Graph, Namespace, RDF, SH, URIRef
from rdflib.compare import isomorphic

ROOT = Path(__file__).resolve().parents[1]
S = Namespace('http://data.ashrae.org/standard223#')
CLASSES = {'SingleDuctTerminal', 'FanPoweredTerminal', 'FanCoilUnit', 'Actuator'}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(command, log):
    with log.open('w') as stream:
        subprocess.run(list(map(str, command)), cwd=ROOT, stdout=stream,
                       stderr=subprocess.STDOUT, check=True)


def oracle(source, output, expected, cli):
    output.mkdir(parents=True, exist_ok=True)
    run([sys.executable, ROOT/'scripts/reference_topbraid.py', source,
         '--output', output/'topbraid'], output/'topbraid.log')
    command = [sys.executable, ROOT/'scripts/reference_jena.py', source,
               '--oracle', output/'topbraid', '--output', output/'jena']
    command.append('--allow-nonconforming')
    run(command, output/'jena.log')
    results = {name: json.loads((output/name/'result.json').read_text())
               for name in ['topbraid', 'jena']}
    for name, result in results.items():
        graph = Graph().parse(output/name/'report.ttl', format='turtle')
        severities = list(graph.objects(None, SH.resultSeverity))
        assert all(value in {SH.Info, SH.Warning, SH.Violation} for value in severities)
        counts = {label: severities.count(iri) for label, iri in [('information', SH.Info), ('warnings', SH.Warning), ('violations', SH.Violation)]}
        result['severityCounts'] = counts
        assert (counts['violations'] == 0) == expected, (source, name, result)
    native = subprocess.run([str(cli), 'validate-turtle', str(source)], cwd=ROOT,
                            capture_output=True, text=True)
    assert native.returncode in (0, 1), native.stderr
    report = json.loads(native.stdout)
    assert report['complete'] and report['applicable']
    (output/'native-report.json').write_text(native.stdout)
    (output/'native-report.ttl').write_text(report['reportTurtle'])
    (output/'native-expanded.ttl').write_text(report['modelTurtle'])
    assert findings(output/'native-report.ttl') == findings(output/'topbraid/report.ttl'), source
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--cli', type=Path, required=True)
    parser.add_argument('--exporter', type=Path, default=ROOT/'target/release/export-authoring-recipes')
    parser.add_argument('--recipes', type=Path, help='Use a captured native export instead of invoking exporter')
    parser.add_argument('--output', type=Path, default=ROOT/'verification/followups/a13-composite-authoring')
    args = parser.parse_args()
    output = args.output.resolve(); output.mkdir(parents=True, exist_ok=True)
    recipes = args.recipes.resolve() if args.recipes else output/'native-recipes'
    if not args.recipes:
        run([args.exporter.resolve(), recipes], output/'native-export.log')
    manifest = json.loads((recipes/'manifest.json').read_text())
    cases = [r for r in manifest if r['authoringAvailable'] and
             r['class'].rsplit('#', 1)[-1] in CLASSES]
    assert len(cases) == 9 and len({r['id'] for r in cases}) == 9
    assert sum(r['id'].startswith('context-actuator-') for r in cases) == 2
    assert sum(r['id'].startswith('preset-') for r in cases) == 3
    for r in manifest:
        if not r['authoringAvailable']:
            assert any(d['code'] == 'EditorUnavailableTemplate' for d in r['createDiagnostics'])
    provenance = {'nativeCliSha256': digest(args.cli.resolve()),
                  'nativeManifestSha256': digest(recipes/'manifest.json'),
                  'nativeExporterInvoked': not bool(args.recipes),
                  'nativeExporterSha256': digest(args.exporter.resolve()) if not args.recipes else None,
                  'scope': 'Actual native Equipment/Preset/Actuator commands, isolated complete TopBraid AF+constraints and independent Jena constraints; exact native closure. Jena does not independently execute AF.',
                  'sourceHashes': {str(p): digest(ROOT/p) for p in [
                      Path('crates/pid-model/src/equipment_composites.rs'),
                      Path('crates/pid-model/src/editor/create_equipment.rs'),
                      Path('crates/pid-model/src/editor/actuator.rs'),
                      Path('crates/pid-model/src/bin/export-authoring-recipes.rs'),
                      Path('scripts/check-composite-authoring.py'),
                      Path('scripts/reference_topbraid.py'), Path('scripts/reference_jena.py'),
                      Path('scripts/oracle_tools.py')]}}
    (output/'provenance.json').write_text(json.dumps(provenance, indent=2)+'\n')
    matrix = []
    for case in cases:
        target = output/case['id']; target.mkdir(exist_ok=True)
        project = target/'project-input.json'; shutil.copyfile(recipes/case['project'], project)
        source = target/'asserted.ttl'; shutil.copyfile(recipes/case['assertedGraph'], source)
        fresh = target/'cli-asserted.ttl'; run([args.cli, 'compile-asserted', project], fresh)
        assert isomorphic(Graph().parse(source, format='turtle'), Graph().parse(fresh, format='turtle'))
        results = oracle(source, target, True, args.cli)
        native = target/'native-expanded.ttl'
        expected = Graph().parse(source, format='turtle') + Graph().parse(target/'topbraid/inferred.ttl', format='turtle')
        assert isomorphic(expected, Graph().parse(native, format='turtle')), case['id']
        row = {'id': case['id'], 'class': case['class'], 'operations': case['operations'],
               'projectSha256': digest(project), 'assertedSha256': digest(source),
               'nativeClosureEquivalent': True, 'results': results}
        matrix.append(row)
        (output/'matrix.json').write_text(json.dumps(matrix, indent=2)+'\n')
        print(f"{case['id']}: both validators have no draft Violations; exact native findings/closure", flush=True)
    for name, base, predicate, child_class in [
        ('missing-damper', 'vav-terminal', S.contains, S.Damper),
        ('missing-fcu-role', 'fan-coil-unit-cooling', S.hasRole, None),
        ('missing-actuator-command', 'context-actuator-modulating', S.actuatedByProperty, None),
    ]:
        target = output/('invalid-'+name); target.mkdir(exist_ok=True)
        graph = Graph().parse(output/base/'asserted.ttl', format='turtle')
        owner_class = S.SingleDuctTerminal if 'damper' in name else S.FanCoilUnit if 'role' in name else S.Actuator
        owners = list(graph.subjects(RDF.type, owner_class)); assert len(owners) == 1
        removed = 0
        for triple in list(graph.triples((owners[0], predicate, None))):
            if child_class is None or (triple[2], RDF.type, child_class) in graph:
                graph.remove(triple); removed += 1
        assert removed
        source = target/'asserted.ttl'; graph.serialize(source, format='turtle')
        oracle(source, target, False, args.cli)
        print(f"invalid-{name}: both engines reject", flush=True)
    result = {'caseCount': len(matrix), 'allDraftRecipesFreeOfViolations': True, 'allCompleteNativeFindingsMatch': True,
              'allNativeClosuresEquivalent': True, 'negativeMissingChildRoleAndCommandRejected': True}
    (output/'result.json').write_text(json.dumps(result, indent=2)+'\n')


if __name__ == '__main__':
    main()
