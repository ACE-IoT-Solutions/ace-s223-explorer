# Instructions

- Following Playwright test failed.
- Explain why, be concise, respect Playwright best practices.
- Provide a snippet of code with the fix, if possible.

# Test info

- Name: sixth-workspace.spec.ts >> a readable equipment rename and reheat deletion update generated control and Undo restores it
- Location: tests/browser/sixth-workspace.spec.ts:108:1

# Error details

```
Error: locator.fill: Test ended.
Call log:
  - waiting for getByRole('complementary', { name: 'Selection inspector' }).getByRole('textbox', { name: 'Display name', exact: true })

```

# Test source

```ts
  11  |  const dimensions=await svg.boundingBox();expect(dimensions!.height).toBeGreaterThan(350);
  12  |  if(width===1024){await page.getByRole('button',{name:'HMI layer',exact:true}).click();await expect(svg).toBeHidden();}
  13  |  await expect(page.locator('.graphics-panel .generated-svg svg')).toBeVisible({timeout:120000});
  14  |  await expect(page.locator('.graphics-panel').getByRole('spinbutton',{name:'Generated graphic zoom percent'})).toHaveValue('100');
  15  |  await page.screenshot({path:info.outputPath(`workspace-${width}.png`)});
  16  |  const errors:string[]=[];page.on('pageerror',error=>errors.push(error.message));
  17  |  if(width===1024)await page.getByRole('button',{name:'Model',exact:true}).click();
  18  |  await page.getByRole('button',{name:'Inspector',exact:true}).click();
  19  |  const overlap=await page.evaluate(()=>{const canvas=document.querySelector('.canvas-panel')!.getBoundingClientRect(),inspector=document.querySelector('.inspector-stack')!.getBoundingClientRect();return Math.min(canvas.right,inspector.right)-Math.max(canvas.left,inspector.left)});expect(overlap).toBeLessThanOrEqual(1);
  20  |  await page.screenshot({path:info.outputPath(`docked-inspector-${width}.png`)});expect(errors).toEqual([]);
  21  | });
  22  | test('required observation repair preserves its Property and restores the Sensor in one action',async({page},info)=>{
  23  |  const document=JSON.parse(fs.readFileSync('../examples/guideline36-two-zone.json','utf8'));
  24  |  const sensor=document.sensors.find((item:{observes:string})=>item.observes==='zone-1-temperature');expect(sensor).toBeTruthy();
  25  |  document.sensors=document.sensors.filter((item:{id:string})=>item.id!==sensor.id);document.equipment=document.equipment.filter((item:{id:string})=>item.id!==sensor.equipment);
  26  |  document.properties=document.properties.filter((item:{owner:string})=>item.owner!==sensor.equipment);
  27  |  await page.addInitScript(document=>localStorage.setItem('ace-s223-project-v1',JSON.stringify(document)),document);
  28  |  await page.goto('./#workspace?layer=control');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});
  29  |  const card=page.getByRole('article',{name:'Equipment-generated control'});const owners=card.getByRole('combobox',{name:'System or equipment'});
  30  |  await expect(owners).toBeVisible({timeout:120000});const terminal=await owners.locator('option').filter({hasText:/Vav 1/i}).first().getAttribute('value');await owners.selectOption(terminal!);
  31  |  const repair=card.getByRole('button',{name:'Add required observation',exact:true});await expect(repair.first()).toBeVisible();await repair.first().click();
  32  |  await expect.poll(async()=>JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}').sensors?.length,{timeout:120000}).toBe(document.sensors.length+1);
  33  |  const result=JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}');const created=result.sensors.find((item:{id:string})=>!document.sensors.some((old:{id:string})=>old.id===item.id));expect(created.observationLocation).toBe(sensor.observationLocation);
  34  |  const property=result.properties.find((item:{id:string})=>item.id===created.observes);expect(property.owner).toBe(sensor.observationLocation);expect(property.quantityKind).toContain('Temperature');expect(property.unit).toContain('DEG_C');
  35  |  await expect(page.getByRole('region',{name:'Add sensor observation'})).toHaveCount(0);await expect(card.getByText('Generated · read-only',{exact:true})).toBeVisible({timeout:120000});
  36  |  await page.screenshot({path:info.outputPath('one-action-observation-repaired.png')});
  37  | });
  38  | test('palette adds real equipment with one reversible model change',async({page},info)=>{
  39  |  await page.goto('./#workspace/example/apar-instrumented-ahu?layer=hmi');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});
  40  |  const fixture=JSON.parse(fs.readFileSync('../examples/apar-instrumented-ahu.json','utf8'));await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue(fixture.project.name,{timeout:120000});const original=await documentFromUi(page);
  41  |  await page.getByRole('button',{name:'Palette',exact:true}).click();await page.getByRole('searchbox',{name:'Search palette',exact:true}).fill('Fan');
  42  |  await page.locator('.native-palette .palette-item').filter({has:page.locator('strong').filter({hasText:/^Fan$/})}).first().click();
  43  |  await expect.poll(async()=>JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}').equipment.length,{timeout:120000}).toBe(original.equipment.length+1);
  44  |  const created=JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}');expect(created.equipment.some((item:{id:string;template:string})=>item.template==='fan'&&!original.equipment.some((old:{id:string})=>old.id===item.id))).toBe(true);
  45  |  await page.locator('.project-tools>summary').click();await page.getByRole('button',{name:'Undo',exact:true}).click();
  46  |  await expect.poll(async()=>JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}').equipment.length).toBe(original.equipment.length);
  47  |  await page.screenshot({path:info.outputPath('palette-equipment-undo.png')});
  48  | });
  49  | test('detaching a terminal keeps its real generated Functions as editable authored control',async({page},info)=>{
  50  |  await page.goto('./#workspace/example/guideline36-two-zone?layer=control');const card=page.getByRole('article',{name:'Equipment-generated control'}),owners=card.getByRole('combobox',{name:'System or equipment'});
  51  |  await expect(owners).toBeVisible({timeout:120000});const owner=await owners.locator('option').filter({hasText:/Vav 1/i}).first().getAttribute('value');await owners.selectOption(owner!);
  52  |  await expect(card.getByText('Generated · read-only',{exact:true})).toBeVisible({timeout:120000});const before=await documentFromUi(page);const source=before.generatedControls.find((item:{owner:string})=>item.owner===owner);expect(source.functionIds.length).toBeGreaterThan(0);
  53  |  await card.getByRole('button',{name:'Detach for editing',exact:true}).click();await expect(card.getByText('Authored · detached',{exact:true})).toBeVisible({timeout:120000});
  54  |  const after=JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}');const detached=after.generatedControls.find((item:{owner:string})=>item.owner===owner);expect(detached.detached).toBe(true);expect(detached.functionIds).toEqual(source.functionIds);expect(source.functionIds.every((id:string)=>after.functionBlocks.some((block:{id:string})=>block.id===id))).toBe(true);
  55  |  await page.screenshot({path:info.outputPath('terminal-detached-actual-functions.png')});
  56  | });
  57  | test('charts, APAR and Brick select the same model Property and RDF remains available',async({page},info)=>{
  58  |  const iri='urn:pid:apar-instrumented-ahu:entity:supply-temp';
  59  |  await page.goto('./#workspace/example/apar-instrumented-ahu?layer=simulation');const trends=page.getByRole('region',{name:'Measured values and setpoints'});await expect(trends).toBeVisible({timeout:180000});
  60  |  await trends.getByRole('button',{name:'Supply air temperature',exact:true}).first().click();await expect(page.locator('.native-source')).toHaveText(iri,{timeout:60000});
  61  |  await page.getByRole('tab',{name:/^Analytics/}).click();const apar=page.getByRole('article',{name:'AHU performance assessment'});await expect(apar).toBeVisible({timeout:120000});await apar.getByText('Points read from the model',{exact:true}).click();await apar.locator(`[data-property-id="${iri}"]`).click();await expect(page.locator('.native-source')).toHaveText(iri);
  62  |  await page.getByRole('tab',{name:/^Brick/}).click();const brick=page.locator('#layer-panel-brick .brick-diagram-svg');await expect(brick).toBeVisible({timeout:120000});const point=brick.locator(`.brick-point-row[data-source="${iri}"]`);await expect(point).toBeVisible();await expect(point).toBeInViewport();await point.focus();await point.press('Enter');await expect(page.locator('.native-source')).toHaveText(iri);
  63  |  await page.getByRole('tab',{name:/^RDF/}).click();await expect(page.locator('#layer-panel-rdf')).toContainText('Compiled S223 dataset');await expect(page.locator('#layer-panel-rdf')).toContainText('supply-temp');
  64  |  await page.screenshot({path:info.outputPath('same-property-rdf-lineage.png')});
  65  | });
  66  | test('native solver samples update request values on actual model connections before completion',async({page},info)=>{
  67  |  const events:{time:number;final:boolean;properties:Record<string,number>}[]=[];
  68  |  await page.addInitScript(()=>{const Base=window.Worker;(window as unknown as {__progressFrames:unknown[]}).__progressFrames=[];window.Worker=class extends Base{constructor(...args:ConstructorParameters<typeof Worker>){super(...args);this.addEventListener('message',event=>{if('progress' in event.data)(window as unknown as {__progressFrames:unknown[]}).__progressFrames.push(event.data.progress)})}}});
  69  |  await page.goto('./#workspace/example/guideline36-two-zone?layer=control');await expect(page.locator('.native-request-layer [data-request-zone]').first()).toBeVisible({timeout:120000});
  70  |  await expect(page.locator('.solver-progress')).toBeVisible({timeout:180000});
  71  |  await expect(page.locator('.native-request-reading[data-live-value]').first()).toBeAttached();
  72  |  const progress=await page.evaluate(()=>(window as unknown as {__progressFrames:{timeSeconds:number;propertyValues:Record<string,number>}[]}).__progressFrames);expect(progress.length).toBeGreaterThan(0);expect(progress.every(sample=>Object.keys(sample.propertyValues).every(iri=>iri.startsWith('urn:')||iri.startsWith('http')))).toBe(true);
  73  |  const paths=await page.locator('.native-request-path').evaluateAll(nodes=>nodes.map(node=>node.getAttribute('data-connection-iri')));expect(paths.length).toBeGreaterThan(0);expect(paths.every(iri=>iri?.startsWith('urn:')||iri?.startsWith('http'))).toBe(true);
  74  |  await page.screenshot({path:info.outputPath('actual-mid-run-request-values.png')});await info.attach('actual-native-progress',{body:JSON.stringify(progress),contentType:'application/json'});
  75  | });
  76  | test('authored control repairs its required Sensor through native manifest context without changing its Property',async({page},info)=>{
  77  |  const document=JSON.parse(fs.readFileSync('../examples/apar-instrumented-ahu.json','utf8'));const sensor=document.sensors.find((item:{observes:string})=>item.observes==='supply-temp');expect(sensor).toBeTruthy();const originalProperty=document.properties.find((item:{id:string})=>item.id===sensor.observes);
  78  |  document.sensors=document.sensors.filter((item:{id:string})=>item.id!==sensor.id);document.equipment=document.equipment.filter((item:{id:string})=>item.id!==sensor.equipment);document.properties=document.properties.filter((item:{owner:string})=>item.owner!==sensor.equipment);
  79  |  await page.addInitScript(document=>localStorage.setItem('ace-s223-project-v1',JSON.stringify(document)),document);await page.goto('./#workspace?layer=control');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});
  80  |  const header=page.locator('.layer-scroll>.layer-header');await expect(header).toContainText('model prerequisites to complete',{timeout:120000});await header.locator('.coverage-needs>summary').click();const repair=header.getByRole('button',{name:'Add required observation',exact:true});await expect(repair.first()).toBeVisible();await repair.first().click();
  81  |  await expect.poll(async()=>JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}').sensors?.length,{timeout:120000}).toBe(document.sensors.length+1);
  82  |  const repaired=JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}');const observed=repaired.sensors.find((item:{observes:string})=>item.observes===originalProperty.id);expect(observed.observationLocation).toBe(sensor.observationLocation);expect(repaired.properties.find((item:{id:string})=>item.id===originalProperty.id)).toEqual(originalProperty);
  83  |  await expect(page.getByRole('region',{name:'Add sensor observation'})).toHaveCount(0);await page.screenshot({path:info.outputPath('authored-observation-repair-from-manifest.png')});
  84  | });
  85  | test('Sensor selection traces its measured Property, delete names affected layers, and the tour resets',async({page},info)=>{
  86  |  const fixture=JSON.parse(fs.readFileSync('../examples/apar-instrumented-ahu.json','utf8'));const sensor=fixture.sensors.find((item:{observes:string})=>item.observes==='supply-temp');const equipment=fixture.equipment.find((item:{id:string})=>item.id===sensor.equipment);
  87  |  await page.goto('./#workspace/example/apar-instrumented-ahu?layer=hmi');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});await expect(page.locator('.layer-summary')).toBeVisible({timeout:120000});
  88  |  const node=page.locator(`.native-node[data-target="${sensor.equipment}"]`);await node.focus();await node.press('Enter');const analytics=page.locator('.lineage-uses>div').filter({has:page.getByRole('button',{name:'Analytics',exact:true})});await expect(analytics).toBeVisible();await expect(analytics.locator('.unused')).toHaveCount(0);await expect(page.getByRole('textbox',{name:'External references',exact:true})).toHaveCount(0);
  89  |  const inspector=page.getByRole('complementary',{name:'Selection inspector'});await inspector.getByRole('button',{name:'Delete',exact:true}).click();const dialog=page.getByRole('dialog',{name:'Delete model element'});await expect(dialog).toContainText(equipment.name);await expect(dialog).toContainText('Control');await expect(dialog).toContainText('Analytics');await dialog.getByRole('button',{name:'Cancel deletion',exact:true}).click();
  90  |  const before=(await page.locator('.native-canvas').boundingBox())!.height;await page.getByRole('button',{name:'Explore the layers',exact:true}).click();await expect(page.getByRole('region',{name:'Guided layers tour'})).toBeVisible();expect((await page.locator('.native-canvas').boundingBox())!.height).toBeGreaterThanOrEqual(before-1);
  91  |  await page.getByRole('navigation',{name:'Main navigation'}).getByRole('link',{name:'Learn',exact:true}).click();await page.getByRole('navigation',{name:'Main navigation'}).getByRole('link',{name:'Workspace',exact:true}).click();await expect(page.getByRole('region',{name:'Guided layers tour'})).toHaveCount(0);
  92  |  await page.getByRole('button',{name:'Explore the layers',exact:true}).click();await page.locator('.project-tools>summary').click();await page.getByRole('button',{name:'New project',exact:true}).click();await expect(page.getByRole('region',{name:'Guided layers tour'})).toHaveCount(0);await page.screenshot({path:info.outputPath('new-model-resets-tour.png')});
  93  | });
  94  | test('source-driven APAR minima show actual controller Properties instead of ignored overrides',async({page},info)=>{
  95  |  await page.goto('./#workspace/example/guideline36-two-zone?layer=analytics');const apar=page.getByRole('article',{name:'AHU performance assessment'});await expect(apar).toBeVisible({timeout:120000});await apar.locator('summary').filter({hasText:/^Evaluation context/}).click();
  96  |  for(const id of ['minimumOutdoorFraction','minimumDamperPosition']){const field=apar.locator(`.ace-field:has(label[for="apar-${id}"])`);await expect(field).toContainText('Source-driven');await expect(field.locator('input')).toHaveCount(0);await expect(field.locator('.source-point button').first()).toBeVisible();const sources=await field.locator('.source-point button').evaluateAll(nodes=>nodes.map(node=>({iri:node.getAttribute('data-property-id'),label:node.textContent})));expect(sources.every(item=>item.iri?.startsWith('urn:')&&item.label&&!item.label.includes('urn:'))).toBe(true);}
  97  |  await page.screenshot({path:info.outputPath('source-owned-apar-minima.png')});
  98  | });
  99  | test('a blank model gives each layer its own prerequisite without claiming evaluation',async({page},info)=>{
  100 |  await page.goto('./#workspace/example/apar-instrumented-ahu?layer=hmi');await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue('Instrumented heating/cooling AHU with graph-bound APAR',{timeout:120000});await expect(page.locator('.layer-summary')).toBeVisible({timeout:120000});await page.locator('.project-tools>summary').click();await page.getByRole('button',{name:'New project',exact:true}).click();await expect.poll(async()=>JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}').equipment?.length,{timeout:20000}).toBe(0);
  101 |  for(const [layer,needs] of [['HMI','connected equipment'],['Analytics','observation'],['Simulation','equipment'],['Control','control'],['Brick','model content']] as const){await page.getByRole('tab',{name:new RegExp(`^${layer}`)}).click();const panel=page.locator(`#layer-panel-${layer.toLowerCase()}`);await expect(panel).toContainText(new RegExp(needs,'i'),{timeout:20000});await expect(panel).not.toContainText('evaluation complete');}
  102 |  await page.screenshot({path:info.outputPath('blank-layer-prerequisites.png')});
  103 | });
  104 | test('New project supersedes an example import that is still awaiting its native result',async({page},info)=>{
  105 |  await page.addInitScript(()=>{const Base=window.Worker;let held:(()=>void)|null=null;Object.assign(window,{__heldExample:false,__exampleReply:false,__releaseExample:()=>held?.()});window.Worker=class extends Base{postMessage(message:any){if(message.operation==='migrate_project'&&message.args?.[0]?.includes('Instrumented heating/cooling AHU with graph-bound APAR')){(window as any).__heldExample=true;held=()=>super.postMessage(message);this.addEventListener('message',event=>{if(event.data.id===message.id)(window as any).__exampleReply=true});return}super.postMessage(message)}}});
  106 |  await page.goto('./#workspace/example/apar-instrumented-ahu?layer=hmi');await expect.poll(()=>page.evaluate(()=>(window as any).__heldExample),{timeout:120000}).toBe(true);await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});await page.locator('.project-tools>summary').click();await page.getByRole('button',{name:'New project',exact:true}).click();await expect.poll(async()=>JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}').equipment?.length,{timeout:20000}).toBe(0);await page.evaluate(()=>(window as any).__releaseExample());await expect.poll(()=>page.evaluate(()=>(window as any).__exampleReply),{timeout:20000}).toBe(true);await expect.poll(async()=>JSON.parse(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))??'{}').equipment?.length).toBe(0);await page.screenshot({path:info.outputPath('new-project-wins-pending-example.png')});
  107 | });
  108 | test('a readable equipment rename and reheat deletion update generated control and Undo restores it',async({page},info)=>{
  109 |  await page.goto('./#workspace/example/guideline36-two-zone?layer=control');const card=page.getByRole('article',{name:'Equipment-generated control'}),owners=card.getByRole('combobox',{name:'System or equipment'});await expect(owners).toBeVisible({timeout:120000});const owner=await owners.locator('option').filter({hasText:/Vav 1/i}).first().getAttribute('value');await owners.selectOption(owner!);await expect(card.locator('h3').first()).toContainText('vav reheat');
  110 |  const zoneSensor=page.locator('.native-node[data-target="zone-1-temperature-sensor"]');await zoneSensor.focus();await zoneSensor.press('Enter');await zoneSensor.press('Delete');const sensorDialog=page.getByRole('dialog',{name:'Delete model element'});await expect(sensorDialog).toContainText('Zone 1 Temperature Sensor');await expect(sensorDialog).toContainText('Control');await sensorDialog.getByRole('button',{name:'Delete with dependent records',exact:true}).click();await expect(card.getByRole('button',{name:'Add required observation',exact:true}).first()).toBeVisible({timeout:120000});await expect(card.locator('.required-points').getByRole('button',{name:'Room temperature',exact:true})).toBeVisible();await page.locator('.project-tools>summary').click();await page.getByRole('button',{name:'Undo',exact:true}).click();await expect(card.getByText('Generated · read-only',{exact:true})).toBeVisible({timeout:120000});await page.locator('.project-tools>summary').click();
> 111 |  const terminal=page.locator('.native-frame[data-target="vav-1"]>.native-frame-hit');await terminal.focus();await terminal.press('Enter');const name=page.getByRole('complementary',{name:'Selection inspector'}).getByRole('textbox',{name:'Name',exact:true});await name.fill('East office VAV');await name.press('Tab');await expect(owners.locator('option:checked')).toContainText('East office VAV',{timeout:120000});
      |                                                                                                                                                                                                                                                                                    ^ Error: locator.fill: Test ended.
  112 |  const coil=page.locator('.native-node[data-target="vav-1-reheat"]');await coil.focus();await coil.press('Enter');await coil.press('Delete');const dialog=page.getByRole('dialog',{name:'Delete model element'});await expect(dialog).toContainText('Vav 1 Reheat');await dialog.getByRole('button',{name:'Delete with dependent records',exact:true}).click();await expect(card.locator('h3').first()).toContainText('vav cooling only',{timeout:120000});await expect(card.getByRole('region',{name:'Paused automatic control generation'})).toHaveCount(0);await expect(card.getByText('Generated · read-only',{exact:true})).toBeVisible();await expect(card).not.toContainText('uZonTemResReq');
  113 |  await page.locator('.project-tools>summary').click();await page.getByRole('button',{name:'Undo',exact:true}).click();await expect(card.locator('h3').first()).toContainText('vav reheat',{timeout:120000});await expect(owners.locator('option:checked')).toContainText('East office VAV');await page.screenshot({path:info.outputPath('rename-reheat-delete-undo.png')});
  114 | });
  115 | 
```