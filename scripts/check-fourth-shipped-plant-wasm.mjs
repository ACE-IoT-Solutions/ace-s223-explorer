// Actual WASM parity for every current shipped physical preset and named unsupported plant.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {createHash,webcrypto} from 'node:crypto';
import {gunzipSync} from 'node:zlib';
import {sourceAttribution} from './layout-source-attribution.mjs';
import {physicsComparator} from './physics-parity.mjs';
import init,{simulate_project} from '../web/pkg/s223_wasm.js';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const evidence=path.join(root,'verification/fourth-pass/simulation/shipped-physical-current');
const output=path.join(root,'verification/fourth-pass/simulation/shipped-physical-wasm');
const hash=bytes=>createHash('sha256').update(bytes).digest('hex');
const read=file=>fs.readFileSync(path.join(evidence,file));
const json=file=>JSON.parse(read(file));
const receipt=json('result.json'),matrix=json('matrix.json'),manifest=json('manifest.json');
assert.equal(receipt.supportedExamples,12);assert.equal(receipt.unsupportedExamplesNamed,2);
assert.equal(matrix.length,12);assert.equal(new Set(matrix.map(r=>r.example)).size,12);
for(const row of manifest.files){const bytes=read(row.path);assert.equal(bytes.length,row.bytes,row.path);assert.equal(hash(bytes),row.sha256,row.path)}
const bytes=fs.readFileSync(path.join(root,'web/pkg/s223_wasm_bg.wasm'));
const build=JSON.parse(fs.readFileSync(path.join(root,'web/pkg/engine-build.json'),'utf8'));
assert.equal(hash(bytes),build.wasmSha256);assert.equal(bytes.length,build.bytes);
globalThis.crypto??=webcrypto;await init({module_or_path:bytes});
const {same,stats}=physicsComparator();
fs.mkdirSync(output,{recursive:true});const cases=[];
for(const row of matrix){
 const project=fs.readFileSync(path.join(root,`examples/${row.example}.json`));
 const request=fs.readFileSync(path.join(root,`examples/${row.request}.json`));
 const attribution=sourceAttribution(root,`examples/${row.example}.json`,row.projectSha256);assert.equal(hash(request),row.requestSha256,`${row.example}: request changed`);
 assert.equal(JSON.parse(request).coilConductanceRatio,6);
 const native=JSON.parse(gunzipSync(read(row.example+'.json.gz')));
 const actual=JSON.parse(simulate_project(project.toString(),request.toString()));
 assert.ok(actual.result,`${row.example}: missing physical result`);assert.equal(actual.semanticConformance,'official-shacl-conforms');
 same(native.result,actual.result,`${row.example}.fullResult`);same(native.series,actual.series,`${row.example}.allPropertySeries`);same(native.diagnostics,actual.diagnostics,`${row.example}.diagnostics`);
 cases.push({example:row.example,projectSha256:row.projectSha256,currentSourceAttribution:attribution,requestSha256:row.requestSha256,nativeTraceSha256:hash(read(row.example+'.json.gz')),fullSimulationResultParity:true,allPropertySeriesParity:true,samples:actual.result.samples.length});
 fs.writeFileSync(path.join(output,'matrix.json'),JSON.stringify(cases,null,2)+'\n');console.log(row.example+': actual WASM matches complete native physical result and series');
}
for(const [name,kind]of[['hot-water-plant','boiler'],['chilled-water-plant','chiller']]){
 const project=fs.readFileSync(path.join(root,`examples/${name}.json`),'utf8');const request=fs.readFileSync(path.join(root,'examples/simulation-request.json'),'utf8');
 const actual=JSON.parse(simulate_project(project,request));assert.equal(actual.result,null);assert.ok(actual.diagnostics.some(d=>d.code==='UnsupportedPhysicalEquipment'&&d.message.toLowerCase().includes(kind)));
 same(json(name+'-unsupported.json').diagnostics,actual.diagnostics,`${name}.unsupportedDiagnostics`);
}
assert.equal(hash(fs.readFileSync(path.join(root,'web/pkg/s223_wasm_bg.wasm'))),build.wasmSha256,'Module changed during replay');
const result={supportedExamples:cases.length,residualComparison:stats,physicsComparatorSha256:hash(fs.readFileSync(new URL('./physics-parity.mjs',import.meta.url))),unsupportedExamplesNamed:2,allFullSimulationResultsMatch:true,allPropertySeriesMatch:true,wasmSha256:build.wasmSha256,nativeCliSha256:receipt.nativeCliSha256,nativeReceiptSha256:hash(read('result.json')),nativeManifestSha256:hash(read('manifest.json')),checkerSha256:hash(fs.readFileSync(fileURLToPath(import.meta.url)))};
fs.writeFileSync(path.join(output,'result.json'),JSON.stringify(result,null,2)+'\n');console.log(JSON.stringify(result));
