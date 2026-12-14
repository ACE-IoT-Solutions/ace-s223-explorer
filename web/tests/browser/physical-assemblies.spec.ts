import {expect,test,type Page} from '@playwright/test';
import type {ProjectDocument} from '../../../contracts/generated';
import {assertNativeAttachments} from './native-geometry';
async function document(page:Page):Promise<ProjectDocument>{await page.getByRole('button',{name:'Project JSON',exact:true}).click();const value=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());await page.getByRole('button',{name:'Close dialog',exact:true}).click();return value}
async function ready(page:Page){await expect(page.locator('.native-editor-status')).toHaveText('Editor ready')}
async function load(page:Page){await page.goto('./#editor');await ready(page)}
async function importDocument(page:Page,value:ProjectDocument){await page.getByRole('button',{name:'Project JSON',exact:true}).click();await page.getByRole('textbox',{name:'Project JSON',exact:true}).fill(JSON.stringify(value));await page.getByRole('button',{name:'Import JSON',exact:true}).click();await expect(page.getByRole('dialog')).toHaveCount(0);await ready(page)}
function descendants(doc:ProjectDocument,root:string){const ids=new Set([root]);let count=0;while(count!==ids.size){count=ids.size;for(const item of doc.equipment)if(item.containedIn&&ids.has(item.containedIn))ids.add(item.id)}return ids}
const frame=(page:Page,id:string)=>page.locator(`.native-frame.frame-physicalAssembly[data-target="${id}"]`);
async function selectFrame(page:Page,id:string){await frame(page,id).locator('.native-frame-hit').focus();await frame(page,id).locator('.native-frame-hit').press('Enter');await ready(page)}
function translated(before:ProjectDocument,after:ProjectDocument,ids:Set<string>,delta:{x:number;y:number}){
 for(const item of before.equipment){const next=after.equipment.find(row=>row.id===item.id)!;expect(next.layout.x).toBeCloseTo(item.layout.x+(ids.has(item.id)?delta.x:0),4);expect(next.layout.y).toBeCloseTo(item.layout.y+(ids.has(item.id)?delta.y:0),4)}
 for(const connection of before.connections){const next=after.connections.find(row=>row.id===connection.id)!;expect(next.from).toEqual(connection.from);expect(next.to).toEqual(connection.to);const internal=ids.has(connection.from.equipment)&&ids.has(connection.to.equipment);expect(next.route??[]).toHaveLength((connection.route??[]).length);(connection.route??[]).forEach((point,index)=>{expect(next.route[index].x).toBeCloseTo(point.x+(internal?delta.x:0),8);expect(next.route[index].y).toBeCloseTo(point.y+(internal?delta.y:0),8)})}
}

test('default physical AHU and VAV frames retain exact ports, members, properties and control access',async({page})=>{
 await load(page);const doc=await document(page);await expect(frame(page,'ahu')).toBeVisible();await expect(frame(page,'vav')).toBeVisible();await expect(frame(page,'ahu')).toContainText('AirHandlingUnit');await expect(page.locator('.native-node[data-target="ahu"],.native-node[data-target="vav"]')).toHaveCount(0);
 for(const parent of ['ahu','vav']){const bounds=(await frame(page,parent).locator('.native-frame-hit').boundingBox())!;const members=doc.equipment.filter(item=>item.containedIn===parent);expect(members.length).toBeGreaterThan(0);for(const member of members){const box=(await page.locator(`.native-node[data-target="${member.id}"] .symbol-body`).boundingBox())!;expect(box.x).toBeGreaterThanOrEqual(bounds.x);expect(box.y).toBeGreaterThan(bounds.y);expect(box.x+box.width).toBeLessThanOrEqual(bounds.x+bounds.width);expect(box.y+box.height).toBeLessThanOrEqual(bounds.y+bounds.height)}}
 await selectFrame(page,'ahu');const inspector=page.getByRole('complementary',{name:'Selection inspector'});await expect(inspector).toContainText('AirHandlingUnit');await expect(inspector).toContainText('Supply air temperature setpoint');await expect(inspector).toContainText('AHU controller');await expect(frame(page,'ahu').locator('.native-frame-port')).toHaveCount(5);await assertNativeAttachments(page);
 const controller=doc.equipment.find(item=>item.id===doc.functionBlocks[0].equipment)!;expect(controller).toMatchObject({template:'controller',containedIn:'ahu'});
 await page.locator('.model-records button').filter({has:page.locator('strong').getByText(controller.name,{exact:true})}).click();await ready(page);await expect(inspector.locator('.related-records')).toContainText('cooling-loop');
 await page.getByRole('button',{name:'Control diagram',exact:true}).click();await expect(page.locator('.control-node[data-target="cooling-loop"] .control-block')).toBeVisible();await page.getByRole('button',{name:'System diagram',exact:true}).click();await assertNativeAttachments(page);
});

test('physical container drag moves descendants and internal authored routes once with one undo',async({page},info)=>{
 const measurements:unknown[]=[];const stamp=async(label:string)=>measurements.push(await page.evaluate(label=>{const svg=document.querySelector('.native-canvas-svg')!,r=svg.getBoundingClientRect(),m=(document.querySelector('.native-world') as SVGGraphicsElement).getScreenCTM()!;return{label,scrollY,top:r.top,height:r.height,matrix:[m.a,m.d,m.e,m.f],status:document.querySelector('.native-editor-status')?.textContent,save:document.querySelector('.save-state')?.textContent,header:document.querySelector('.topbar')?.getBoundingClientRect().height,toolbar:document.querySelector('.canvas-toolbar')?.getBoundingClientRect().height,blocked:document.querySelector('.blocked-routes')?.getBoundingClientRect().height??0}},label));
 await load(page);const doc=await document(page);const safeWaypoint=await page.locator('.native-connection[data-target="c3"] .native-connection-path').evaluate((line:SVGPolylineElement)=>{const points=[...line.points];let a=points[0],b=points[1];for(let i=1;i<points.length;i++)if(Math.hypot(points[i].x-points[i-1].x,points[i].y-points[i-1].y)>Math.hypot(b.x-a.x,b.y-a.y)){a=points[i-1];b=points[i]}return{x:(a.x+b.x)/2,y:(a.y+b.y)/2}});doc.connections.find(item=>item.id==='c3')!.route=[safeWaypoint];await importDocument(page,doc);await page.getByRole('spinbutton',{name:'Zoom percent',exact:true}).fill('180');await page.getByRole('spinbutton',{name:'Zoom percent',exact:true}).press('Enter');await page.getByRole('button',{name:'Pan left',exact:true}).click();
 for(let attempt=0;attempt<40;attempt++){const header=await frame(page,'ahu').locator('.native-frame-hit').evaluate(rect=>{const point=new DOMPoint(Number(rect.getAttribute('x'))+15,Number(rect.getAttribute('y'))+15).matrixTransform(rect.getScreenCTM()!);return{x:point.x,y:point.y}}),view=(await page.locator('.native-canvas-svg').boundingBox())!;const direction=header.x<view.x+20?'left':header.x>view.x+view.width-20?'right':header.y<view.y+20?'up':header.y>view.y+view.height-20?'down':null;if(!direction)break;await page.getByRole('button',{name:`Pan ${direction}`,exact:true}).click()}
 const before=await document(page),ids=descendants(before,'ahu');await page.locator('.native-canvas-svg').scrollIntoViewIfNeeded();await frame(page,'ahu').locator('.native-frame-hit').evaluate(rect=>{const p=new DOMPoint(Number(rect.getAttribute('x'))+15,Number(rect.getAttribute('y'))+15).matrixTransform(rect.getScreenCTM()!);window.scrollBy({top:p.y-innerHeight/2,behavior:'instant'})});await page.evaluate(()=>document.fonts.ready);const points=await frame(page,'ahu').locator('.native-frame-hit').evaluate(rect=>{const matrix=rect.getScreenCTM()!,x=Number(rect.getAttribute('x'))+15,y=Number(rect.getAttribute('y'))+15;const start=new DOMPoint(x,y).matrixTransform(matrix),end=new DOMPoint(x+20.375,y+10.125).matrixTransform(matrix);return{start:{x:start.x,y:start.y},end:{x:end.x,y:end.y}}});
 const hit=await page.evaluate(point=>!!document.elementFromPoint(point.x,point.y)?.closest('.native-frame-hit'),points.start);expect(hit).toBe(true);await page.mouse.move(points.start.x,points.start.y);await stamp('before down');await page.mouse.down();await stamp('after down');await page.mouse.move(points.end.x,points.end.y,{steps:8});await stamp('after move');await expect.poll(()=>page.locator('.native-node[data-target="coil"]').getAttribute('transform')).not.toBe(`translate(${before.equipment.find(e=>e.id==='coil')!.layout.x} ${before.equipment.find(e=>e.id==='coil')!.layout.y})`);await assertNativeAttachments(page);await page.mouse.up();await ready(page);
 const after=await document(page),coil=after.equipment.find(e=>e.id==='coil')!,old=before.equipment.find(e=>e.id==='coil')!;const delta={x:coil.layout.x-old.layout.x,y:coil.layout.y-old.layout.y};await stamp('after commit');await info.attach('drag-transform-measurements',{body:JSON.stringify({points,delta,measurements}),contentType:'application/json'});expect(delta.x).toBeCloseTo(20.375,2);expect(delta.y).toBeCloseTo(10.125,2);translated(before,after,ids,delta);await assertNativeAttachments(page);await page.getByRole('button',{name:'Undo',exact:true}).click();await expect.poll(()=>document(page)).toEqual(before);await assertNativeAttachments(page);
});

test('nested physical alias chooses outer AHU anchor for crossing edge and inner VAV anchor internally',async({page})=>{
 await load(page);const doc=await document(page),vav=doc.equipment.find(e=>e.id==='vav')!;vav.containedIn='ahu';vav.ports.find(p=>p.id==='air-out')!.mapsTo={equipment:'ahu',port:'supply-air-out'};doc.connections.find(c=>c.id==='c4')!.from={equipment:'vav',port:'air-out'};await importDocument(page,doc);await expect(frame(page,'vav')).toBeVisible();await assertNativeAttachments(page);
 const distances=await page.locator('.native-canvas-svg').evaluate(svg=>{const point=(element:SVGGraphicsElement,x:number,y:number)=>new DOMPoint(x,y).matrixTransform(element.getScreenCTM()!);const anchor=(owner:string)=>{const circle=svg.querySelector<SVGCircleElement>(`.native-frame[data-target="${owner}"] .native-frame-port[data-endpoint-port="${owner==='ahu'?'supply-air-out':'air-out'}"] circle`)!;return point(circle,circle.cx.baseVal.value,circle.cy.baseVal.value)};return['c10','c4'].map((id,index)=>{const path=svg.querySelector<SVGPolylineElement>(`.native-connection[data-target="${id}"] .native-connection-path`)!;const start=point(path,path.points[0].x,path.points[0].y),end=anchor(index===0?'ahu':'vav');return Math.hypot(start.x-end.x,start.y-end.y)})});expect(distances.every(distance=>distance<.1)).toBe(true);
});

test('physical membership, mapping and coordinate/keyboard edits preserve semantic records and atomic movement',async({page})=>{
 await load(page);await selectFrame(page,'ahu');const before=await document(page),ids=descendants(before,'ahu'),x=page.getByRole('spinbutton',{name:'Layout X',exact:true}),origin=Number(await x.inputValue());
 await frame(page,'ahu').locator('.native-frame-hit').focus();await frame(page,'ahu').locator('.native-frame-hit').press('ArrowRight');await ready(page);translated(before,await document(page),ids,{x:10,y:0});await page.getByRole('button',{name:'Undo',exact:true}).click();await expect.poll(()=>document(page)).toEqual(before);
 await x.fill(String(origin+40));await x.press('Enter');await ready(page);translated(before,await document(page),ids,{x:40,y:0});await page.getByRole('button',{name:'Undo',exact:true}).click();await expect.poll(()=>document(page)).toEqual(before);
 const members=page.getByRole('complementary',{name:'Selection inspector'}).locator('.native-field').filter({has:page.getByText('Contained components',{exact:true})});const valve=members.getByRole('button').filter({has:page.locator('strong').getByText('CHW valve (valve)',{exact:true})});await valve.click();await ready(page);const released=await document(page);expect(released.equipment.find(e=>e.id==='valve')!.containedIn).toBeFalsy();expect(released.equipment.find(e=>e.id==='valve')!.ports.find(p=>p.id==='water-in')!.mapsTo).toBeFalsy();await valve.click();await ready(page);
 const valvePort=page.locator('.native-port[data-endpoint-equipment="valve"][data-endpoint-port="water-in"]');await valvePort.focus();await valvePort.press('Enter');const mapping=page.getByRole('combobox',{name:'Maps to parent port',exact:true});await mapping.selectOption(JSON.stringify({equipment:'ahu',port:'chilled-water-in'}));await ready(page);const restored=await document(page);expect(restored.equipment.find(e=>e.id==='valve')!.containedIn).toBe('ahu');expect(restored.equipment.find(e=>e.id==='valve')!.ports.find(p=>p.id==='water-in')!.mapsTo).toEqual({equipment:'ahu',port:'chilled-water-in'});expect(restored.connections).toEqual(before.connections);expect(restored.properties).toEqual(before.properties);expect(restored.functionBlocks).toEqual(before.functionBlocks);await assertNativeAttachments(page);
});

test('operator telemetry keeps AHU measured and setpoint readings separate from engineering symbols',async({page})=>{
 await load(page);
 await page.getByRole('link',{name:'Generated',exact:true}).click();
 await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
 const owner='urn:pid:reference-vav:entity:ahu';
 const assembly=page.locator(`.generated-svg g.PhysicalAssembly[id="${owner}"]`);
 await page.getByRole('button',{name:'Engineering P&ID',exact:true}).click();
 await expect(assembly).toHaveAttribute('data-class-iri','http://data.ashrae.org/standard223#AirHandlingUnit');
 await expect(page.locator('.generated-svg .operator-card')).toHaveCount(0);
 await page.getByRole('button',{name:'Run simulation',exact:true}).click();
 await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('Simulation complete');
 await page.getByRole('button',{name:'Operator display',exact:true}).click();
 const card=page.locator(`.operator-card[data-owner-id="${owner}"]`);
 await expect(card.locator('.operator-reading')).toHaveCount(3);
 await expect(card.locator('.operator-reading[data-quality="good"]')).toHaveCount(3);
 await expect(card.locator(`.operator-reading[data-property-id="urn:pid:reference-vav:entity:supply-temp"][data-symbol-id="${owner}"]`)).toHaveCount(0);
 await expect(assembly).toHaveCount(0);
 const cardBox=(await card.boundingBox())!,boxes=[];
 for(const [id,symbol] of [['supply-temp','urn:pid:reference-vav:entity:sensor'],['supply-temp-setpoint',owner]]){
  const reading=card.locator(`.operator-reading[data-property-id="urn:pid:reference-vav:entity:${id}"][data-symbol-id="${symbol}"]`);
  const value=await page.locator(`.binding-list li[data-property-id="urn:pid:reference-vav:entity:${id}"][data-symbol-id="${symbol}"] .binding-reading>strong`).textContent();
  expect((await reading.textContent())!.replace(/\s+/g,'')).toContain(value!.replace(/\s+/g,''));
  const box=(await reading.boundingBox())!;
  expect(box.x).toBeGreaterThanOrEqual(cardBox.x);
  expect(box.y).toBeGreaterThanOrEqual(cardBox.y);
  expect(box.x+box.width).toBeLessThanOrEqual(cardBox.x+cardBox.width);
  expect(box.y+box.height).toBeLessThanOrEqual(cardBox.y+cardBox.height);
  boxes.push(box);
 }
 expect(boxes[1].y>=boxes[0].y+boxes[0].height || boxes[0].y>=boxes[1].y+boxes[1].height).toBe(true);
 await page.getByRole('button',{name:'Engineering P&ID',exact:true}).click();
 await expect(assembly).toHaveAttribute('data-class-iri','http://data.ashrae.org/standard223#AirHandlingUnit');
 await expect(page.locator('.generated-svg .operator-card')).toHaveCount(0);
});
