import {expect,test,type Page} from '@playwright/test';
import {assertNativeAttachments} from './native-geometry';

const frame=(page:Page,id:string)=>page.locator(`.native-frame[data-target="${id}"] .native-frame-hit`);
async function nested(page:Page){
 const system=(await frame(page,'air-handling-system').boundingBox())!;
 for(const id of ['ahu','vav']){
  const child=(await frame(page,id).boundingBox())!;
  expect(child.x,id).toBeGreaterThan(system.x);expect(child.y,id).toBeGreaterThan(system.y);
  expect(child.x+child.width,id).toBeLessThan(system.x+system.width);
  expect(child.y+child.height,id).toBeLessThan(system.y+system.height);
 }
 const ahu=(await frame(page,'ahu').boundingBox())!,vav=(await frame(page,'vav').boundingBox())!;
 expect(vav.x).toBeGreaterThan(ahu.x+ahu.width);
 await assertNativeAttachments(page);
}
test('air-handling System has physical AHU and VAV members with distinct contained components in editor and RDF diagram',async({page},testInfo)=>{
 await page.setViewportSize({width:1920,height:1200});
 await page.goto('./#editor/example/air-handling-system');
 await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue('Air-handling system with physical AHU and VAV');
 await expect(page.getByRole('heading',{name:'Conforms to checked shapes',exact:true})).toBeVisible();
 await nested(page);
 await page.getByRole('button',{name:'Project JSON',exact:true}).click();
 const model=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());
 expect(model.systems.find((s:{id:string})=>s.id==='air-handling-system').members).toEqual(['ahu','vav']);
 expect(model.equipment.filter((e:{containedIn?:string})=>e.containedIn==='ahu').map((e:{id:string})=>e.id).sort()).toEqual(['ahu-controller','coil','fan','filter','mixing-box','outdoor-air-damper','return-air-damper','sensor','valve']);
 expect(model.functionBlocks[0].equipment).toBe('ahu-controller');
 expect(model.equipment.find((e:{id:string})=>e.id==='vav-damper').containedIn).toBe('vav');
 expect(model.equipment.find((e:{id:string})=>e.id==='vav').containedIn??null).toBeNull();
 await page.getByRole('button',{name:'Close dialog',exact:true}).click();
 await page.locator('.canvas-panel').screenshot({path:testInfo.outputPath('system-ahu-vav-editor.png')});
 await page.getByRole('link',{name:'Generated',exact:true}).click();
 await expect(page.locator('.engine-banner')).toContainText('Generated views ready',{timeout:60000});
 await expect(page.getByRole('status').filter({hasText:'Operator display ready'})).toBeVisible();
 await page.getByRole('button',{name:'Engineering P&ID',exact:true}).click();
 const groups=page.locator('.generated-svg');
 const entity='urn:pid:air-handling-system:entity:';
 for(const id of ['air-handling-system','ahu','vav']) await expect(groups.locator(`g[id="${entity}${id}"] > rect`)).toBeVisible();
 const rectangles=await groups.evaluate((root,prefix)=>Object.fromEntries(['air-handling-system','ahu','vav'].map(id=>{
  const group=root.querySelector(`[id="${prefix}${id}"]`)!;const r=group.querySelector('rect')!;
  return[id,{x:Number(r.getAttribute('x')),y:Number(r.getAttribute('y')),w:Number(r.getAttribute('width')),h:Number(r.getAttribute('height'))}];
 })),entity);
 const system=rectangles['air-handling-system'];
 for(const id of ['ahu','vav']){const r=rectangles[id];expect(r.x).toBeGreaterThan(system.x);expect(r.y).toBeGreaterThan(system.y);expect(r.x+r.w).toBeLessThan(system.x+system.w);expect(r.y+r.h).toBeLessThan(system.y+system.h)}
 await expect(groups.locator('g.PhysicalAssembly')).toHaveCount(2);
 await expect(groups.locator('g.System')).toHaveCount(1);
 await groups.screenshot({path:testInfo.outputPath('system-ahu-vav-generated.png')});
});
