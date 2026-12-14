import {expect,test,type Page} from '@playwright/test';
import {readFileSync} from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
test.setTimeout(180000);
const ready=(page:Page)=>expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:60000});
async function panel(page:Page,name:'Palette'|'Inspector'){const button=page.getByRole('button',{name,exact:true});if(await button.getAttribute('aria-expanded')!=='true')await button.click()}
async function document(page:Page){await page.getByRole('button',{name:'Project JSON',exact:true}).click();const value=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());await page.getByRole('button',{name:'Close dialog',exact:true}).click();return value}
async function importRdf(page:Page,source:string){await page.getByRole('button',{name:'Import RDF',exact:true}).click();await page.getByRole('textbox',{name:'Turtle or TriG source',exact:true}).fill(source);await page.getByRole('button',{name:'Import source',exact:true}).click();await ready(page)}

test('setpoint binding opens inside 1280viewport, inherits Celsius and supports Unassigned',async({page},info)=>{
 await page.setViewportSize({width:1280,height:800});await page.goto('./#editor');await ready(page);await page.getByRole('button',{name:'Control diagram',exact:true}).click();
 const port=page.locator('.control-port[data-control-port="u_s"]');await port.focus();await port.press('Enter');
 const dialog=page.getByRole('dialog',{name:'Bind control connector',exact:true});await expect(dialog).toBeVisible();const box=(await dialog.boundingBox())!;expect(box.y).toBeGreaterThanOrEqual(0);expect(box.y+box.height).toBeLessThanOrEqual(800);
 await page.screenshot({path:info.outputPath('binding-modal-1280.png')});
 await page.getByRole('button',{name:'Create and bind a property',exact:true}).click();await ready(page);const after=await document(page);const measured=after.properties.find((p:any)=>p.id==='supply-temp'),sp=after.properties.find((p:any)=>p.id===measured.setpoint);expect(sp.unit).toBe('http://qudt.org/vocab/unit/DEG_C');expect(sp.quantityKind).toBe(measured.quantityKind);expect(sp.behavior).toBe('value');
 await page.locator('.control-node[data-target="cooling-loop"] .control-block').click();await ready(page);await panel(page,'Inspector');const binding=page.getByRole('combobox',{name:'u_s',exact:true});await binding.selectOption({label:'Unassigned'});await ready(page);expect((await document(page)).functionBlocks[0].bindings.some((b:any)=>b.port==='u_s')).toBe(false);
 const axe=await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze();expect(axe.violations).toEqual([]);
});

test('block creation without selection chooses an execution host and Delete removes it',async({page})=>{
 await page.goto('./#editor');await ready(page);await page.getByRole('button',{name:'New project',exact:true}).click();await ready(page);await panel(page,'Palette');await page.getByRole('tab',{name:'controls',exact:true}).click();await page.getByRole('searchbox',{name:'Search palette',exact:true}).fill('Constant');await page.locator('.native-palette-list .palette-item').filter({has:page.getByText('Constant',{exact:true})}).first().click();
 const dialog=page.getByRole('dialog',{name:'Choose control execution host',exact:true});await expect(dialog).toBeVisible();await expect(dialog).toContainText('add a Controller');await dialog.getByRole('button',{name:'Cancel block creation',exact:true}).click();await page.getByRole('tab',{name:'equipment',exact:true}).click();await page.getByRole('searchbox',{name:'Search palette',exact:true}).fill('Controller');await page.locator('.palette-item').filter({has:page.locator('strong').getByText('Controller',{exact:true})}).click();await ready(page);await page.locator('.native-canvas-svg').click({position:{x:8,y:8}});await ready(page);await page.getByRole('tab',{name:'controls',exact:true}).click();await page.getByRole('searchbox',{name:'Search palette',exact:true}).fill('Constant');await page.locator('.native-palette-list .palette-item').filter({has:page.getByText('Constant',{exact:true})}).first().click();await expect(dialog).toBeVisible();await dialog.getByRole('combobox',{name:'Execution host',exact:true}).selectOption({index:1});await dialog.getByRole('button',{name:'Create hosted block',exact:true}).click();await ready(page);await page.getByRole('button',{name:'Control diagram',exact:true}).click();await expect(page.locator('.control-node')).toHaveCount(1);await page.locator('.control-node .control-block').focus();await page.locator('.control-node .control-block').press('Delete');await ready(page);await expect(page.locator('.control-node')).toHaveCount(0);
});

test('project loads isolate Undo and blank automatic fit caps at100percent',async({page})=>{
 await page.goto('./#editor');await ready(page);await page.getByRole('textbox',{name:'Project name',exact:true}).fill('Edited source');await page.getByRole('textbox',{name:'Project name',exact:true}).press('Tab');await ready(page);await expect(page.getByRole('button',{name:'Undo',exact:true})).toBeEnabled();await page.getByRole('button',{name:'New project',exact:true}).click();await ready(page);await expect(page.getByRole('button',{name:'Undo',exact:true})).toBeDisabled();await expect(page.getByRole('spinbutton',{name:'Zoom percent',exact:true})).toHaveValue('100');await page.getByRole('button',{name:'Load reference',exact:true}).click();await ready(page);await expect(page.getByRole('button',{name:'Undo',exact:true})).toBeDisabled();expect(Number(await page.getByRole('spinbutton',{name:'Zoom percent',exact:true}).inputValue())).toBeLessThanOrEqual(100);
});

test('Shift Delete cascades from equipment and the resulting model compiles',async({page})=>{
 await page.goto('./#editor');await ready(page);const valve=page.locator('.native-node[data-target="valve"]');await valve.focus();await valve.press('Shift+Delete');await ready(page);await expect(valve).toHaveCount(0);expect((await document(page)).equipment.some((e:any)=>e.id==='valve')).toBe(false);await page.getByRole('button',{name:'Compile model',exact:true}).click();await expect(page.getByRole('button',{name:'View output',exact:true})).toBeEnabled();
});

test('published imports route without blocked banners and retain source targets',async({page},info)=>{
 await page.setViewportSize({width:1280,height:800});await page.goto('./#editor');await ready(page);
 for(const path of ['web/public/models/published-open223-vav.ttl','web/public/models/ahu-reference-a13.ttl']){
  await importRdf(page,readFileSync(new URL('../../../'+path,import.meta.url),'utf8'));await expect(page.getByRole('region',{name:'Preserved RDF graph'})).toHaveCount(0);expect(await page.locator('.native-node').count()).toBeGreaterThan(0);await expect(page.locator('.blocked-routes')).toHaveCount(0);
  const canvas=page.locator('.native-canvas-svg');expect((await canvas.boundingBox())!.width).toBeGreaterThan(500);await expect(page.getByRole('button',{name:'Zoom in',exact:true})).toBeEnabled();
 }
 await page.screenshot({path:info.outputPath('imported-ahu-routes-1280.png')});
});

test('Brick native size uses actual CSS pixels and expansion replaces the aggregate node',async({page},info)=>{
 await page.goto('./#editor');await ready(page);await page.getByRole('button',{name:'Brick view',exact:true}).click();await expect(page.getByText('Brick diagram ready',{exact:true})).toBeVisible();await page.getByRole('button',{name:'Native size',exact:true}).click();
 const node=page.locator('.brick-diagram-node[data-source$=":entity:ahu"]');expect(await node.evaluate(node=>(node as SVGGraphicsElement).getScreenCTM()!.a)).toBeCloseTo(1,2);await node.locator(':scope > rect').focus();await node.locator(':scope > rect').press('Enter');await page.getByRole('button',{name:'Expand selected',exact:true}).click();await expect(page.getByText('Brick diagram ready',{exact:true})).toBeVisible();await expect(node).toHaveCount(0);await expect(page.locator('.brick-diagram-frame[data-source$=":entity:ahu"]')).toBeVisible();await page.screenshot({path:info.outputPath('brick-expanded.png')});
});

test('Turtle download is prefixed and stable across repeated exports',async({page})=>{
 await page.goto('./#editor');await ready(page);const texts:string[]=[];for(let i=0;i<2;i++){const download=page.waitForEvent('download');await page.getByRole('button',{name:'Export S223 Turtle',exact:true}).click();const item=await download;const stream=await item.createReadStream();let text='';for await(const chunk of stream!)text+=chunk.toString();texts.push(text)}expect(texts[0]).toContain('@prefix s223:');expect(texts[0]).toBe(texts[1]);
});


test('a fan-coil and pump built from blank through the palette run as a physical loop',async({page},info)=>{
 await page.goto('./#editor');await ready(page);await page.getByRole('button',{name:'New project',exact:true}).click();await ready(page);await panel(page,'Palette');
 const search=page.getByRole('searchbox',{name:'Search palette',exact:true});
 await search.fill('FanCoilUnit');await page.getByRole('combobox',{name:'FanCoilUnit service',exact:true}).selectOption('cooling');await page.locator('.palette-item').filter({has:page.locator('strong').getByText('FanCoilUnit',{exact:true})}).click();await ready(page);
 await search.fill('Pump');const service=page.getByRole('combobox',{name:'Pump service',exact:true});if(await service.count())await service.selectOption('cooling');await page.locator('.palette-item').filter({has:page.locator('strong').getByText('Pump',{exact:true})}).click();await ready(page);
 await search.fill('DomainSpace');await page.locator('.palette-item').filter({has:page.locator('strong').getByText('DomainSpace',{exact:true})}).click();await ready(page);await panel(page,'Inspector');const inspector=page.getByRole('complementary',{name:'Selection inspector',exact:true});
 await inspector.getByRole('button',{name:'Add port',exact:true}).click();await ready(page);
 let model=await document(page);const space=model.equipment.find((e:any)=>e.template==='zone-air-space'),unit=model.equipment.find((e:any)=>e.template==='fan-coil-unit'),pump=model.equipment.find((e:any)=>e.template==='pump');
 // Select the source DomainSpace again before adding its second owned interface.
 await page.locator(`.native-node[data-target="${space.id}"]`).focus();await page.locator(`.native-node[data-target="${space.id}"]`).press('Enter');await ready(page);await inspector.getByRole('button',{name:'Add port',exact:true}).click();await ready(page);await inspector.getByRole('combobox',{name:'Direction',exact:true}).selectOption('outlet');await ready(page);
 model=await document(page);const ports=model.equipment.find((e:any)=>e.id===space.id).ports;expect(ports).toHaveLength(2);
 // Hide side panels, then connect the exact exposed interfaces using pointer drags.
 await page.getByRole('button',{name:'Palette',exact:true}).click();await page.getByRole('button',{name:'Inspector',exact:true}).click();await page.getByRole('button',{name:'Fit model',exact:true}).click();
 async function connect(a:any,b:any){const inspectorToggle=page.getByRole('button',{name:'Inspector',exact:true});if(await inspectorToggle.getAttribute('aria-expanded')==='true')await inspectorToggle.click();await page.getByRole('button',{name:'Fit model',exact:true}).click();const locator=(e:any)=>page.locator(`[data-endpoint-equipment="${e.equipment}"][data-endpoint-port="${e.port}"]`).locator('circle').first();const from=(await locator(a).boundingBox())!,to=(await locator(b).boundingBox())!;await page.mouse.move(from.x+from.width/2,from.y+from.height/2);await page.mouse.down();await page.mouse.move(to.x+to.width/2,to.y+to.height/2,{steps:16});await page.mouse.up();await ready(page)}
 await connect({equipment:unit.id,port:'water-out'},{equipment:pump.id,port:'water-in'});await connect({equipment:pump.id,port:'water-out'},{equipment:unit.id,port:'water-in'});
 await connect({equipment:unit.id,port:'air-out'},{equipment:space.id,port:ports.find((p:any)=>p.role==='inlet').id});await connect({equipment:space.id,port:ports.find((p:any)=>p.role==='outlet').id},{equipment:unit.id,port:'air-in'});
 const authored=await document(page);await info.attach('built-through-ui',{body:JSON.stringify(authored),contentType:'application/json'});expect(authored.connections.length).toBeGreaterThanOrEqual(5);
 await page.getByRole('navigation',{name:'Main navigation'}).getByRole('link',{name:'Generated',exact:true}).click();const simulation=page.locator('.simulation-panel');await expect(page.locator('.engine-banner')).toContainText('Generated views ready',{timeout:60000});await simulation.getByRole('spinbutton',{name:'Duration (s)',exact:true}).fill('300');await expect(simulation.getByRole('button',{name:'Run simulation',exact:true})).toBeEnabled();await simulation.getByRole('button',{name:'Run simulation',exact:true}).click();await expect(simulation.getByRole('status')).toHaveText('Simulation complete',{timeout:60000});await expect(simulation.locator('.simulation-results')).toBeVisible();await simulation.screenshot({path:info.outputPath('blank-authored-physical-run.png')});
});

test('sensor setup without a compatible property creates a source Property and explains configuration',async({page})=>{
 await page.goto('./#editor');await ready(page);const before=await document(page);await page.getByRole('button',{name:'Add sensor observation',exact:true}).click();const form=page.getByRole('region',{name:'Add sensor observation',exact:true});await form.getByRole('combobox',{name:'Sensor class',exact:true}).selectOption('pressure-sensor');await expect(form).toContainText('configure its quantity kind and unit');await form.getByRole('combobox',{name:'Measurement location',exact:true}).selectOption({index:1});await form.getByRole('button',{name:'Create a property to configure',exact:true}).click();await ready(page);const after=await document(page);expect(after.properties.length).toBe(before.properties.length+1);expect(after.properties.find((p:any)=>!before.properties.some((old:any)=>old.id===p.id)).owner).toBeTruthy();await expect(page.getByText('Configure the Property quantity kind and unit in the inspector, then reopen Add sensor observation.',{exact:true})).toBeVisible();
});

test('a Brick preset can be dropped directly into the generated Brick view',async({page},info)=>{
 await page.goto('./#editor');await ready(page);const before=await document(page);await panel(page,'Palette');await page.getByRole('tab',{name:'Brick',exact:true}).click();await page.getByRole('searchbox',{name:'Search palette',exact:true}).fill('Air handling');await page.getByRole('button',{name:'Brick view',exact:true}).click();await expect(page.getByText('Brick diagram ready',{exact:true})).toBeVisible();const preset=page.locator('.native-palette-list .palette-item').filter({has:page.locator('strong').getByText('Air handling unit',{exact:true})});await preset.dragTo(page.locator('.brick-diagram-svg'),{targetPosition:{x:80,y:100}});await ready(page);const after=await document(page);expect(after.equipment.length).toBeGreaterThan(before.equipment.length);expect(after.properties.length).toBeGreaterThan(before.properties.length);await info.attach('brick-dropped-model',{body:JSON.stringify(after),contentType:'application/json'});
});
