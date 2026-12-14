#!/usr/bin/env node
// Replay every independently executed physical case through the actual browser module.
import fs from 'node:fs';
import path from 'node:path';
import {createHash,webcrypto} from 'node:crypto';
import {gunzipSync} from 'node:zlib';
import init,{capabilities,simulate_project} from '../web/pkg/s223_wasm.js';
const root=path.resolve(new URL('..',import.meta.url).pathname);
const evidence=path.resolve(root,process.env.PHYSICS_EVIDENCE??'verification/followups/third-pass-simulation/independent-current-reference');
const output=path.resolve(root,process.env.PHYSICS_WASM_OUTPUT??'verification/followups/third-pass-simulation/independent-current-wasm');
const hash=bytes=>createHash('sha256').update(bytes).digest('hex');
const read=file=>JSON.parse(fs.readFileSync(file,'utf8'));
const manifest=read(path.join(evidence,'manifest.json'));
for(const item of manifest.files){const bytes=fs.readFileSync(path.join(evidence,item.path));if(hash(bytes)!==item.sha256||bytes.length!==item.bytes)throw Error(`Independent evidence changed: ${item.path}`)}
const independent=read(path.join(evidence,'result.json'));
if(!independent.fullCaseSet||!independent.allIndependentModelicaBalanceAndSteadyChecksPass)throw Error('Incomplete independent execution');
const cases=read(path.join(evidence,'matrix.json'));
const bytes=fs.readFileSync(path.join(root,'web/pkg/s223_wasm_bg.wasm'));const build=read(path.join(root,'web/pkg/engine-build.json'));
if(hash(bytes)!==build.wasmSha256||bytes.length!==build.bytes)throw Error('Actual WASM identity differs from build receipt');
globalThis.crypto??=webcrypto;await init({module_or_path:bytes});fs.mkdirSync(output,{recursive:true});
function same(a,b,location='result'){
 if(typeof a==='number'&&typeof b==='number'){
  if(!Number.isFinite(a)||!Number.isFinite(b)||Math.abs(a-b)>1e-9+1e-10*Math.max(Math.abs(a),Math.abs(b)))throw Error(`Numeric mismatch ${location}: ${a} != ${b}`);
 }else if(Array.isArray(a)&&Array.isArray(b)){if(a.length!==b.length)throw Error(`Length mismatch ${location}`);a.forEach((v,i)=>same(v,b[i],`${location}[${i}]`))}
 else if(a&&b&&typeof a==='object'&&typeof b==='object'){
  if(JSON.stringify(Object.keys(a).sort())!==JSON.stringify(Object.keys(b).sort()))throw Error(`Fields mismatch ${location}`);
  for(const key of Object.keys(a))same(a[key],b[key],`${location}.${key}`);
 }else if(a!==b)throw Error(`Value mismatch ${location}`);
}
const rows=[];
for(const entry of cases){
 const folder=path.join(evidence,entry.id),project=fs.readFileSync(path.join(folder,'project-input.json'),'utf8'),request=fs.readFileSync(path.join(folder,'request-dt15.json'),'utf8');
 const expected=JSON.parse(gunzipSync(fs.readFileSync(path.join(folder,'native-dt15.json.gz'))));
 const actual=JSON.parse(simulate_project(project,request));
 if(!actual.result||actual.diagnostics.some(d=>d.severity==='error')){fs.writeFileSync(path.join(output,entry.id+'-failure.json'),JSON.stringify(actual));throw Error(`Actual WASM failed: ${entry.id}`)}
 try{same(expected.result,actual.result)}catch(error){fs.writeFileSync(path.join(output,entry.id+'-failure.json'),JSON.stringify(actual));throw error}
 rows.push({id:entry.id,samples:actual.result.samples.length,fullNativeResultParity:true,independentFinalSupplyAirC:entry.independentFinalSupplyAirC,actualWasmFinalSupplyAirC:actual.result.samples.at(-1).supplyAirC});
 fs.writeFileSync(path.join(output,'matrix.json'),JSON.stringify(rows,null,2)+'\n');console.log(entry.id+': actual WASM full trace equals independently compared native trace');
}
fs.writeFileSync(path.join(output,'result.json'),JSON.stringify({cases:rows.length,allFullNativeTracesMatch:true,wasmSha256:hash(bytes),capabilities:JSON.parse(capabilities()),independentResultSha256:hash(fs.readFileSync(path.join(evidence,'result.json'))),independentManifestSha256:hash(fs.readFileSync(path.join(evidence,'manifest.json'))),adapterSha256:hash(fs.readFileSync(new URL(import.meta.url))),scope:'Actual browser module replays every independently executed reference case. Reported native/continuous transient differences remain limits; no exact Modelica trajectory or installed calibration claim.'},null,2)+'\n');
