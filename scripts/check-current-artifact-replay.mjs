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
const selection = JSON.parse(readFileSync(resolve(root, 'verification/followups/generated-conformance-evidence.json'), 'utf8'));
const corpus = resolve(root, process.env.ARTIFACT_CORPUS ?? selection.directory);
const output = resolve(root, process.env.ARTIFACT_REPLAY_OUTPUT ?? 'verification/followups/current-artifact-replay');
const cli = resolve(root, process.env.S223_NATIVE_CLI ?? 'target/release/s223-cli');
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
const nativeCliSha256 = digest(readFileSync(cli));
const json = path => JSON.parse(readFileSync(path, 'utf8'));
const python = process.env.S223_ORACLE_PYTHON ?? (existsSync(resolve(root, '.venv/bin/python')) ? resolve(root, '.venv/bin/python') : 'python3');
function orderedRdf(value) {
  const scratch = mkdtempSync(resolve(tmpdir(), 's223-artifact-canonical-'));
  try {
    const input = resolve(scratch, 'input.json'), output = resolve(scratch, 'output.json');
    writeFileSync(input, JSON.stringify(value));
    const result = spawnSync(python, [resolve(root, 'scripts/normalize-artifact-proof.py'), input, output], {
      encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], timeout: 120_000, maxBuffer: 1024 * 1024,
    });
    assert.equal(result.status, 0, result.stderr || String(result.error ?? result.signal));
    return json(output);
  } finally { rmSync(scratch, { recursive: true, force: true }); }
}
const receipt = json(resolve(corpus, 'result.json'));
if (!process.env.ARTIFACT_CORPUS) assert.equal(digest(readFileSync(resolve(corpus, 'result.json'))), selection.resultSha256);
const shippedProjects = readdirSync(resolve(root, 'examples')).filter(name => name.endsWith('.json'))
  .map(name => ({ project: `examples/${name}`, document: json(resolve(root, 'examples', name)) }))
  .filter(({ document }) => document.schema === 'pid-project-v1')
  .sort((a, b) => a.project.localeCompare(b.project));
assert.ok(shippedProjects.length > 0, 'No shipped v1 project examples found');
const hasFunctions = document => (document.functionBlocks ?? []).length > 0;
assert.equal(receipt.projectCount, shippedProjects.length);
assert.equal(receipt.controlArtifactCount, shippedProjects.filter(({ document }) => hasFunctions(document)).length);
for (const field of ['completeCurrentSourceSet', 'allCurrentSourceAndCapturedArtifactHashesMatch',
  'allS223FullTopBraidAfAndBothConstraintReportsConform', 'allCompleteS223InferencesAndFindingsMatchNative',
  'allBrickBothConstraintReportsConform', 'mandatoryInvalidBrickEquipmentPointRejectedBoth',
  'allControlCxfPublishedReaderAccepts', 'allControlModelicaBuildingsTranslationsPass']) assert.equal(receipt[field], true, field);
assert.equal(digest(readFileSync(resolve(corpus, 'matrix.json'))), receipt.matrixSha256);
assert.equal(digest(readFileSync(resolve(corpus, 'provenance.json'))), receipt.provenanceSha256);
const matrix = json(resolve(corpus, 'matrix.json'));
assert.equal(matrix.length, shippedProjects.length);
assert.deepEqual(matrix.map(entry => entry.project).sort(), shippedProjects.map(entry => entry.project).sort(),
  'Independent corpus must cover every shipped v1 example filename exactly once');
for (const { project, document } of shippedProjects) {
  assert.equal(matrix.find(entry => entry.project === project).controlChecked, hasFunctions(document),
    `${project}: independent control coverage must match authored function blocks`);
}
const wasm = readFileSync(resolve(root, 'web/pkg/s223_wasm_bg.wasm'));
const build = json(resolve(root, 'web/pkg/engine-build.json'));
assert.equal(digest(wasm), build.wasmSha256);
assert.equal(wasm.length, build.bytes);
await init({ module_or_path: wasm });
mkdirSync(output, { recursive: true });
const cases = [];
for (const entry of matrix) {
  const capturedPath = resolve(corpus, entry.evidence, 'project-input.json');
  const captured = readFileSync(capturedPath);
  assert.equal(digest(captured), entry.projectSha256);
  assert.equal(digest(readFileSync(resolve(root, entry.project))), entry.projectSha256, 'example changed since independent validation');
  const artifactBytes = readFileSync(resolve(corpus, entry.evidence, 'artifacts.json'));
  assert.equal(digest(artifactBytes), entry.generatedArtifactsSha256);
  const expected = orderedRdf(JSON.parse(artifactBytes));
  const native = spawnSync(cli, ['generate-project', capturedPath], { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  assert.equal(native.status, 0, native.stderr);
  const normalizedNative = orderedRdf(JSON.parse(native.stdout));
  assert.deepEqual(normalizedNative, expected, `${entry.evidence}: native artifact changed since independent validation`);
  assert.deepEqual(orderedRdf(JSON.parse(generate_artifacts(captured.toString()))), expected, `${entry.evidence}: browser artifact differs from independently validated capture`);
  cases.push({ project: entry.project, projectSha256: entry.projectSha256,
    validatedArtifactSha256: entry.generatedArtifactsSha256, fullNativeArtifactEqual: true, fullWasmArtifactEqual: true });
  console.log(`${entry.evidence}: complete fresh native/WASM artifacts equal independently validated capture`);
}
assert.equal(digest(readFileSync(cli)), nativeCliSha256, 'Native executable changed during replay');
const proof = { scope: 'Complete artifact equality with RDF graph fields compared as exact RDF 1.1 terms modulo blank-node identity and keyed context records compared as multisets; opaque context values, other array ordering and numeric lexical forms retained. Captured inputs of independent TopBraid/Jena, published CXF reader and Buildings/OpenModelica receipts; no new external execution claimed.',
  nativeCliSha256, wasmSha256: digest(wasm),
  checkerSha256: digest(readFileSync(new URL(import.meta.url))),
  externalReceiptSha256: digest(readFileSync(resolve(corpus, 'result.json'))), cases };
writeFileSync(resolve(output, 'result.json'), JSON.stringify(proof, null, 2) + '\n');
console.log(`All ${cases.length} complete current native/WASM artifacts match independent receipts`);
