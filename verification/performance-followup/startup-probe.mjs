import {chromium} from '../../web/node_modules/playwright/index.mjs';
import fs from 'node:fs';
import os from 'node:os';
const [port='4191',name='candidate-1']=process.argv.slice(2);
const loadBefore=os.loadavg();const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1440,height:900}});
await page.addInitScript(()=>{
 const Base=window.Worker;window.__jobs=[];window.__milestones={};window.__identities=[];
 window.Worker=class extends Base{constructor(...args){super(...args);this.jobs=new Map();this.addEventListener('message',event=>{const job=this.jobs.get(event.data.id);if(job&&!('progress' in event.data)){job.end=performance.now();job.duration=job.end-job.start;job.error=event.data.error??null;if(event.data.identity)window.__identities.push(event.data.identity.wasmSha256);if(job.operation==='editor_operation')job.presentationOnly=event.data.value?.presentationOnly;if(job.operation.startsWith('simulate_'))window.__physicalResult=JSON.stringify(event.data.value)}})}postMessage(value,...args){if(value.operation){const job={operation:value.operation,layer:value.operation==='generate_workspace_layer'?value.args[1]:null,start:performance.now()};this.jobs.set(value.id,job);window.__jobs.push(job)}super.postMessage(value,...args)}};
 new MutationObserver(()=>{for(const [key,selector] of Object.entries({model:'.native-editor-status',hmi:'.graphics-panel .generated-svg svg',reading:'.spatial-reading[data-quality="good"]'})){const node=document.querySelector(selector);if(node&&!window.__milestones[key]&&(key!=='model'||node.textContent==='Editor ready'))window.__milestones[key]=performance.now()}if(!window.__milestones.checks&&document.querySelector('.canvas-status')?.textContent?.includes('Compiler ready'))window.__milestones.checks=performance.now()}).observe(document,{subtree:true,childList:true,characterData:true});
});
const errors=[],transfers=[];page.on('pageerror',e=>errors.push(e.message));page.on('response',r=>{if(r.url().includes('.wasm'))transfers.push({url:r.url(),status:r.status(),encoding:r.headers()['content-encoding']??'none',length:r.headers()['content-length']})});
await page.goto(`http://127.0.0.1:${port}/#workspace/example/guideline36-two-zone?layer=hmi`);
await page.waitForFunction(()=>document.querySelector('.spatial-reading[data-quality="good"]'),{},{timeout:180000});
const result=await page.evaluate(()=>({milestones:window.__milestones,operations:[...window.__jobs],wasmIdentities:[...new Set(window.__identities)],bounds:[...document.querySelectorAll('.native-canvas,.generated-svg')].map(n=>({class:n.className,height:n.getBoundingClientRect().height,width:n.getBoundingClientRect().width}))}));
if(process.argv.includes('--edit')){
 await page.waitForFunction(()=>window.__jobs.some(j=>j.operation==='simulate_from_graph'&&j.end),{},{timeout:180000});
 const filter=page.locator('.native-node[data-target="filter"]');await filter.focus();await filter.press('Enter');
 const x=page.getByRole('complementary',{name:'Selection inspector'}).getByRole('spinbutton',{name:'Layout X',exact:true});
 const value=Number(await x.inputValue());const index=await page.evaluate(()=>window.__jobs.length);const started=await page.evaluate(()=>performance.now());
 await x.fill(String(value+24));await x.press('Tab');
 if(Number(port)===4191){
  await page.waitForFunction(i=>window.__jobs.slice(i).some(j=>j.operation==='generate_workspace_layer'&&j.end)&&window.__jobs.slice(i).some(j=>j.operation==='editor_operation'&&j.end),index,{timeout:180000});
  await page.waitForFunction(()=>document.querySelector('.native-editor-status')?.textContent==='Editor ready');
  result.layoutEdit=await page.evaluate(({index,started})=>({elapsedMs:performance.now()-started,operations:window.__jobs.slice(index),physicalRuns:window.__jobs.slice(index).filter(j=>j.operation==='simulate_from_graph').length}),{index,started});
  if(result.layoutEdit.physicalRuns!==0||!result.layoutEdit.operations.some(j=>j.presentationOnly===true))throw Error('Geometry reuse failed');
  for(const action of ['Undo','Redo']){
   const before=await page.evaluate(()=>({index:window.__jobs.length,physical:window.__physicalResult}));
   const tools=page.locator('.project-tools');if(!await tools.evaluate(n=>n.open))await tools.locator(':scope>summary').click();
   await page.getByRole('button',{name:action,exact:true}).click();await tools.locator(':scope>summary').click();
   await page.waitForFunction(i=>window.__jobs.slice(i).some(j=>j.operation==='generate_workspace_layer'&&j.end),before.index,{timeout:180000});
   const evidence=await page.evaluate(i=>({operations:window.__jobs.slice(i),physical:window.__physicalResult}),before.index);
   if(evidence.operations.some(j=>j.operation.startsWith('simulate_'))||evidence.physical!==before.physical)throw Error(action+' changed physics');
   result[action.toLowerCase()]={operations:evidence.operations,physicalResultUnchanged:true};
  }
 }else{
  await page.waitForFunction(i=>window.__jobs.slice(i).some(j=>j.operation==='simulate_from_graph'&&j.end),index,{timeout:180000});
  result.layoutEdit=await page.evaluate(({index,started})=>({elapsedMs:performance.now()-started,operations:window.__jobs.slice(index),physicalRuns:window.__jobs.slice(index).filter(j=>j.operation==='simulate_from_graph').length}),{index,started});
 }
} 
await page.screenshot({path:new URL(`${name}.png`,import.meta.url).pathname,fullPage:false});
fs.writeFileSync(new URL(`${name}.json`,import.meta.url),JSON.stringify({...result,port,errors,transfers,host:{loadBefore,loadAfter:os.loadavg(),cpuCount:os.cpus().length}},null,2)+'\n');await browser.close();console.log(JSON.stringify({name,milestones:result.milestones,errors,identity:result.wasmIdentities}));
