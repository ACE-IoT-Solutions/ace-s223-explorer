// Isolated candidate-engine verification; never advertises production capability.
const fs = require('node:fs');
const path = require('node:path');
const { gzipSync } = require('node:zlib');
const { performance } = require('node:perf_hooks');
const { createHash } = require('node:crypto');
const root = path.resolve(__dirname, '..');
const read = name => fs.readFileSync(path.join(root, name), 'utf8');
const version = process.argv[2] ?? '0.6.0';
if (!['0.6.0', '0.5.1', '0.5.1-msrv185'].includes(version)) throw new Error('Unsupported candidate version');
const candidateDirectory = version === '0.5.1-msrv185' ? 'shifty-msrv185' : version === '0.5.1' ? 'shifty-051' : 'shifty-spike';
const moduleName = version === '0.5.1-msrv185' ? 's223_shifty_msrv185_spike' : version === '0.5.1' ? 's223_shifty_051_spike' : 's223_shifty_spike';
const mode = process.argv[3] ?? 'union-all';
if (!['union-all', 'data'].includes(mode)) throw new Error('Unsupported graph mode');
let artifactPrefix = (version === '0.5.1-msrv185' ? 'shifty-msrv185' : version === '0.5.1' ? 'shifty-051' : 'shifty') + (mode === 'data' ? '-data' : '');
const engine = require(path.join(root, `target/${candidateDirectory}/pkg/${moduleName}.js`));
const shapes = read('verification/corpus/oracle-smoke-shapes.ttl');
for (const [name, expected] of [['good', true], ['bad', false]]) {
  const result = JSON.parse(engine.probe(read(`verification/corpus/oracle-smoke-${name}.ttl`), shapes));
  if (result.conforms !== expected || result.inferredTriples !== 1 || result.reportResults !== (expected ? 0 : 1)) {
    throw new Error(`Candidate disagrees with independent smoke oracle: ${JSON.stringify(result)}`);
  }
}
const closure = read('target/shifty-spike/closure.ttl');
const inputPath = process.argv[4] ?? 'verification/corpus/open223-g36-A-1.ttl';
const input = read(inputPath);
const inputSha256 = createHash('sha256').update(input).digest('hex');
if (process.argv[4]) artifactPrefix += `-${inputSha256.slice(0, 12)}`;
const prepareStart = performance.now();
const prepared = mode === 'data' ? engine.prepare_data_focus(closure) : engine.prepare(closure);
const prepareMs = Math.round(performance.now() - prepareStart);
let result;
const validationMs = [];
for (let index = 0; index < 3; index++) {
  const start = performance.now();
  result = JSON.parse(prepared.validate(input));
  validationMs.push(Math.round(performance.now() - start));
}
prepared.free();
if (typeof result.conforms !== 'boolean') throw new Error(JSON.stringify(result));
fs.writeFileSync(path.join(root, `verification/${artifactPrefix}-published-vav-report.ttl`), result.reportTurtle);
fs.writeFileSync(path.join(root, `verification/${artifactPrefix}-published-vav-inferred.ttl`), result.inferredTurtle);
const bytes = fs.readFileSync(path.join(root, `target/${candidateDirectory}/pkg/${moduleName}_bg.wasm`));
const evidence = {
  runtime: 'Node actual WebAssembly', candidate: `shifty-engine ${version}`,
  inputPath, inputSha256,
  productionIntegrated: false, unsupportedPolicy: 'Error', graphMode: mode === 'data' ? 'Union (data focus, ontology readable)' : 'UnionAll',
  independentSmokeCases: 'positive, negative and inferred triple counts agree with pySHACL',
  rawBytes: bytes.length, gzipBytes: gzipSync(bytes).length, prepareMs, validationMs,
  publishedModel: { conforms: result.conforms, inferredTriples: result.inferredTriples, reportResults: result.reportResults },
  publishedModelReferenceEquivalence: 'not yet verified',
};
fs.writeFileSync(path.join(root, `verification/${artifactPrefix}-spike-runtime.json`), JSON.stringify(evidence, null, 2) + '\n');
console.log(JSON.stringify(evidence, null, 2));
