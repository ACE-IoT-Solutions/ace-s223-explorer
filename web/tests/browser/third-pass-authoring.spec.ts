import {expect,test,type Page} from '@playwright/test';
import {readFileSync} from 'node:fs';
test.setTimeout(180000);
async function ready(page:Page){await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:60000})}
async function panel(page:Page,name:'Palette'|'Inspector'){
 const button=page.getByRole('button',{name,exact:true});if(await button.getAttribute('aria-expanded')!=='true')await button.click();
}
async function model(page:Page){await page.getByRole('button',{name:'Project JSON',exact:true}).click();const doc=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());await page.getByRole('button',{name:'Close dialog',exact:true}).click();return doc}

test('1280 editor reserves its width for the canvas and 100percent means readable native size',async({page},info)=>{
 await page.setViewportSize({width:1280,height:800});await page.goto('./#editor');await ready(page);
 const measured=await page.locator('.native-canvas-svg').evaluate(svg=>{const rect=svg.getBoundingClientRect(),node=svg.querySelector<SVGGraphicsElement>('.native-node')!;return{width:rect.width,visibleHeight:Math.min(innerHeight,rect.bottom)-Math.max(0,rect.top),scale:node.getScreenCTM()!.a}});
 expect(measured.width).toBeGreaterThan(1000);expect(measured.visibleHeight).toBeGreaterThan(420);expect(measured.scale).toBeCloseTo(1,2);
 await page.screenshot({path:info.outputPath('editor-1280-native-size.png')});
});

test('plain Turtle exports and published RDF reopen as editable diagrams without a sourceProject graph',async({page})=>{
 await page.goto('./#editor');await ready(page);await page.getByRole('button',{name:'View output',exact:true}).click();
 const text=await page.getByLabel('Compiled Turtle output',{exact:true}).textContent();expect(text).toContain('standard223');
 await page.getByRole('button',{name:'Close dialog',exact:true}).click();
 for(const turtle of [text!,readFileSync(new URL('../../public/models/published-open223-vav.ttl',import.meta.url),'utf8')]){
  await page.getByRole('button',{name:'Import RDF',exact:true}).click();await page.getByRole('textbox',{name:'Turtle or TriG source',exact:true}).fill(turtle);await page.getByRole('button',{name:'Import source',exact:true}).click();await ready(page);
  await expect(page.getByRole('region',{name:'Preserved RDF graph'})).toHaveCount(0);expect(await page.locator('.native-node').count()).toBeGreaterThan(0);
  expect((await model(page)).rdfSource).toBeTruthy();
 }
});

test('PID to Limiter remains an exportable native control graph and connector can create a property',async({page},info)=>{
 await page.setViewportSize({width:1600,height:1000});await page.goto('./#editor');await ready(page);await page.getByRole('button',{name:'Control diagram',exact:true}).click();
 await expect(page.locator('.native-node')).toHaveCount(0);await expect(page.locator('.control-node .control-title')).toHaveText('PID');
 await page.locator('.control-node .control-block').click();await ready(page);await panel(page,'Palette');
 await page.getByRole('tab',{name:'controls',exact:true}).click();await page.getByRole('searchbox',{name:'Search palette',exact:true}).fill('Limiter');await page.getByRole('button',{name:/^Limiter /}).click();await ready(page);
 const limit=page.locator('.control-node').filter({has:page.locator('.control-title').getByText('Limiter',{exact:true})}),limitId=(await limit.getAttribute('data-target'))!;
 const from=page.locator('.control-node[data-target="cooling-loop"] .control-port[data-control-port="y"] rect'),to=limit.locator('.control-port[data-control-port="u"] rect');
 await page.getByRole('button',{name:'Fit control blocks',exact:true}).click();const a=(await from.boundingBox())!,b=(await to.boundingBox())!;await page.mouse.move(a.x+a.width/2,a.y+a.height/2);await page.mouse.down();await page.mouse.move(b.x+b.width/2,b.y+b.height/2,{steps:12});await page.mouse.up();await ready(page);
 await limit.locator('.control-port[data-control-port="y"]').focus();await limit.locator('.control-port[data-control-port="y"]').press('Enter');await page.getByRole('button',{name:'Create and bind a property',exact:true}).click();await ready(page);
 const doc=await model(page);await info.attach('edited-control-project',{body:JSON.stringify(doc),contentType:'application/json'});expect(doc.functionWires.some((w:any)=>w.from.functionId==='cooling-loop'&&w.to.functionId===limitId)).toBe(true);const binding=doc.functionBlocks.find((f:any)=>f.id===limitId).bindings.find((v:any)=>v.port==='y');expect(doc.properties.some((p:any)=>p.id===binding.property&&p.owner===doc.functionBlocks.find((f:any)=>f.id===limitId).equipment)).toBe(true);
 await limit.locator('.control-block').click();await ready(page);
 await page.getByRole('spinbutton',{name:'uMin real',exact:true}).fill('0');await page.getByRole('spinbutton',{name:'uMin real',exact:true}).press('Tab');await ready(page);
 await page.getByRole('spinbutton',{name:'uMax real',exact:true}).fill('1');await page.getByRole('spinbutton',{name:'uMax real',exact:true}).press('Tab');await ready(page);
 await page.getByRole('button',{name:'Update CDL composite',exact:true}).click();await expect(page.getByRole('status').filter({hasText:'Generated views ready'})).toBeVisible({timeout:60000});await expect(page.locator('.control-composite')).toContainText('Limiter');
 await page.locator('.canvas-panel').screenshot({path:info.outputPath('typed-control-canvas.png')});
});

test('flexible RTU wrapper keeps arbitrary members and can expand and collapse',async({page},info)=>{
 await page.setViewportSize({width:1600,height:1000});await page.goto('./#editor');await ready(page);
 await page.getByRole('button',{name:'Fit model',exact:true}).click();await page.locator('.native-node[data-target="fan"]').click();await ready(page);
 await panel(page,'Palette');await page.getByRole('tab',{name:'Brick',exact:true}).click();await page.getByRole('searchbox',{name:'Find Brick container class',exact:true}).fill('RTU');
 const select=page.getByRole('combobox',{name:'Brick container class',exact:true});const value=await select.locator('option').filter({hasText:/RTU/}).first().getAttribute('value');await select.selectOption(value!);await page.getByRole('button',{name:'Wrap selection',exact:true}).click();await ready(page);
 const doc=await model(page);expect(doc.brickGroups).toHaveLength(1);expect(doc.brickGroups[0].members).toHaveLength(1);expect(doc.equipment.find((e:any)=>e.id==='fan').containedIn).toBe('ahu');
 await expect(page.locator('.native-brick-canvas [role="status"]')).toHaveText('Brick diagram ready',{timeout:60000});
 const ahuSource=`urn:pid:${doc.project.id}:entity:ahu`,groupSource=`urn:pid:${doc.project.id}:brick-group:${doc.brickGroups[0].id}`;
 const group=page.locator(`.brick-diagram-node[data-source="${groupSource}"]`);
 await expect(group).toHaveCount(0); // The compatible wrapper refines the fan inside its physical AHU.
 const ahu=page.locator(`.brick-diagram-node[data-source="${ahuSource}"]`);await ahu.locator('rect[role="button"]').focus();await ahu.locator('rect[role="button"]').press('Enter');await ready(page);await page.getByRole('button',{name:'Expand selected',exact:true}).click();
 await expect(page.locator(`.brick-diagram-frame[data-source="${ahuSource}"]`)).toBeVisible();await expect(group).toBeVisible();
 await group.locator('rect[role="button"]').focus();await group.locator('rect[role="button"]').press('Enter');await ready(page);await page.getByRole('button',{name:'Expand selected',exact:true}).click();
 await expect(page.locator(`.brick-diagram-frame[data-source="${groupSource}"]`)).toBeVisible();await expect(group).toHaveCount(0);await expect(page.locator('.brick-diagram-node[data-source$=":fan"]')).toBeVisible();
 await page.getByRole('button',{name:'Collapse selected',exact:true}).click();await expect(group).toBeVisible();await expect(page.locator('.brick-diagram-node[data-source$=":fan"]')).toHaveCount(0);await expect(page.locator(`.brick-diagram-frame[data-source="${ahuSource}"]`)).toBeVisible();expect(await model(page)).toEqual(doc);
 await page.locator('.canvas-panel').screenshot({path:info.outputPath('flexible-rtu-container.png')});
});

test('Generated diagnostic focus waits for the new editor snapshot and selects its target',async({page})=>{
 await page.goto('./#editor');await ready(page);
 const doc=await model(page);doc.equipment.find((e:any)=>e.id==='fan').ports[0].medium='Unknown';
 await page.getByRole('button',{name:'Project JSON',exact:true}).click();await page.getByRole('textbox',{name:'Project JSON',exact:true}).fill(JSON.stringify(doc));await page.getByRole('button',{name:'Import JSON',exact:true}).click();await page.getByRole('button',{name:'Close dialog',exact:true}).click();await ready(page);
 await page.goto('./#generated');await page.getByRole('button',{name:'Focus fan',exact:true}).first().click();await ready(page);
 await expect(page.locator('.native-node[data-target="fan"]')).toHaveClass(/selected/);await expect(page.getByRole('complementary',{name:'Selection inspector'})).toContainText('Supply fan');
});
