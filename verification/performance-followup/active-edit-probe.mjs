import {chromium} from '../../web/node_modules/playwright/index.mjs';
import fs from 'node:fs';
import assert from 'node:assert/strict';
const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1440,height:900}}),errors=[];
page.on('pageerror',e=>errors.push(e.message));
await page.addInitScript(()=>{
 const Base=window.Worker;window.__jobs=[];window.__identities=new Set();window.__terminations=[];let sequence=0;
 window.Worker=class extends Base{
  constructor(...args){super(...args);this.index=++sequence;this.requests=new Map();this.addEventListener('message',e=>{if(e.data.identity)window.__identities.add(e.data.identity.wasmSha256);const j=this.requests.get(e.data.id);if(j&&!('progress' in e.data)){j.end=performance.now();j.presentationOnly=e.data.value?.presentationOnly;j.error=e.data.error??null}})}
  postMessage(value,...args){if(value.operation){const j={operation:value.operation,worker:this.index,start:performance.now()};this.requests.set(value.id,j);window.__jobs.push(j)}super.postMessage(value,...args)}
  terminate(){window.__terminations.push({worker:this.index,time:performance.now()});super.terminate()}
 };
});
await page.goto('http://127.0.0.1:4191/#workspace/example/guideline36-two-zone?layer=hmi');
await page.waitForFunction(()=>window.__jobs.some(j=>j.operation==='simulate_from_graph'&&!j.end),{},{timeout:180000});
const running=await page.evaluate(()=>window.__jobs.find(j=>j.operation==='simulate_from_graph'&&!j.end));
const filter=page.locator('.native-node[data-target="filter"]');await filter.focus();await filter.press('Enter');
const inspector=page.getByRole('complementary',{name:'Selection inspector'}),x=inspector.getByRole('spinbutton',{name:'Layout X',exact:true});
const old=Number(await x.inputValue()),index=await page.evaluate(()=>window.__jobs.length);
const editDuringRun=await page.evaluate(()=>window.__jobs.some(j=>j.operation==='simulate_from_graph'&&!j.end));assert.ok(editDuringRun,'fixture must still be executing when the edit is submitted');
await x.fill(String(old+24));await x.press('Tab');
await page.waitForFunction(i=>window.__jobs.slice(i).some(j=>j.operation==='editor_operation'&&j.end),index,{timeout:180000});
await page.waitForFunction(()=>window.__jobs.some(j=>j.operation==='simulate_from_graph'&&j.end)&&window.__jobs.some(j=>j.operation==='evaluate_apar_from_graph'&&j.end),{},{timeout:180000});
const geometry=await page.evaluate(()=>({jobs:window.__jobs,terminations:window.__terminations,identities:[...window.__identities]}));
assert.equal(geometry.jobs.filter(j=>j.operation==='simulate_from_graph').length,1);
assert.ok(geometry.jobs.slice(index).some(j=>j.presentationOnly===true));
assert.ok(!geometry.terminations.some(t=>t.worker===running.worker),'active physics survived a geometry edit');
// A semantic rename still invalidates execution and automatically starts a fresh run.
await filter.focus();await filter.press('Enter');
const name=inspector.getByRole('textbox',{name:'Name',exact:true});
const beforeName=await name.inputValue(),semanticIndex=await page.evaluate(()=>window.__jobs.length);
await name.fill(beforeName+' reviewed');await name.press('Tab');
await page.waitForFunction(i=>window.__jobs.slice(i).some(j=>j.operation==='simulate_from_graph'&&j.end),semanticIndex,{timeout:180000});
const semantic=await page.evaluate(i=>window.__jobs.slice(i),semanticIndex);
assert.ok(semantic.some(j=>j.operation==='editor_operation'&&j.presentationOnly===false));
assert.equal(semantic.filter(j=>j.operation==='simulate_from_graph').length,1);
assert.deepEqual(errors,[]);
await page.screenshot({path:new URL('active-edit.png',import.meta.url).pathname});
fs.writeFileSync(new URL('active-edit.json',import.meta.url),JSON.stringify({running,editDuringRun,geometry,semantic,errors,activePhysicsPreserved:true,semanticRunRestarted:true},null,2)+'\n');
await browser.close();console.log('Active physics preserved through layout edit; semantic edit starts a fresh run.');
