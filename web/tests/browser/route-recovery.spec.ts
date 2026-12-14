import {expect,test,type Page} from '@playwright/test';
import {readFileSync} from 'node:fs';
import {assertNativeAttachments} from './native-geometry';
const reference=JSON.parse(readFileSync(new URL('../../../examples/single-duct-vav.json',import.meta.url),'utf8'));
const ready=(page:Page)=>expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
async function current(page:Page){
 await page.getByRole('button',{name:'Project JSON',exact:true}).click();
 const model=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());
 await page.getByRole('button',{name:'Close dialog',exact:true}).click();return model;
}
async function load(page:Page,model:unknown){
 await page.addInitScript(doc=>localStorage.setItem('ace-s223-project-v1',JSON.stringify(doc)),model);
 await page.goto('./#editor');await ready(page);
}
function semantic(model:any){
 const value=structuredClone(model);for(const equipment of value.equipment)delete equipment.layout;
 for(const connection of value.connections)delete connection.route;return value;
}
test('blocked automatic route can make room with one undoable edit instead of a no-op reset',async({page},testInfo)=>{
 const model=structuredClone(reference);Object.assign(model.equipment.find((e:any)=>e.id==='valve').layout,{x:1100,y:360});
 await load(page,model);await expect(page.locator('.blocked-routes')).toContainText('c7: routing blocked');
 await expect(page.getByRole('button',{name:'Reset route',exact:true})).toHaveCount(0);
 await expect(page.getByRole('button',{name:'Clear waypoints',exact:true})).toHaveCount(0);
 const before=await current(page);
 await page.locator('.blocked-routes p').filter({hasText:'c7:'}).getByRole('button',{name:'Make room and reroute',exact:true}).click();
 await ready(page);await expect(page.locator('.blocked-routes')).toHaveCount(0);await assertNativeAttachments(page);
 const after=await current(page);expect(semantic(after)).toEqual(semantic(before));
 expect(after.equipment.filter((e:any,index:number)=>JSON.stringify(e.layout)!==JSON.stringify(before.equipment[index].layout))).toHaveLength(1);
 await page.locator('.canvas-panel').screenshot({path:testInfo.outputPath('recovered-route.png')});
 await page.getByRole('button',{name:'Undo',exact:true}).click();await ready(page);expect(await current(page)).toEqual(before);
 await expect(page.locator('.blocked-routes')).toContainText('c7: routing blocked');
 await page.getByRole('button',{name:'Redo',exact:true}).click();await ready(page);expect(await current(page)).toEqual(after);await assertNativeAttachments(page);
});
test('obstructed authored waypoint can be cleared without repositioning any equipment',async({page})=>{
 const model=structuredClone(reference);model.connections.find((c:any)=>c.id==='c4').route=[{x:900,y:280}];
 await load(page,model);const before=await current(page);
 const notice=page.locator('.blocked-routes p').filter({hasText:'c4:'});await expect(notice).toBeVisible();
 await notice.getByRole('button',{name:'Make room and reroute',exact:true}).click();await ready(page);
 await expect(page.locator('.blocked-routes')).toHaveCount(0);await assertNativeAttachments(page);
 const after=await current(page);expect(after.equipment).toEqual(before.equipment);expect(semantic(after)).toEqual(semantic(before));
 expect(after.connections.find((c:any)=>c.id==='c4').route).toEqual([]);
 await page.getByRole('button',{name:'Undo',exact:true}).click();await ready(page);expect(await current(page)).toEqual(before);
 await page.locator('.blocked-routes p').filter({hasText:'c4:'}).getByRole('button',{name:'Clear waypoints',exact:true}).click();await ready(page);await assertNativeAttachments(page);
});
test('historical economizer saved route hints migrate once without moving authored equipment',async({page})=>{
 const fixture=JSON.parse(readFileSync(new URL('../../../examples/economizer-dual-path.json',import.meta.url),'utf8'));
 // Saved historical routes are the migration input; current shipped routes are
 // intentionally different, independently authored clear paths.
 const hints:Record<string,{x:number;y:number}[]>={
  c6:[{x:1400,y:1120},{x:0,y:1120},{x:0,y:300}],
  c7:[{x:1040,y:740},{x:1040,y:360},{x:800,y:360},{x:800,y:310}],
  c8:[{x:1370,y:255},{x:1370,y:1050},{x:1000,y:1050}],
  c11:[{x:1950,y:90},{x:0,y:90},{x:0,y:430}],
 };
 for(const [id,route] of Object.entries(hints))fixture.connections.find((connection:any)=>connection.id===id).route=route;
 await page.goto('./#editor');await ready(page);
 await page.evaluate(model=>localStorage.setItem('ace-s223-project-v1',JSON.stringify(model)),fixture);
 await page.reload();await ready(page);
 await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue('Dual-path AHU with economizer relief');
 await expect(page.locator('.blocked-routes')).toHaveCount(0);await assertNativeAttachments(page);
 const after=await current(page);expect(Object.fromEntries(after.equipment.map((e:any)=>[e.id,e.layout]))).toEqual(Object.fromEntries(fixture.equipment.map((e:any)=>[e.id,e.layout])));
 for(const connection of fixture.connections){const actual=after.connections.find((c:any)=>c.id===connection.id);expect(actual.from).toEqual(connection.from);expect(actual.to).toEqual(connection.to);expect(actual.route).toEqual(hints[connection.id]?[]:connection.route);}
 await page.reload();await ready(page);expect(await current(page)).toEqual(after);await assertNativeAttachments(page);
});
