#!/usr/bin/env python3
"""Summarize a completed external conformance corpus after checking its receipts.

Run check-generated-conformance.py first. This recorder verifies coverage, exact
captured bytes and the actual external reports; it does not execute an oracle.
"""
import argparse
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load(path):
    return json.loads(path.read_text())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    corpus = args.output.resolve(strict=True)
    matrix = load(corpus / 'matrix.json')
    projects = {str(path.relative_to(ROOT)): path for path in (ROOT / 'examples').glob('*.json')
                if load(path).get('schema') == 'pid-project-v1'}
    assert len(matrix) == len(projects)
    assert sorted(row['project'] for row in matrix) == sorted(projects)
    provenance_hash = digest(corpus / 'provenance.json')
    controls = 0
    negative = False
    for row in matrix:
        case = corpus / row['evidence']
        assert row['provenanceSha256'] == provenance_hash
        assert digest(projects[row['project']]) == row['projectSha256']
        assert digest(case / 'project-input.json') == row['projectSha256']
        assert digest(case / 'artifacts.json') == row['generatedArtifactsSha256']
        artifacts = load(case / 'artifacts.json')
        assert artifacts['semantic']['complete'] and artifacts['semantic']['conforms']
        for field in ('s223IndependentConforms', 'completeS223InferenceEquivalent', 'brickIndependentConforms'):
            assert row[field], (row['project'], field)
        for engine in ('s223-topbraid', 's223-jena', 'brick-topbraid', 'brick-jena'):
            assert load(case / engine / 'result.json')['conforms'], (row['project'], engine)
        assert load(case / 's223-inference-comparison.json')['isomorphic']
        assert load(case / 's223-findings-comparison.json')['actionableFindingsMatch']
        has_control = bool(load(projects[row['project']]).get('functionBlocks'))
        assert row['controlChecked'] == has_control
        if has_control:
            controls += 1
            assert (case / 'control.jsonld').read_text() == artifacts['cdl']['cxfJson']
            assert (case / 'control.mo').read_text() == artifacts['cdl']['modelica']
            assert digest(case / 'control.jsonld') == row['cxfSha256']
            assert digest(case / 'control.mo') == row['modelicaSha256']
            assert 'CXF passes published cdl-cxf 0.2.0 import and cdl-model 0.2.0 validation' in (case / 'cxf-validation.log').read_text()
            translation = load(case / 'buildings/result.json')
            assert translation['translated'] and translation['compilerExitCode'] == 0
            assert translation['modelSha256'] == row['modelicaSha256']
        if (case / 'invalid-brick-part-topbraid/result.json').exists():
            for engine in ('topbraid', 'jena'):
                report = load(case / f'invalid-brick-part-{engine}/result.json')
                assert not report['conforms'] and report['reportResults'] > 0
            negative = True
    assert negative, 'Both external validators must reject the invalid Brick control'
    result = dict(projectCount=len(matrix), controlArtifactCount=controls,
                  matrixSha256=digest(corpus / 'matrix.json'), provenanceSha256=provenance_hash,
                  recorderSha256=digest(Path(__file__)),
                  scope='Completed external TopBraid/Jena constraints, full inference/finding comparison, published CXF import and actual Buildings/OpenModelica translation. Recorder checks captured receipts and hashes; fresh native/WASM equality is a separate replay gate.')
    for field in ('completeCurrentSourceSet', 'allCurrentSourceAndCapturedArtifactHashesMatch',
                  'allS223FullTopBraidAfAndBothConstraintReportsConform',
                  'allCompleteS223InferencesAndFindingsMatchNative', 'allBrickBothConstraintReportsConform',
                  'mandatoryInvalidBrickEquipmentPointRejectedBoth', 'allControlCxfPublishedReaderAccepts',
                  'allControlModelicaBuildingsTranslationsPass'):
        result[field] = True
    (corpus / 'result.json').write_text(json.dumps(result, indent=2) + '\n')
    print(f'Checked {len(matrix)} current models and {controls} actual control exports')


if __name__ == '__main__':
    main()
