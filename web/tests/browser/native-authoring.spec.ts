import {expect,test,type Page} from '@playwright/test';

async function document(page:Page){await page.getByRole('button',{name:'Project JSON',exact:true}).click();const value=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());await page.getByRole('button',{name:'Close dialog',exact:true}).click();return value}
async function ready(page:Page){await expect(page.locator('.native-editor-status')).toHaveText('Editor ready')}
async function addControl(page:Page,className:string){await page.getByRole('searchbox',{name:'Search palette'}).fill(className);await page.locator('.native-palette-list button').filter({has:page.locator('strong').filter({hasText:new RegExp(`^${className.endsWith('Constant')?'Constant':'Add'}$`)})}).click();await ready(page)}
async function drag(page:Page,from:string,to:string){await page.locator('.native-canvas-svg').scrollIntoViewIfNeeded();const a=await page.locator(from).boundingBox(),b=await page.locator(to).boundingBox();expect(a).not.toBeNull();expect(b).not.toBeNull();for(const [box,selector] of [[a!,from],[b!,to]] as const){expect(await page.evaluate(({box,selector})=>{const target=document.querySelector(selector),hit=document.elementFromPoint(box.x+box.width/2,box.y+box.height/2);return !!target&&!!hit&&(target===hit||target.contains(hit))},{box,selector})).toBe(true)}await page.mouse.move(a!.x+a!.width/2,a!.y+a!.height/2);await page.mouse.down();await page.mouse.move(b!.x+b!.width/2,b!.y+b!.height/2,{steps:12});await page.mouse.up();await ready(page)}

test('native control palette creates typed blocks, wires a shared output, and undoes atomically',async({page})=>{
 await page.goto('./#editor');await ready(page);
 await page.locator('.model-records').getByRole('button',{name:'AHU AirHandlingUnit',exact:true}).click();
 await page.getByRole('tab',{name:'controls',exact:true}).click();
 await addControl(page,'Reals.Sources.Constant');
 const constant=(await document(page)).functionBlocks.find((item:{classIri:string})=>item.classIri.endsWith('Reals.Sources.Constant'));
 await page.locator('.control-parameters').getByRole('spinbutton',{name:'k real',exact:true}).fill('3.5');await page.locator('.control-parameters').getByRole('spinbutton',{name:'k real',exact:true}).press('Tab');await ready(page);
 await expect.poll(async()=>(await document(page)).functionBlocks.find((item:{id:string})=>item.id===constant.id).parameters?.k).toEqual({type:'real',value:3.5});
 await addControl(page,'CDL.Reals.Add');
 const add=(await document(page)).functionBlocks.find((item:{classIri:string})=>item.classIri.endsWith('CDL.Reals.Add'));
 await drag(page,`[data-control-function="${constant.id}"][data-control-port="y"] rect`,`[data-control-function="${add.id}"][data-control-port="u1"] rect`);
 await drag(page,`[data-control-function="${constant.id}"][data-control-port="y"] rect`,`[data-control-function="${add.id}"][data-control-port="u2"] rect`);
 await expect(page.locator('.control-wire')).toHaveCount(2);const wired=await document(page);expect(wired.functionWires).toHaveLength(2);expect(new Set(wired.functionWires.map((wire:{property:string})=>wire.property)).size).toBe(1);
 await page.getByRole('button',{name:'Fit control blocks',exact:true}).click();await page.screenshot({path:'../verification/b-native-control-fanout.png',fullPage:true});await expect(page.locator('.control-wire')).toHaveCount(2);expect(await page.locator('.control-wire-path').evaluateAll(paths=>paths.every(path=>(path.getAttribute('d')??'').length>0))).toBe(true);
 await page.getByRole('button',{name:'Undo',exact:true}).click();await ready(page);expect((await document(page)).functionWires).toHaveLength(1);
 await page.getByRole('button',{name:'Redo',exact:true}).click();await ready(page);expect((await document(page)).functionWires).toHaveLength(2);
});

test('contextual sensor creation uses a distinct measurement and passes official SHACL',async({page})=>{
 await page.goto('./#editor');await ready(page);const original=await document(page);
 await page.getByRole('button',{name:'Add sensor observation',exact:true}).click();let form=page.getByRole('region',{name:'Add sensor observation'});
 await form.getByRole('combobox',{name:'Sensor class',exact:true}).selectOption({label:'TemperatureSensor'});
 expect(await form.getByRole('combobox',{name:'Observed property',exact:true}).locator('option').evaluateAll(options=>options.map(option=>(option as HTMLOptionElement).value))).not.toContain('supply-temp');await form.getByRole('button',{name:'Cancel',exact:true}).click();
 await page.getByRole('button',{name:'Fit model',exact:true}).click();await page.locator('.native-frame[data-target="ahu"] .native-frame-port[data-endpoint-port="supply-air-out"] circle').click();const inspector=page.getByRole('complementary',{name:'Selection inspector'});await inspector.getByRole('button',{name:'Add property',exact:true}).click();await ready(page);
 const property=(await document(page)).properties.find((item:{id:string})=>!original.properties.some((old:{id:string})=>old.id===item.id));expect(property.owner).toBe('ahu:supply-air-out');
 await inspector.getByRole('textbox',{name:'Name',exact:true}).fill('Commissioning temperature');await inspector.getByRole('textbox',{name:'Name',exact:true}).press('Tab');await ready(page);const before=await document(page);
 await page.getByRole('button',{name:'Add sensor observation',exact:true}).click();form=page.getByRole('region',{name:'Add sensor observation'});await form.getByRole('combobox',{name:'Sensor class',exact:true}).selectOption({label:'TemperatureSensor'});await form.getByRole('combobox',{name:'Observed property',exact:true}).selectOption(property.id);await form.getByRole('combobox',{name:'Measurement location',exact:true}).selectOption('ahu:supply-air-out');await form.getByRole('button',{name:'Create sensor observation',exact:true}).click();await ready(page);
 const after=await document(page);expect(after.equipment).toHaveLength(before.equipment.length+1);expect(after.sensors).toHaveLength(before.sensors.length+1);const sensor=after.sensors.find((item:{id:string})=>!before.sensors.some((old:{id:string})=>old.id===item.id));expect(sensor.observes).toBe(property.id);expect(sensor.observationLocation).toBe('ahu:supply-air-out');expect(after.equipment.find((item:{id:string})=>item.id===sensor.equipment)).toBeTruthy();await expect(page.getByRole('button',{name:`observation location for sensor ${sensor.id}`,exact:true})).toBeVisible();
 await page.getByRole('button',{name:'Compile model',exact:true}).click();await expect(page.getByRole('heading',{name:'Conforms to checked shapes',exact:true})).toBeVisible({timeout:60000});await expect(page.locator('.semantic-report')).toContainText('0 findings');
 await page.getByRole('button',{name:'Undo',exact:true}).click();await ready(page);const undone=await document(page);expect(undone.equipment).toEqual(before.equipment);expect(undone.sensors).toEqual(before.sensors);
});

test('native instance IDs connect selected control blocks and generated source references both ways',async({page})=>{
 await page.goto('./#editor');await ready(page);await page.getByRole('button',{name:'Control diagram',exact:true}).click();const block=page.locator('.control-node[data-target="cooling-loop"]');await block.locator('.control-block').focus();await block.locator('.control-block').press('Enter');
 const composite=page.getByRole('region',{name:'Generated control composite'});await expect(composite.locator('.control-source')).toBeVisible({timeout:60000});const instance=(await block.getAttribute('data-cdl-instance'))!;expect(instance).toBeTruthy();await expect(composite.locator('.source-line.highlighted').first()).toContainText(instance);
 await page.locator('.model-records').getByRole('button',{name:'AHU AirHandlingUnit',exact:true}).click();await expect(block).not.toHaveClass(/selected/);await expect(composite.locator('.source-line.highlighted')).toHaveCount(0);await composite.getByRole('button',{name:'Select cooling-loop',exact:true}).first().click();await expect(block).toHaveClass(/selected/);await expect(composite.locator('.source-line.highlighted').first()).toContainText(instance);
 await composite.getByRole('combobox',{name:'Source format',exact:true}).selectOption('CXF JSON-LD');await expect(composite.locator('.source-line.highlighted').first()).toContainText(instance);
});
