// Replay complete actual native room-physics results in the browser's Rust WASM module.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {createHash,webcrypto} from 'node:crypto';
import {gunzipSync} from 'node:zlib';
import init,{simulate_from_graph} from '../web/pkg/s223_wasm.js';
import {physicsComparator} from './physics-parity.mjs';
globalThis.crypto??=webcrypto;
const [directory,output]=process.argv.slice(2);
assert.ok(directory&&output,'Explicit room evidence directory and output JSON required');
const root=path.resolve(directory),read=name=>fs.readFileSync(path.join(root,name));
const source=JSON.parse(read('result.json'));assert.equal(source.status,'pass');
const bytes=fs.readFileSync(new URL('../web/pkg/s223_wasm_bg.wasm',import.meta.url));await init({module_or_path:bytes});
const graph=read('model-without-source-project.trig').toString(),comparator=physicsComparator(),checks=[];
for(const id of Object.keys(source.cases))for(const cadence of ['dt60','dt30','dt15','dt1']){
 const request=read(`${id}/${cadence}-request.json`).toString();
 const native=JSON.parse(gunzipSync(read(`${id}/${cadence}-native.json.gz`)));
 const actual=JSON.parse(simulate_from_graph(graph,request));
 assert.ok(actual.result,JSON.stringify(actual.diagnostics));assert.equal(actual.semantic.complete,true);assert.equal(actual.semantic.conforms,true);
 comparator.same(actual.result,native.result,`${id}/${cadence}`);
 checks.push({case:id,cadence,samples:actual.result.samples.length,completePhysicalResultEqual:true});
 console.log(`${id}/${cadence}: full native/WASM physical result agrees`);
}
fs.mkdirSync(path.dirname(path.resolve(output)),{recursive:true});
fs.writeFileSync(output,JSON.stringify({status:'pass',wholeBuildingValidated:false,scope:source.scope,wasmSha256:createHash('sha256').update(bytes).digest('hex'),nativeCliSha256:source.cliSha256,graphSha256:createHash('sha256').update(graph).digest('hex'),nativeReceiptSha256:createHash('sha256').update(read('result.json')).digest('hex'),physicsComparatorSha256:createHash('sha256').update(fs.readFileSync(new URL('./physics-parity.mjs',import.meta.url))).digest('hex'),residualComparison:comparator.stats,checks},null,2)+'\n');
