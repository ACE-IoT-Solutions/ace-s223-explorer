import {chromium} from '../../web/node_modules/playwright/index.mjs';
import fs from 'node:fs';
const name=process.argv[2]??'worker-before';const mutate=process.argv.includes('--mutate');
const browser=await chromium.launch();const page=await browser.newPage();
await page.addInitScript(()=>{const Base=window.Worker;window.__workers=[];window.__identities=new Set();window.Worker=class extends Base{constructor(...args){super(...args);window.__workers.push(this);this.addEventListener("message",e=>{if(e.data.identity)window.__identities.add(e.data.identity.wasmSha256)})}terminate(){this.__terminated=true;super.terminate()}}});
await page.route('**/performance-probe',route=>route.fulfill({contentType:'text/html',body:'<!doctype html><title>Isolated worker performance probe</title>'}));
await page.goto('http://127.0.0.1:4186/performance-probe');
const result=await page.evaluate(async mutate=>{
 const api=await import('/src/lib/wasm.ts');
 const dataset=await(await fetch('/@fs/Users/acedrew/aceiot-projects/ace-s223-explorer/verification/performance-review/dataset-input.trig')).text();
 const request=await(await fetch('/@fs/Users/acedrew/aceiot-projects/ace-s223-explorer/examples/guideline36-two-zone-plant-request.json')).json();request.durationSeconds=600;
 const runs=[];let previous;
 for(let i=0;i<2;i++){
  api.stopSimulationWorker();const samples=[];const started=performance.now();
  const value=await api.simulateGraph(dataset,request,s=>samples.push(s));
  if(!value.result)throw Error(JSON.stringify(value.diagnostics));
  const elapsedMs=performance.now()-started;
  if(previous&&JSON.stringify(previous)!==JSON.stringify(value.result))throw Error('Repeated numerical results differ');
  if(!samples.every(s=>JSON.stringify(s)===JSON.stringify(value.result.samples.find(v=>v.timeSeconds===s.timeSeconds))))throw Error('Progress diverged');
  previous=value.result;runs.push({elapsedMs,samples:samples.length,finalSamples:value.result.samples.length,workers:window.__workers.length});
 }
 let inputIsolation=null;
 if(mutate){
  const changed={...request,outdoorAirC:request.outdoorAirC+5};api.stopSimulationWorker();
  const different=await api.simulateGraph(dataset,changed);
  if(!different.result||JSON.stringify(different.result)===JSON.stringify(previous))throw Error('Changed boundary did not affect result');
  api.stopSimulationWorker();const restored=await api.simulateGraph(dataset,request);
  if(JSON.stringify(restored.result)!==JSON.stringify(previous))throw Error('Retained worker leaked state between runs');
  inputIsolation={differentBoundaryChangesResult:true,restoredRequestReproducesOriginal:true};
 }
 return {runs,inputIsolation,identicalNumericalResults:true,progressMatchesFinal:true,wasmIdentities:[...window.__identities],workersCreated:window.__workers.length,workersTerminated:window.__workers.filter(w=>w.__terminated).length};
},mutate);
fs.writeFileSync(new URL(`${name}.json`,import.meta.url),JSON.stringify(result,null,2)+'\n');console.log(JSON.stringify(result,null,2));await browser.close();
