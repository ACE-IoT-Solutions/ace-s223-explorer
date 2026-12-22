import {verificationFile} from './verification-output.mjs';
// Actual production WASM against independently validated, immutable published models.
import fs from 'node:fs';
import { createHash, webcrypto } from 'node:crypto';
import { performance } from 'node:perf_hooks';
import init, { validate_turtle } from '../web/pkg/s223_wasm.js';
if (!globalThis.crypto) globalThis.crypto = webcrypto;
const read = path => fs.readFileSync(new URL(path, import.meta.url), 'utf8');
const write = (path, text) => fs.writeFileSync(verificationFile(path), text);
const bytes = fs.readFileSync(new URL('../web/pkg/s223_wasm_bg.wasm', import.meta.url));
await init({ module_or_path: bytes });
const results = [];
for (const id of ['A1', 'A2', 'A11']) {
  const name = id.replace('A', 'A-');
  const input = read(`../verification/corpus/open223-g36-${name}.ttl`);
  const pin = JSON.parse(read(`../verification/corpus/open223-g36-${name}.json`));
  const hash = createHash('sha256').update(input).digest('hex');
  if (hash !== pin.sha256) throw new Error(`${id}: published fixture checksum mismatch`);
  const oracleDirectory = id === 'A1' ? 'published-vav-topbraid' : `published-g36-${id}-topbraid`;
  const outputPrefix = id === 'A1' ? 'a4-published' : `a4-published-${id}`;
  const oracle = JSON.parse(read(`../verification/${oracleDirectory}/result.json`));
  if (oracle.dataSha256 !== hash) throw new Error(`${id}: oracle used a different input`);
  if (oracle.validationRun !== true || oracle.globalSchedule !== true) throw new Error(`${id}: oracle did not run complete fixed-point inference and validation`);
  const start = performance.now();
  const output = JSON.parse(validate_turtle(input));
  const elapsedMs = Math.round(performance.now() - start);
  const report = output.semantic;
  if (!report?.complete || !report.applicable) throw new Error(`${id}: incomplete or inapplicable result: ${JSON.stringify(output)}`);
  write(`../verification/${outputPrefix}-inferred.ttl`, report.inferredTurtle);
  write(`../verification/${outputPrefix}-report.ttl`, report.reportTurtle);
  const result = { model: pin.source, inputSha256: hash, elapsedMs, complete: report.complete,
    conforms: report.conforms, findings: report.issues.length,
    referenceConforms: oracle.conforms, referenceFindings: oracle.reportResults,
    conformanceAndCountMatch: report.conforms === oracle.conforms && report.issues.length === oracle.reportResults };
  results.push(result);
  if (!result.conformanceAndCountMatch) throw new Error(JSON.stringify(result));
}
const evidence = { runtime: 'Actual production WebAssembly', wasmSha256: createHash('sha256').update(bytes).digest('hex'),
  scope: 'Full pinned root/import shape graph, model-entry focus, all severities',
  results, exactGraphAndFindingComparison: 'Run separate comparison scripts; counts alone are not proof' };
write('../verification/published-models-wasm.json', JSON.stringify(evidence, null, 2) + '\n');
console.log(JSON.stringify(evidence, null, 2));
