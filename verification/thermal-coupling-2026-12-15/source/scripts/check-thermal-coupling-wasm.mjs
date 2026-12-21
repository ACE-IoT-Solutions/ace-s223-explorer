import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import {createHash,webcrypto} from 'node:crypto';
import {gunzipSync} from 'node:zlib';
import init,{simulate_from_graph} from '../web/pkg/s223_wasm.js';
globalThis.crypto??=webcrypto;
const [directory,output]=process.argv.slice(2);assert.ok(directory&&output);
const root=path.resolve(directory),read=p=>fs.readFileSync(path.join(root,p)),receipt=JSON.parse(read('result.json'));
assert.equal(receipt.status,'pass');const graph=read('model.trig').toString(),bytes=fs.readFileSync(new URL('../web/pkg/s223_wasm_bg.wasm',import.meta.url));await init({module_or_path:bytes});
let maximumStateDifferenceK=0,maximumResidualDifferenceJ=0;
function same(a,b,at='result',key=''){
 if(typeof a==='number'&&typeof b==='number'){
  assert.ok(Number.isFinite(a)&&Number.isFinite(b),at);const delta=Math.abs(a-b);
  const residual=/residualj$/i.test(key);
  if(residual){assert.ok(Math.abs(a)<0.001&&Math.abs(b)<0.001,at);maximumResidualDifferenceJ=Math.max(maximumResidualDifferenceJ,delta)}
  if(at.includes('emperaturesC'))maximumStateDifferenceK=Math.max(maximumStateDifferenceK,delta);
  assert.ok(delta<=(residual?0.0001:1e-9+1e-10*Math.max(Math.abs(a),Math.abs(b))),`${at}: ${a} != ${b}`);
 }else if(Array.isArray(a)&&Array.isArray(b)){assert.equal(a.length,b.length,at);a.forEach((v,i)=>same(v,b[i],`${at}[${i}]`))}
 else if(a&&b&&typeof a==='object'&&typeof b==='object'){assert.deepEqual(Object.keys(a).sort(),Object.keys(b).sort(),at);for(const k of Object.keys(a))same(a[k],b[k],`${at}.${k}`,k)}
 else assert.equal(a,b,at);
}
const checks=[];
for(const [name,scenario]of Object.entries(receipt.cases))for(const dt of Object.keys(scenario.cadences)){
 const native=JSON.parse(gunzipSync(read(`${name}/dt${dt}-native.json.gz`)));
 const actual=JSON.parse(simulate_from_graph(graph,read(`${name}/dt${dt}-request.json`).toString()));
 assert.ok(actual.result,JSON.stringify(actual.diagnostics));same(actual.result,native.result);
 checks.push({case:name,timestepSeconds:Number(dt),completePhysicalResultEqual:true});console.log(`${name}/dt${dt}: full coupled result agrees`);
}
assert.equal(checks.length,12);
fs.writeFileSync(output,JSON.stringify({status:'pass',scope:receipt.scope,hvacCoupled:true,wholeBuildingValidated:false,checks,maximumStateDifferenceK,maximumResidualDifferenceJ,residualDifferenceLimitJ:0.0001,individualResidualLimitJ:0.001,wasmSha256:createHash('sha256').update(bytes).digest('hex'),nativeReceiptSha256:createHash('sha256').update(read('result.json')).digest('hex'),nativeCliSha256:receipt.nativeCliSha256,checkerSha256:createHash('sha256').update(fs.readFileSync(new URL(import.meta.url))).digest('hex')},null,2)+'\n');
