// Real served-browser regression. Start a local Vite preview, then run node scripts/verify-native-canvas.mjs.
import { chromium } from '../web/node_modules/@playwright/test/index.mjs';
import {execFileSync} from 'node:child_process';
import {readFile,writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import init,{capabilities} from '../web/pkg/s223_wasm.js';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
const root=fileURLToPath(new URL('..',import.meta.url)).replace(/\/$/,'');
const baseURL=process.env.S223_PREVIEW_URL||'http://127.0.0.1:5173/';
const old=JSON.parse(execFileSync('git',['show','bdd0a6f:examples/single-duct-vav.json'],{cwd:root,encoding:'utf8'}));
old.equipment.find(node=>node.id==='valve').layout={x:512.375,y:413.25};
old.equipment.find(node=>node.id==='zone-air-space').layout.x=1630;
const bytes=await readFile(root+'/web/pkg/s223_wasm_bg.wasm');await init({module_or_path:bytes});const parsedCapabilities=JSON.parse(capabilities());const wasmSha256=createHash('sha256').update(bytes).digest('hex');
const browser=await chromium.launch();
const results=[];
try{
 const page=await browser.newPage({viewport:{width:1920,height:1100}});const errors=[];page.on('pageerror',e=>errors.push(String(e)));
 await page.addInitScript(value=>localStorage.setItem('ace-s223-project-v1',JSON.stringify(value)),old);
 await page.goto(new URL('#editor',baseURL).href);await page.locator('.native-node').first().waitFor({timeout:60000});
 await page.locator('.native-editor-status').filter({hasText:'Editor ready'}).waitFor();
 const restored=await page.evaluate(()=>JSON.parse(localStorage.getItem('ace-s223-project-v1')));
 for(const id of ['c6','c7','c8','c11'])assert.equal(restored.connections.find(edge=>edge.id===id).route.length,0,id+' legacy route cleared');
 assert.deepEqual(restored.equipment.map(node=>[node.id,node.layout]),old.equipment.map(node=>[node.id,node.layout]).sort((a,b)=>a[0].localeCompare(b[0])));
 async function geometry(){return page.evaluate(()=>{
  const frame=[...document.querySelectorAll('.native-frame')].find(group=>group.querySelector('[aria-label="AirHandlingUnit AHU"]'));
  const rect=frame.querySelector('.native-frame-hit');const bounds=Object.fromEntries(['x','y','width','height'].map(name=>[name,Number(rect.getAttribute(name))]));
  const ports=[...frame.querySelectorAll('.native-frame-port')].map(group=>{const circle=group.querySelector('circle');return {id:group.dataset.endpointPort,x:Number(circle.getAttribute('cx')),y:Number(circle.getAttribute('cy'))}});
  const lines=[...document.querySelectorAll('.native-connection')].map(group=>({id:group.dataset.target,blocked:group.classList.contains('blocked'),points:group.querySelector('.native-connection-path').getAttribute('points').trim().split(/\s+/).map(pair=>pair.split(',').map(Number))}));
  const circles=[...document.querySelectorAll('.native-port,.native-frame-port')].map(group=>{const circle=group.querySelector('circle'),point=new DOMPoint(Number(circle.getAttribute('cx')),Number(circle.getAttribute('cy'))).matrixTransform(circle.getScreenCTM());return {equipment:group.dataset.endpointEquipment,port:group.dataset.endpointPort,x:point.x,y:point.y}});
  const screenEndpoints=[...document.querySelectorAll('.native-connection')].flatMap(group=>{const poly=group.querySelector('.native-connection-path'),points=poly.getAttribute('points').trim().split(/\s+/).map(pair=>pair.split(',').map(Number));return ['from','to'].map((end,index)=>{const point=points.at(index===0?0:-1),screen=new DOMPoint(point[0],point[1]).matrixTransform(poly.getScreenCTM());return {id:group.dataset.target,end,equipment:group.dataset[end+'Equipment'],port:group.dataset[end+'Port'],x:screen.x,y:screen.y}})});
  return {bounds,ports,lines,circles,screenEndpoints,routeErrorCount:Number(document.querySelector('.native-canvas').dataset.routeErrorCount)};
 });}
 function check(g){
  assert.equal(g.routeErrorCount,0,'native route diagnostics');
  for(const port of g.ports){if(port.id.includes('water')){assert.ok(Math.abs(port.y-g.bounds.y-g.bounds.height)<1e-8,'water border '+port.id);assert.ok(port.x>=g.bounds.x&&port.x<=g.bounds.x+g.bounds.width)}else{assert.ok(Math.abs(port.x-g.bounds.x)<1e-8||Math.abs(port.x-g.bounds.x-g.bounds.width)<1e-8,'air border '+port.id)}}
  for(const end of g.screenEndpoints)assert.ok(g.circles.some(circle=>circle.equipment===end.equipment&&circle.port===end.port&&Math.hypot(circle.x-end.x,circle.y-end.y)<.1),end.id+' '+end.end+' screen attachment');
  for(const line of g.lines){assert.equal(line.blocked,false,line.id+' routed');assert.ok(line.points.length>=2,line.id+' visible');for(let i=1;i<line.points.length;i++)assert.ok(line.points[i-1][0]===line.points[i][0]||line.points[i-1][1]===line.points[i][1],line.id+' orthogonal')}
  for(const [edge,port,end]of[['c6','chilled-water-in',-1],['c8','chilled-water-out',0],['c5','supply-air-out',0],['c11','return-air-in',-1]]){const p=g.ports.find(p=>p.id===port),line=g.lines.find(line=>line.id===edge),point=line.points.at(end);assert.ok(Math.hypot(point[0]-p.x,point[1]-p.y)<1e-8,edge+' exact anchor')}
 }
 const initialGeometry=await geometry();check(initialGeometry);
 for(const transforms of [45,100,180]){
  await page.getByRole('spinbutton',{name:'Zoom percent',exact:true}).fill(String(transforms));
  await page.getByRole('spinbutton',{name:'Zoom percent',exact:true}).press('Tab');
  if(transforms!==45){await page.getByRole('button',{name:'Pan left',exact:true}).click();await page.getByRole('button',{name:'Pan up',exact:true}).click()}
  const node=page.locator('.native-node[data-target="valve"]');const box=await node.locator('.symbol-body').boundingBox();const matrix=await page.locator('.native-world').evaluate(group=>{const m=group.getScreenCTM();return {a:m.a,b:m.b,c:m.c,d:m.d}});const dx=matrix.a*40.125+matrix.c*20.25,dy=matrix.b*40.125+matrix.d*20.25;const before=await page.evaluate(()=>JSON.parse(localStorage.getItem('ace-s223-project-v1')).equipment.find(node=>node.id==='valve').layout);
  await page.mouse.move(box.x+box.width*.5,box.y+box.height*.22);await page.mouse.down();await page.mouse.move(box.x+box.width*.5+dx,box.y+box.height*.22+dy,{steps:7});await page.mouse.up();
  await page.waitForFunction(before=>{const node=JSON.parse(localStorage.getItem('ace-s223-project-v1')).equipment.find(node=>node.id==='valve');return node.layout.x!==before.x},before);
  await page.locator('.native-editor-status').filter({hasText:'Editor ready'}).waitFor();check(await geometry());
  const checked=await geometry();results.push({zoomPercent:transforms,routeCount:checked.lines.length,emptyRouteIds:checked.lines.filter(line=>line.points.length<2).map(line=>line.id),routeErrorCount:checked.routeErrorCount,noRouteImpossible:checked.routeErrorCount===0,checkedEndpointCount:checked.screenEndpoints.length,allBordersAttached:true,allPhysicalEndpointsAttached:true,allSegmentsOrthogonal:true,frameBounds:checked.bounds,portPositions:checked.ports,pose:await page.evaluate(()=>JSON.parse(localStorage.getItem('ace-s223-project-v1')).equipment.find(node=>node.id==='valve').layout)});
 }

 const beforeWidth=await geometry();const fan=page.locator('.native-node[data-target="fan"]');const fanBox=await fan.locator('.symbol-body').boundingBox();const fanPose=await page.evaluate(()=>JSON.parse(localStorage.getItem('ace-s223-project-v1')).equipment.find(node=>node.id==='fan').layout);const fanMatrix=await page.locator('.native-world').evaluate(group=>{const m=group.getScreenCTM();return {a:m.a,b:m.b}});
 await page.mouse.move(fanBox.x+fanBox.width*.5,fanBox.y+fanBox.height*.22);await page.mouse.down();await page.mouse.move(fanBox.x+fanBox.width*.5+fanMatrix.a*25.375,fanBox.y+fanBox.height*.22+fanMatrix.b*25.375,{steps:7});await page.mouse.up();await page.waitForFunction(x=>JSON.parse(localStorage.getItem('ace-s223-project-v1')).equipment.find(node=>node.id==='fan').layout.x!==x,fanPose.x);const afterWidth=await geometry();check(afterWidth);assert.ok(afterWidth.bounds.width>beforeWidth.bounds.width);
 const widthResize={before:beforeWidth.bounds,after:afterWidth.bounds,routeCount:afterWidth.lines.length,checkedEndpointCount:afterWidth.screenEndpoints.length,routeErrorCount:afterWidth.routeErrorCount,allBordersAttached:true,allEndpointsAttached:true};
 await page.getByRole('button',{name:'Undo',exact:true}).click();await page.waitForFunction(x=>{const transform=document.querySelector('.native-node[data-target="fan"]').getAttribute('transform');return Number(transform.match(/translate\(([^ ]+)/)[1])===x},fanPose.x);check(await geometry());
 await page.getByRole('button',{name:'Redo',exact:true}).click();await page.waitForFunction(x=>{const transform=document.querySelector('.native-node[data-target="fan"]').getAttribute('transform');return Number(transform.match(/translate\(([^ ]+)/)[1])!==x},fanPose.x);check(await geometry());
 await page.locator('.canvas-panel').screenshot({path:root+'/verification/b-native-saved-session-routes.png'});
 const proof={url:page.url(),wasmSha256,parsedProtocol:{schema:parsedCapabilities.schema,workerProtocolRevision:parsedCapabilities.workerProtocolRevision,projectContractFingerprint:parsedCapabilities.projectContractFingerprint},initialRouteCount:initialGeometry.lines.length,initialRouteErrorCount:initialGeometry.routeErrorCount,legacyRoutesCleared:['c6','c7','c8','c11'],preservedSavedPoses:true,dragCases:results,widthResize,undoRedoPreservedAttachments:true,pageErrors:errors};await writeFile(root+'/verification/b-native-saved-session-proof.json',JSON.stringify(proof,null,2)+'\n');console.log(proof);
}finally{await browser.close()}
