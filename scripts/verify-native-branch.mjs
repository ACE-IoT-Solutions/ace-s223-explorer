// Real saved-session regression against the served local portal. Never posts quiz data.
import { chromium } from '../web/node_modules/@playwright/test/index.mjs';
import {execFileSync} from 'node:child_process';
import {readFile,writeFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
const root=fileURLToPath(new URL('..',import.meta.url)).replace(/\/$/,'');
const old=JSON.parse(execFileSync('git',['show','bdd0a6f:examples/branched-air-water.json'],{cwd:root,encoding:'utf8'}));
const browser=await chromium.launch();
try {
 const page=await browser.newPage({viewport:{width:1920,height:1100}}),errors=[];
 page.on('pageerror',error=>errors.push(String(error)));
 await page.addInitScript(value=>localStorage.setItem('ace-s223-project-v1',JSON.stringify(value)),old);
 await page.goto(new URL('#editor',process.env.S223_PREVIEW_URL||'http://127.0.0.1:5173/').href);
 await page.locator('.native-editor-status').filter({hasText:'Editor ready'}).waitFor({timeout:60000});
 const saved=await page.evaluate(()=>JSON.parse(localStorage.getItem('ace-s223-project-v1')));
 const cleared=old.connections.filter(edge=>edge.route?.length).map(edge=>edge.id);
 for(const id of cleared)assert.deepEqual(saved.connections.find(edge=>edge.id===id).route,[]);
 assert.deepEqual(saved.equipment.map(node=>[node.id,node.layout]),old.equipment.map(node=>[node.id,node.layout]).sort((a,b)=>a[0].localeCompare(b[0])));
 const geometry=await page.evaluate(()=>{
  const svg=document.querySelector('.native-canvas');
  const circles=[...svg.querySelectorAll('.native-port,.native-frame-port')].map(group=>{const circle=group.querySelector('circle');const point=new DOMPoint(Number(circle.getAttribute('cx')),Number(circle.getAttribute('cy'))).matrixTransform(circle.getScreenCTM());return {equipment:group.dataset.endpointEquipment,port:group.dataset.endpointPort,x:point.x,y:point.y}});
  const lines=[...svg.querySelectorAll('.native-connection')].map(group=>{const poly=group.querySelector('.native-connection-path');const points=poly.getAttribute('points').trim().split(/\s+/).map(pair=>pair.split(',').map(Number));return {id:group.dataset.target,blocked:group.classList.contains('blocked'),points,endpoints:['from','to'].map((end,index)=>{const point=points.at(index===0?0:-1),screen=new DOMPoint(point[0],point[1]).matrixTransform(poly.getScreenCTM());return {equipment:group.dataset[end+'Equipment'],port:group.dataset[end+'Port'],x:screen.x,y:screen.y}})}});
  return {circles,lines,routeErrorCount:Number(svg.dataset.routeErrorCount)};
 });
 assert.equal(geometry.lines.length,old.connections.length);
 assert.equal(geometry.routeErrorCount,0);
 for(const line of geometry.lines){assert.ok(line.points.length>=2);assert.equal(line.blocked,false);for(let i=1;i<line.points.length;i++)assert.ok(line.points[i-1][0]===line.points[i][0]||line.points[i-1][1]===line.points[i][1]);for(const end of line.endpoints)assert.ok(geometry.circles.some(point=>point.equipment===end.equipment&&point.port===end.port&&Math.hypot(point.x-end.x,point.y-end.y)<.1),line.id+' endpoint')}
 await page.locator('.canvas-panel').screenshot({path:root+'/verification/b-native-branch-saved-session.png'});
 // A genuinely edited waypoint must survive normalization, even when its IDs match a demo.
 const custom=structuredClone(old);const customEdge=custom.connections.find(edge=>edge.route?.length);customEdge.route[0].x+=.125;
 const customPage=await browser.newPage();customPage.on('pageerror',error=>errors.push(String(error)));
 await customPage.addInitScript(value=>localStorage.setItem('ace-s223-project-v1',JSON.stringify(value)),custom);
 await customPage.goto(page.url());await customPage.locator('.native-editor-status').filter({hasText:'Editor ready'}).waitFor({timeout:60000});
 const preserved=await customPage.evaluate(id=>JSON.parse(localStorage.getItem('ace-s223-project-v1')).connections.find(edge=>edge.id===id).route,customEdge.id);
 assert.deepEqual(preserved,customEdge.route);assert.deepEqual(errors,[]);
 const proof={url:page.url(),wasmSha256:createHash('sha256').update(await readFile(root+'/web/pkg/s223_wasm_bg.wasm')).digest('hex'),legacyRoutesCleared:cleared,preservedSavedPoses:true,routeCount:geometry.lines.length,emptyRouteIds:geometry.lines.filter(line=>line.points.length<2).map(line=>line.id),routeErrorCount:geometry.routeErrorCount,noRouteImpossible:true,allSegmentsOrthogonal:true,checkedEndpointCount:geometry.lines.length*2,allEndpointsAttached:true,customWaypointPreserved:{id:customEdge.id,route:preserved},pageErrors:errors};
 await writeFile(root+'/verification/b-native-branch-saved-session-proof.json',JSON.stringify(proof,null,2)+'\n');console.log(proof);
}finally{await browser.close()}
