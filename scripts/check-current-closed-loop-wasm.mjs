// Replay the current nine-case real-controller receipt in actual WebAssembly.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {createHash,webcrypto} from 'node:crypto';
import {gunzipSync} from 'node:zlib';
import init,{generate_artifacts,simulate_project,evaluate_apar} from '../web/pkg/s223_wasm.js';

const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const evidence=path.join(root,'verification/followups/third-pass-simulation/closed-loop-matrix-final');
const output=path.resolve(root,process.env.CLOSED_LOOP_WASM_OUTPUT??'verification/followups/third-pass-simulation/closed-loop-wasm-final');
const digest=bytes=>createHash('sha256').update(bytes).digest('hex');
const read=name=>fs.readFileSync(path.join(evidence,name));
const json=name=>JSON.parse(read(name));
const receiptSha256='a4c8246859143451207a0cde8c6ac25247ab8c2f02c96f352035efff8430ed6d';
const manifestSha256='defecb6f80c07dcded362d1c889e8d54a6a81574f667680c84387592438e21e5';
assert.equal(digest(read('result.json')),receiptSha256,'Native provenance receipt changed');
assert.equal(digest(read('manifest.json')),manifestSha256,'Native manifest changed');
const receipt=json('result.json'),manifest=json('manifest.json');
assert.equal(receipt.cases,9);
assert.equal(receipt.unchangedRealControllers,true);
assert.equal(receipt.noPerCasePhysicalOrThresholdTuning,true);
for(const file of manifest.files){const bytes=read(file.path);assert.equal(bytes.length,file.bytes,file.path);assert.equal(digest(bytes),file.sha256,file.path)}
for(const [file,hash] of Object.entries(receipt.sourceHashes))assert.equal(digest(fs.readFileSync(path.join(root,file))),hash,`${file}: source changed`);
const project=fs.readFileSync(path.join(root,'examples/apar-instrumented-ahu.json'),'utf8');
const parameters=JSON.parse(fs.readFileSync(path.join(root,'examples/apar-instrumented-ahu-parameters.json'),'utf8'));
const baseRequest=JSON.parse(fs.readFileSync(path.join(root,'examples/apar-instrumented-ahu-request.json'),'utf8'));
const matrix=json('matrix.json');
assert.deepEqual(matrix.map(row=>row.id).sort(),['healthy','cooling-stuck-open','cooling-stuck-closed','heating-stuck-open','outdoor-stuck-open','outdoor-stuck-closed','mixed-sensor-low','mixed-sensor-high','unoccupied'].sort());
const bytes=fs.readFileSync(path.join(root,'web/pkg/s223_wasm_bg.wasm'));
const build=JSON.parse(fs.readFileSync(path.join(root,'web/pkg/engine-build.json'),'utf8'));
assert.equal(digest(bytes),build.wasmSha256);assert.equal(bytes.length,build.bytes);
globalThis.crypto??=webcrypto;
await init({module_or_path:bytes});
const generated=JSON.parse(generate_artifacts(project));
assert.equal(generated.semanticConformance,'official-shacl-conforms');
assert.equal(generated.semantic.issues.length,0);
assert.ok(!generated.diagnostics.some(item=>item.severity==='error'));
const instances=generated.fdd.aparInstances;
fs.mkdirSync(output,{recursive:true});
const provenance={runtime:'Actual Node WebAssembly',wasmSha256:digest(bytes),nativeReceiptSha256:receiptSha256,nativeManifestSha256:manifestSha256,nativeRunnerSha256:receipt.runnerSha256,engineBuildSha256:digest(fs.readFileSync(path.join(root,'web/pkg/engine-build.json'))),sourceHashes:receipt.sourceHashes,checkerSha256:digest(fs.readFileSync(fileURLToPath(import.meta.url)))};
fs.writeFileSync(path.join(output,'provenance.json'),JSON.stringify(provenance,null,2)+'\n');
function equivalent(expected,actual,at='trace'){
 if(typeof expected==='number'&&typeof actual==='number'){
  assert.ok(Number.isFinite(expected)&&Number.isFinite(actual)&&Math.abs(expected-actual)<=1e-9+1e-10*Math.max(Math.abs(expected),Math.abs(actual)),`${at}: ${expected} != ${actual}`);
 }else if(Array.isArray(expected)&&Array.isArray(actual)){
  assert.equal(actual.length,expected.length,at);expected.forEach((item,index)=>equivalent(item,actual[index],`${at}[${index}]`));
 }else if(expected&&actual&&typeof expected==='object'&&typeof actual==='object'){
  assert.deepEqual(Object.keys(actual).sort(),Object.keys(expected).sort(),at);for(const key of Object.keys(expected))equivalent(expected[key],actual[key],`${at}.${key}`);
 }else assert.equal(actual,expected,at);
}
const cases=[];
for(const row of matrix){
 const request=json(`${row.id}/request.json`);
 const restored={...request,occupied:baseRequest.occupied};delete restored.faults;
 assert.deepEqual(restored,baseRequest,`${row.id}: per-case plant or boundary tuning`);
 assert.deepEqual(request.faults??{},row.faults);
 assert.equal(request.occupied,row.id==='unoccupied'?false:true);
 const native=JSON.parse(gunzipSync(read(`${row.id}/result.json.gz`)));
 equivalent(native.instances,instances,`${row.id}.instances`);
 equivalent(native.artifactDiagnostics,generated.diagnostics,`${row.id}.artifactDiagnostics`);
 const actual=JSON.parse(simulate_project(project,JSON.stringify(request)));
 assert.ok(actual.result,`${row.id}: missing physical result`);
 equivalent(native.simulation.result,actual.result,`${row.id}.fullResult`);
 equivalent(native.simulation.series,actual.series,`${row.id}.allBoundObservationSeries`);
 equivalent(native.simulation.diagnostics,actual.diagnostics,`${row.id}.diagnostics`);
 assert.ok(Math.abs(actual.result.combinedEnergyBalanceResidualJ)<1e-3,`${row.id}: energy conservation`);
 const evaluation=JSON.parse(evaluate_apar(JSON.stringify(instances),JSON.stringify(actual.series),JSON.stringify(parameters)));
 equivalent(native.evaluation,evaluation,`${row.id}.allAparOutcomes`);
 const faults=evaluation.results.filter(result=>result.state==='fault').map(result=>result.ruleNumber).sort((a,b)=>a-b);
 assert.deepEqual(faults,row.actualFaultRules);
 if(row.id==='outdoor-stuck-closed'){assert.equal(faults.length,0);assert.match(row.scope,/Intentionally undetected/)}
 if(row.id==='unoccupied')assert.ok(evaluation.results.every(result=>result.applicability==='notApplicable'));
 cases.push({id:row.id,requestSha256:digest(read(`${row.id}/request.json`)),nativeTraceSha256:digest(read(`${row.id}/result.json.gz`)),wasmResultSha256:digest(JSON.stringify(actual.result)),wasmSeriesSha256:digest(JSON.stringify(actual.series)),samples:actual.result.samples.length,fullSimulationResultParity:true,allObservationSeriesParity:true,allAparOutcomesParity:true,actualFaultRules:faults,scope:row.scope});
 fs.writeFileSync(path.join(output,'matrix.json'),JSON.stringify(cases,null,2)+'\n');
 console.log(`${row.id}: full physical result, observation series and APAR parity`);
}
const result={cases:cases.length,allFullSimulationResultsMatch:true,allBoundObservationSeriesMatch:true,allAparOutcomesMatch:true,unchangedRealControllers:true,outdoorStuckClosedRemainsExplicitlyUndetected:true,notClaimed:receipt.notClaimed,...provenance};
assert.equal(digest(fs.readFileSync(path.join(root,'web/pkg/s223_wasm_bg.wasm'))),provenance.wasmSha256,'WASM changed during replay');
for(const [file,hash] of Object.entries(receipt.sourceHashes))assert.equal(digest(fs.readFileSync(path.join(root,file))),hash,`${file}: source changed during replay`);
fs.writeFileSync(path.join(output,'result.json'),JSON.stringify(result,null,2)+'\n');
const files=['provenance.json','matrix.json','result.json'].map(file=>{const bytes=fs.readFileSync(path.join(output,file));return{path:file,bytes:bytes.length,sha256:digest(bytes)}});
fs.writeFileSync(path.join(output,'manifest.json'),JSON.stringify({files},null,2)+'\n');
console.log(JSON.stringify(result));
