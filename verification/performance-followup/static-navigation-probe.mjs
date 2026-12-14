import {chromium} from '../../web/node_modules/playwright/index.mjs';
import fs from 'node:fs';
import assert from 'node:assert/strict';
const browser=await chromium.launch(),page=await browser.newPage({viewport:{width:1440,height:900}}),errors=[];
page.on('pageerror',e=>errors.push(e.message));
await page.addInitScript(()=>{const Base=window.Worker;window.__jobs=[];window.__identities=new Set();window.Worker=class extends Base{constructor(...args){super(...args);this.requests=new Map();this.addEventListener('message',e=>{if(e.data.identity)window.__identities.add(e.data.identity.wasmSha256);const j=this.requests.get(e.data.id);if(j&&!('progress' in e.data)){j.end=performance.now();if(j.operation.startsWith('generate_workspace'))window.__layers=e.data.value.layers}})}postMessage(v,...args){if(v.operation){const j={operation:v.operation,layer:v.args?.[1],start:performance.now()};this.requests.set(v.id,j);window.__jobs.push(j)}super.postMessage(v,...args)}}});
await page.goto('http://127.0.0.1:4191/#workspace/example/apar-instrumented-ahu?layer=rdf');
await page.waitForFunction(()=>window.__layers?.find(l=>l.id==='rdf'&&!l.pending),{},{timeout:180000});
const rdf=await page.evaluate(()=>({jobs:[...window.__jobs],layers:window.__layers,identities:[...window.__identities]}));
assert.equal(rdf.jobs.filter(j=>j.operation.startsWith('simulate_')).length,0);
assert.ok(rdf.layers.filter(l=>l.id!=='rdf').every(l=>l.pending));
await page.getByRole('tab',{name:/^Brick/}).click();
await page.waitForFunction(()=>window.__layers?.find(l=>l.id==='brick'&&!l.pending),{},{timeout:180000});
const brick=await page.evaluate(()=>({jobs:[...window.__jobs],layers:window.__layers,identities:[...window.__identities]}));assert.equal(brick.jobs.filter(j=>j.operation.startsWith('simulate_')).length,0);
// The control consumer is still pending; deletion must evaluate it before warning.
// Use the exact sensor equipment ID from the authored fixture rather than labels.
const doc=JSON.parse(fs.readFileSync(new URL('../../examples/apar-instrumented-ahu.json',import.meta.url),'utf8'));
const target=doc.sensors.find(s=>s.observes==='supply-temp').equipment;
const sensor=page.locator(`.native-node[data-target="${target}"]`);await sensor.focus();await sensor.press('Enter');
await page.getByRole('complementary',{name:'Selection inspector'}).getByRole('button',{name:'Delete',exact:true}).click();
const dialog=page.getByRole('dialog',{name:'Delete model element'});await dialog.waitFor({timeout:180000});
await page.waitForFunction(()=>!document.querySelector('[role=dialog] button:disabled'));
assert.match(await dialog.innerText(),/Control/);assert.match(await dialog.innerText(),/Analytics/);
const deletion=await page.evaluate(()=>({jobs:window.__jobs,layers:window.__layers,identities:[...window.__identities]}));assert.ok(deletion.jobs.some(j=>j.operation==='generate_workspace_layers'&&j.end));
assert.ok(deletion.layers.every(l=>!l.pending));assert.deepEqual(errors,[]);
await page.screenshot({path:new URL('static-navigation.png',import.meta.url).pathname});
fs.writeFileSync(new URL('static-navigation.json',import.meta.url),JSON.stringify({rdf,brick,deletion,errors,staticViewsAvoidPhysics:true,fullDeletionImpact:true},null,2)+'\n');
await browser.close();console.log('RDF/Brick defer physics; deletion checks full affected-layer lineage.');
