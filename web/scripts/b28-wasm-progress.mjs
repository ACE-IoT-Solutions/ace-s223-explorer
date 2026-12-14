import init,* as engine from '../pkg/s223_wasm.js';
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
const moduleBytes=fs.readFileSync(new URL('../pkg/s223_wasm_bg.wasm',import.meta.url));await init({module_or_path:moduleBytes});
const document=fs.readFileSync(new URL('../../examples/guideline36-two-zone.json',import.meta.url),'utf8');
const request=JSON.parse(fs.readFileSync(new URL('../../examples/guideline36-two-zone-plant-request.json',import.meta.url),'utf8'));request.durationSeconds=600;
const compiled=JSON.parse(engine.compile_project(document));assert.ok(compiled.dataset,JSON.stringify(compiled.diagnostics));
let completed=false;const samples=[];globalThis.__s223NativeProgress=payload=>{assert.equal(completed,false);samples.push(JSON.parse(payload))};
const start=performance.now();const result=JSON.parse(engine.simulate_from_graph(compiled.dataset,JSON.stringify(request)));completed=true;delete globalThis.__s223NativeProgress;
assert.ok(result.result,JSON.stringify(result.diagnostics));assert.ok(samples.length>1);assert.ok(samples.length<=66);
for(const sample of samples){const terminal=result.result.samples.find(item=>item.timeSeconds===sample.timeSeconds);assert.deepEqual(sample,terminal);assert.ok(Object.keys(sample.propertyValues).every(iri=>iri.startsWith('urn:')||iri.startsWith('http')))}
assert.ok(samples.some(sample=>sample.timeSeconds>0&&sample.timeSeconds<request.durationSeconds));
const receipt={wasmSha256:createHash('sha256').update(moduleBytes).digest('hex'),durationSeconds:request.durationSeconds,elapsedMs:performance.now()-start,progressCount:samples.length,finalSampleCount:result.result.samples.length,firstTime:samples[0].timeSeconds,lastTime:samples.at(-1).timeSeconds,progressMatchesFinalSamples:true,allCallbacksBeforeFinalReturn:true,firstPropertyIds:Object.keys(samples[0].propertyValues).slice(0,8)};
fs.writeFileSync(new URL('../../verification/sixth-pass/web/actual-wasm-progress.json',import.meta.url),JSON.stringify(receipt,null,2)+'\n');console.log(JSON.stringify(receipt,null,2));
