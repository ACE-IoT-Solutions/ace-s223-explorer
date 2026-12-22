// Replay all complete native room-envelope results through actual Rust WASM.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {createHash,webcrypto} from 'node:crypto';
import {gunzipSync} from 'node:zlib';
import init,{simulate_thermal_from_graph} from '../web/pkg/s223_wasm.js';
globalThis.crypto??=webcrypto;
const [directory,output]=process.argv.slice(2);
assert.ok(directory&&output,'Provide captured thermal directory and output receipt');
const root=path.resolve(directory),read=name=>fs.readFileSync(path.join(root,name));
const receipt=JSON.parse(read('result.json'));assert.equal(receipt.status,'pass');
const wasm=fs.readFileSync(new URL('../web/pkg/s223_wasm_bg.wasm',import.meta.url));
await init({module_or_path:wasm});
const graph=read('model.trig').toString(),checks=[];
let maximumTemperatureDifferenceK=0,maximumResidualDifferenceJ=0;
function same(a,b,at='result',key=''){
 if(typeof a==='number'&&typeof b==='number'){
  assert.ok(Number.isFinite(a)&&Number.isFinite(b),at);
  const delta=Math.abs(a-b),residual=['residualJ','energyResidualJ'].includes(key);
  if(residual){
   // Extensive-ledger cancellation after up to 172,800 steps. Both runtimes
   // must independently meet the conservation criterion. State bounds stay strict.
   assert.ok(Math.abs(a)<receipt.criteria.energyResidualJ&&Math.abs(b)<receipt.criteria.energyResidualJ,at);
   maximumResidualDifferenceJ=Math.max(maximumResidualDifferenceJ,delta);
  }else if(at.includes('emperaturesC'))maximumTemperatureDifferenceK=Math.max(maximumTemperatureDifferenceK,delta);
  assert.ok(delta<=(residual?0.02:1e-9+1e-10*Math.max(Math.abs(a),Math.abs(b))),`${at}: ${a} != ${b}`);
 }else if(Array.isArray(a)&&Array.isArray(b)){
  assert.equal(a.length,b.length,at);a.forEach((v,i)=>same(v,b[i],`${at}[${i}]`));
 }else if(a&&b&&typeof a==='object'&&typeof b==='object'){
  assert.deepEqual(Object.keys(a).sort(),Object.keys(b).sort(),at);
  for(const k of Object.keys(a))same(a[k],b[k],`${at}.${k}`,k);
 }else assert.equal(a,b,at);
}
for(const [name,test] of Object.entries(receipt.cases))for(const dt of Object.keys(test.cadences)){
 const native=JSON.parse(gunzipSync(read(`${name}/dt${dt}-native.json.gz`)));
 const actual=JSON.parse(simulate_thermal_from_graph(graph,read(`${name}/dt${dt}-request.json`).toString()));
 assert.ok(actual.result,JSON.stringify(actual.diagnostics));assert.equal(actual.semantic.conforms,true);assert.equal(actual.semantic.complete,true);
 same(actual.result,native.result);
 checks.push({case:name,timestepSeconds:Number(dt),samples:actual.result.samples.length,completeThermalResultEqual:true});
 console.log(`${name}/dt${dt}: complete thermal result agrees`);
}
fs.writeFileSync(output,JSON.stringify({status:'pass',scope:receipt.scope,wholeBuildingValidated:false,hvacCoupled:false,checks,maximumTemperatureDifferenceK,maximumResidualDifferenceJ,residualDifferenceLimitJ:0.02,individualResidualLimitJ:receipt.criteria.energyResidualJ,wasmSha256:createHash('sha256').update(wasm).digest('hex'),nativeReceiptSha256:createHash('sha256').update(read('result.json')).digest('hex'),nativeCliSha256:receipt.nativeCliSha256,checkerSha256:createHash('sha256').update(fs.readFileSync(new URL(import.meta.url))).digest('hex')},null,2)+'\n');
