#!/usr/bin/env node
// Reuse independent receipts only when fresh native/WASM artifacts match them.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, writeFileSync, mkdirSync, existsSync, mkdtempSync, rmSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { tmpdir } from 'node:os';
import init, { generate_artifacts } from '../web/pkg/s223_wasm.js';

const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const corpus = resolve(root, process.env.ARTIFACT_CORPUS ?? 'verification/fourth-pass/generated-conformance');
const output = resolve(root, process.env.ARTIFACT_REPLAY_OUTPUT ?? 'verification/fourth-pass/artifact-replay');
const cli = resolve(root, process.env.S223_NATIVE_CLI ?? 'target/followup-tools/fourth-conformance-cli-52130166aacb0e20');
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
const nativeCliSha256 = digest(readFileSync(cli));
const json = path => JSON.parse(readFileSync(path, 'utf8'));
const python = process.env.S223_ORACLE_PYTHON ?? (existsSync(resolve(root, '.venv/bin/python')) ? resolve(root, '.venv/bin/python') : 'python3');
const canonicalizer = `import json,sys,rdflib
from pathlib import Path
from rdflib.compare import to_canonical_graph
rdflib.NORMALIZE_LITERALS=False
def walk(value,key=''):
 if isinstance(value,str) and key in ['turtle','assertedTurtle','inferredTurtle','reportTurtle','modelTurtle']:
  graph=rdflib.Graph().parse(data=value,format='turtle')
  return sorted(tuple(term.n3() for term in triple) for triple in to_canonical_graph(graph))
 if isinstance(value,list): return [walk(item) for item in value]
 if isinstance(value,dict): return {name:walk(item,name) for name,item in value.items()}
 return value
with open(sys.argv[1],encoding='utf8') as stream: value=walk(json.load(stream))
Path(sys.argv[2]).write_text(json.dumps(value),encoding='utf8')`;
function orderedRdf(value) {
  const scratch = mkdtempSync(resolve(tmpdir(), 's223-artifact-canonical-'));
  try {
    const input = resolve(scratch, 'input.json'), output = resolve(scratch, 'output.json');
    writeFileSync(input, JSON.stringify(value));
    const result = spawnSync(python, ['-c', canonicalizer, input, output], {
      encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], timeout: 120_000, maxBuffer: 1024 * 1024,
    });
    assert.equal(result.status, 0, result.stderr || String(result.error ?? result.signal));
    return json(output);
  } finally { rmSync(scratch, { recursive: true, force: true }); }
}

const receipt=json(resolve(corpus,'result.json')),matrix=json(resolve(corpus,'matrix.json'));
assert.equal(receipt.status,'pass');assert.equal(matrix.length,receipt.projects);assert.equal(digest(readFileSync(resolve(corpus,'matrix.json'))),receipt.matrixSha256);
const wasm=readFileSync(resolve(root,'web/pkg/s223_wasm_bg.wasm'));await init({module_or_path:wasm});
mkdirSync(output,{recursive:true});const cases=[];
for(const entry of matrix){
 const stem=entry.project.split('/').pop().replace(/\.json$/,''),folder=resolve(corpus,stem,entry.evidence),source=readFileSync(resolve(folder,'project-input.json'));
 assert.equal(digest(source),entry.projectSha256);assert.equal(digest(readFileSync(resolve(root,entry.project))),entry.projectSha256);
 assert.equal(digest(readFileSync(resolve(corpus,stem,'provenance.json'))),entry.provenanceSha256);
 const artifact=readFileSync(resolve(folder,'artifacts.json'));assert.equal(digest(artifact),entry.generatedArtifactsSha256);
 for(const field of ['s223IndependentConforms','completeS223InferenceEquivalent','brickIndependentConforms'])assert.equal(entry[field],true);
 const expected=orderedRdf(JSON.parse(artifact));
 const native=spawnSync(cli,['generate-project',resolve(folder,'project-input.json')],{encoding:'utf8',maxBuffer:64*1024*1024});assert.equal(native.status,0,native.stderr);
 assert.deepEqual(orderedRdf(JSON.parse(native.stdout)),expected,entry.project+': immutable captured generator changed');
 const actual=JSON.parse(generate_artifacts(source.toString()));writeFileSync(resolve(output,stem+'.json'),JSON.stringify(actual));
 assert.deepEqual(orderedRdf(actual),expected,entry.project+': final WASM differs from independent validated artifact');
 cases.push({project:entry.project,sourceSha256:entry.projectSha256,validatedArtifactSha256:entry.generatedArtifactsSha256,fullNativeArtifactEqual:true,fullWasmArtifactEqual:true});console.log(stem+': complete final WASM artifact matches validated capture');
}
assert.equal(digest(readFileSync(cli)),nativeCliSha256);
writeFileSync(resolve(output,'result.json'),JSON.stringify({status:'pass',scope:'Exact complete artifact replay, canonical RDF 1.1 graph terms modulo blank-node identity; current captures with independently validated payloads; the corpus records original external executions and any exact metadata-only rebinding.',wasmSha256:digest(wasm),nativeCliSha256,externalReceiptSha256:digest(readFileSync(resolve(corpus,'result.json'))),cases},null,2)+'\n');
