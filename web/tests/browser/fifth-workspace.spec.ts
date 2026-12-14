import {expect,test,type Page} from '@playwright/test';
test.setTimeout(180000);
const ready=(page:Page)=>expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:60000});
async function open(page:Page){await page.goto('./#workspace/example/apar-instrumented-ahu');await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue('Instrumented heating/cooling AHU with graph-bound APAR',{timeout:120000});await ready(page);await expect(page.getByRole('region',{name:'Layer model and context'})).toContainText('Uses from the model:',{timeout:120000})}
async function layer(page:Page,name:string){await page.getByRole('tab',{name:new RegExp(`^${name}`)}).click()}

test('one workspace keeps the model visible while all default layers run without input JSON',async({page},info)=>{
 await page.addInitScript(()=>{const state=globalThis as typeof globalThis&{workspaceOperations:string[]};state.workspaceOperations=[];const send=Worker.prototype.postMessage;Worker.prototype.postMessage=function(this:Worker,message:unknown,...rest:unknown[]){if(message&&typeof message==='object'&&'operation' in message)state.workspaceOperations.push(String(message.operation));return Reflect.apply(send,this,[message,...rest])}});
 await open(page);
 await expect(page.getByRole('region',{name:'Persistent S223 model'})).toBeVisible();
 await expect(page.getByRole('tablist',{name:'Model layers'}).getByRole('tab')).toHaveCount(6);
 await expect(page.locator('.graphics-panel .spatial-reading[data-quality="good"]').first()).toBeVisible({timeout:120000});
 await layer(page,'Analytics');await expect(page.locator('.apar-panel [role="status"]')).toHaveText('APAR evaluation complete',{timeout:120000});
 expect(await page.locator('.apar-results li').filter({has:page.getByText('Applicable',{exact:true})}).count()).toBeGreaterThan(0);
 await layer(page,'Control');await expect(page.locator('.control-simulation [role="status"]')).toHaveText('Control execution complete',{timeout:120000});
 await expect(page.locator('#layer-panel-control textarea')).toHaveCount(0);
 await layer(page,'Simulation');await expect(page.locator('.simulation-panel [role="status"]').first()).toHaveText('Simulation complete',{timeout:120000});
 await expect(page.locator('#layer-panel-simulation textarea')).toHaveCount(0);
 await expect(page.getByRole('region',{name:'Persistent S223 model'})).toBeVisible();
 expect(await page.evaluate(()=>document.documentElement.scrollHeight)).toBeLessThan(1900);
 expect(page.workers().filter(worker=>worker.url().includes('engine.worker')).length).toBeLessThanOrEqual(2);
 await page.screenshot({path:info.outputPath('model-and-simulation-workspace.png'),fullPage:true});
 const operations=()=>page.evaluate(()=>(globalThis as typeof globalThis&{workspaceOperations:string[]}).workspaceOperations);expect((await operations()).filter(name=>name==='generate_workspace_layers').length).toBeGreaterThan(0);expect((await operations()).filter(name=>name==='generate_workspace_stages')).toHaveLength(0);await page.locator('.generation-stages>summary').click();await expect(page.locator('.generation-stages>[role=status]')).toHaveText('Baseline and context comparison ready',{timeout:120000});expect(await page.locator('.generation-stages>section').count()).toBeGreaterThan(1);expect((await operations()).filter(name=>name==='generate_workspace_stages')).toHaveLength(1);
});

test('one Property selection and label follow HMI, analytics, control, Brick and RDF',async({page},info)=>{
 await open(page);
 const reading=page.locator('.graphics-panel .binding-list li[data-property-id$=":supply-temp"]').first();await expect(reading).toBeAttached({timeout:60000});
 const iri=(await reading.getAttribute('data-property-id'))!;await reading.click();
 await expect(page.locator('.lineage-panel')).toContainText('Supply air temperature');
 for(const name of ['Analytics','Control','Brick','RDF']){
  await layer(page,name);await expect(page.locator('.lineage-panel')).toContainText('Supply air temperature');
  await expect(page.locator('.native-source')).toHaveText(iri);
 }
 await expect(page.locator('#layer-panel-rdf .rdf-reference:visible').filter({hasText:/supply-temp/}).first()).toBeVisible();
 const inspector=page.getByRole('complementary',{name:'Selection inspector',exact:true});
 const name=inspector.getByRole('textbox',{name:'Name',exact:true});await name.fill('Shared supply measurement');await name.blur();await ready(page);
 await expect(page.locator('.lineage-panel')).toContainText('Shared supply measurement',{timeout:120000});
 for(const label of ['HMI','Analytics','Control']){await layer(page,label);if(label==='Analytics')await page.locator('.apar-panel').getByText('Points read from the model',{exact:true}).click();const actual=label==='HMI'?page.locator(`.graphics-panel .binding-list li[data-property-id="${iri}"] strong`).first():label==='Analytics'?page.locator(`.apar-panel .model-bindings [data-property-id="${iri}"]`).first():page.locator(`#layer-panel-control .binding-table [data-property-id="${iri}"]`).first();await expect(actual).toHaveText('Shared supply measurement',{timeout:120000});await actual.scrollIntoViewIfNeeded();await expect(actual).toBeVisible()}
 await page.screenshot({path:info.outputPath('shared-property-lineage.png'),fullPage:true});
});

test('deletion previews affected layers and local sensor creation requires real selections',async({page})=>{
 await open(page);
 const fan=page.locator('.native-node[data-target="fan"]');await fan.focus();await fan.press('Delete');
 const dialog=page.getByRole('dialog',{name:'Delete model element',exact:true});await expect(dialog).toBeVisible();await expect(dialog).toContainText('Affected layers:');await expect(fan).toHaveCount(1);await dialog.getByRole('button',{name:'Cancel deletion'}).click();
 await page.getByRole('button',{name:'Add sensor observation',exact:true}).click();const form=page.getByRole('region',{name:'Add sensor observation',exact:true});
 await expect(form.getByRole('button',{name:'Create sensor observation',exact:true})).toBeDisabled();
 await form.getByRole('combobox',{name:'Sensor class',exact:true}).selectOption('temperature-sensor');
 await expect(form.getByRole('button',{name:'Create sensor observation',exact:true})).toBeDisabled();
});

test('bound Property labels fit their native control rows without overlapping',async({page},info)=>{
 await open(page);await layer(page,'Control');await page.getByRole('button',{name:'Open control authoring',exact:true}).click();
 await ready(page);await expect(page.locator('.control-node').first()).toBeAttached();
 const collisions=await page.locator('.control-node').evaluateAll(nodes=>nodes.flatMap(node=>{
  const body=(node.querySelector('.control-block') as SVGGraphicsElement).getBBox(),texts=Array.from(node.querySelectorAll<SVGTextElement>('.control-port text'));
  const boxes=texts.map(text=>({label:text.textContent??'',box:text.getBBox()}));const errors:string[]=[];
  for(let i=0;i<boxes.length;i++){
   const a=boxes[i]!;if(a.box.x<body.x||a.box.x+a.box.width>body.x+body.width||a.box.y<45||a.box.y+a.box.height>body.y+body.height)errors.push(`outside: ${a.label}`);
   for(const b of boxes.slice(i+1))if(a.box.x<b.box.x+b.box.width&&a.box.x+a.box.width>b.box.x&&a.box.y<b.box.y+b.box.height&&a.box.y+a.box.height>b.box.y)errors.push(`overlap: ${a.label} / ${b.label}`);
  }
  return errors;
 }));
 expect(collisions).toEqual([]);
 expect(await page.locator('.control-port[aria-label*="Supply air temperature"]').count()).toBeGreaterThan(0);
 await page.screenshot({path:info.outputPath('readable-control-property-labels.png'),fullPage:true});
});

test('supported two-zone model exposes real generated sequences, requests and read-only source control',async({page},info)=>{
 const started=Date.now();await page.goto('./#workspace/example/guideline36-two-zone?layer=control');await ready(page);const editorReadyMs=Date.now()-started;expect(editorReadyMs).toBeLessThan(10000);await expect(page.locator('.blocked-routes')).toHaveCount(0);
 const generated=page.getByRole('article',{name:'Equipment-generated control'});
 await expect(generated).toContainText('Generated · read-only',{timeout:15000});const generatedReadyMs=Date.now()-started;expect(generatedReadyMs).toBeLessThan(20000);await info.attach('default-startup-timing',{body:JSON.stringify({editorReadyMs,generatedReadyMs}),contentType:'application/json'});
 await expect(generated).toContainText('Buildings 15');
 const requestPath=page.locator('.native-request-path[data-connection-iri]').first();await expect(requestPath).toBeVisible({timeout:120000});const connectionIri=(await requestPath.getAttribute('data-connection-iri'))!;expect(connectionIri).toMatch(/^urn:/);await expect(page.locator(`.native-connection[data-source-id="${connectionIri}"] .native-connection-path`).first()).toHaveAttribute('points',(await requestPath.getAttribute('points'))!);await expect(page.locator('.native-request-reading[data-live-value]').first()).toBeVisible({timeout:120000});
 await generated.getByText('Source sequence structure · reusable blocks',{exact:true}).click();await expect(generated.locator('.shared-cxf-diagram .cdl-node').first()).toBeVisible({timeout:120000});
 const owners=generated.getByRole('combobox',{name:'System or equipment'});const ahu=await owners.locator('option').filter({hasText:/AHU/}).first().getAttribute('value');expect(ahu).toBeTruthy();await owners.selectOption(ahu!);
 await expect(generated.getByRole('button',{name:'Open generated block diagram'})).toBeEnabled();
 await generated.getByRole('button',{name:'Open generated block diagram'}).click();
 const sourceCanvas=generated.locator('.source-control-browser .shared-cxf-diagram');
 await expect(sourceCanvas.locator(':scope > p[role=status]')).toHaveText('CDL diagram ready',{timeout:120000});
 expect(await sourceCanvas.locator('.cdl-node').count()).toBeGreaterThan(0);expect(await sourceCanvas.locator('.cdl-wire-layer path').count()).toBeGreaterThan(0);
 const bindingDetails=generated.locator('.source-model-bindings');await bindingDetails.locator('summary').click();const boundPort=bindingDetails.locator('button[data-property-id]').first();const boundIri=(await boundPort.getAttribute('data-property-id'))!;await boundPort.click();await expect(page.locator('.native-source')).toHaveText(boundIri);
 await sourceCanvas.getByRole('button',{name:'Open composite ↗'}).first().click();await expect(sourceCanvas.getByRole('button',{name:'Back',exact:true})).toBeVisible();await sourceCanvas.getByRole('button',{name:'Back',exact:true}).click();

 const dimensions=await page.evaluate(()=>({width:document.documentElement.scrollWidth,height:document.documentElement.scrollHeight,viewportHeight:innerHeight}));await info.attach('workspace-dimensions',{body:JSON.stringify(dimensions),contentType:'application/json'});expect(dimensions.height).toBeLessThan(1900);
 await page.screenshot({path:info.outputPath('native-generated-controls-readonly.png')});
});

test('detaching actual generated control enables authored control editing',async({page},info)=>{
 await page.goto('./#workspace/example/guideline36-two-zone?layer=control');await ready(page);
 const generated=page.getByRole('article',{name:'Equipment-generated control'});await expect(generated).toContainText('Generated · read-only',{timeout:120000});const owners=generated.getByRole('combobox',{name:'System or equipment'}),ahu=await owners.locator('option').filter({hasText:/AHU/}).first().getAttribute('value');await owners.selectOption(ahu!);
 await generated.getByRole('button',{name:'Open primitive Functions in editor'}).click();const primitive=page.getByRole('combobox',{name:'Primitive Function',exact:true});await expect(primitive).toBeVisible({timeout:60000});await primitive.selectOption((await primitive.locator('option').nth(1).getAttribute('value'))!);await ready(page);await expect(page.locator('.control-node[data-read-only="true"]').first()).toBeAttached({timeout:60000});const locked=page.locator('.control-node[data-read-only="true"]').first(),lockedPosition=await locked.getAttribute('transform');await locked.locator('.control-block').focus();await locked.locator('.control-block').press('ArrowRight');await expect(locked).toHaveAttribute('transform',lockedPosition!);
 await generated.getByRole('button',{name:'Detach for editing'}).click();await expect(generated).toContainText('Authored · detached',{timeout:120000});await expect(generated.getByRole('button',{name:'Detach for editing'})).toHaveCount(0);const node=page.locator('.control-node[data-read-only="false"]').first();await expect(node).toBeAttached({timeout:60000});await expect(page.getByRole('button',{name:'Add sensor observation',exact:true})).toBeEnabled({timeout:60000});const before=await node.getAttribute('transform');await node.locator('.control-block').focus();await node.locator('.control-block').press('ArrowRight');await expect(node).not.toHaveAttribute('transform',before!,{timeout:60000});await page.screenshot({path:info.outputPath('native-generated-controls-detached.png')});
});

test('AHU Guideline 36 and APAR consume the same actual Property identities with separate condition evidence',async({page})=>{
 await open(page);await layer(page,'Analytics');
 const guideline=page.getByRole('article',{name:'Guideline 36 AHU fault assessment'});
 await expect(guideline.getByRole('status')).toHaveText('Guideline 36 AHU evaluation complete',{timeout:120000});
 await expect(guideline.locator('.conditions>li')).toHaveCount(15);
 await guideline.getByText('Inputs shared with the model and APAR',{exact:true}).click();
 const guidelineIds=await guideline.locator('[data-property-id]').evaluateAll(nodes=>nodes.map(node=>node.getAttribute('data-property-id')));
 const aparIds=await page.locator('.apar-panel .model-bindings [data-property-id]').evaluateAll(nodes=>nodes.map(node=>node.getAttribute('data-property-id')));
 const shared=guidelineIds.find(iri=>iri&&aparIds.includes(iri));expect(shared).toBeTruthy();
 await guideline.locator(`[data-property-id="${shared}"]`).first().click();await expect(page.locator('.native-source')).toHaveText(shared!);
 await expect(guideline).toContainText('Guideline 36-2021');await expect(page.locator('.apar-panel')).toContainText('NIST TN1924');
 await expect(guideline.locator('textarea')).toHaveCount(0);
});

test('deleting a bound Property cascades explicitly while surviving HMI and Brick remain usable',async({page})=>{
 await open(page);const binding=page.locator('.graphics-panel .binding-list li[data-property-id$=":supply-temp"]').first();await binding.click();
 const inspector=page.getByRole('complementary',{name:'Selection inspector',exact:true});await inspector.getByRole('button',{name:'Delete',exact:true}).click();
 const dialog=page.getByRole('dialog',{name:'Delete model element',exact:true});await expect(dialog).toContainText('Control');await dialog.getByRole('button',{name:'Delete with dependent records',exact:true}).click();await expect(dialog).toBeHidden();
 await expect(page.locator('.graphics-panel .binding-list li[data-property-id$=":supply-temp"]')).toHaveCount(0,{timeout:120000});await expect(page.locator('.graphics-panel .generated-svg svg')).toBeVisible();
 expect(await page.locator('.layer-tabs .layer-change').count()).toBeGreaterThan(0);
 await layer(page,'Brick');await expect(page.locator('#layer-panel-brick .native-brick-canvas')).toBeVisible();
 await layer(page,'Control');await expect(page.locator('.layer-header')).toContainText(/missing|prerequisite/i);
});

test('blank layers offer model actions and keep sensor creation guarded',async({page})=>{
 await open(page);await page.getByRole('button',{name:'New project',exact:true}).click();await ready(page);
 for(const name of ['HMI','Analytics','Simulation','Control','Brick','RDF']){
  await layer(page,name);await expect(page.locator('.layer-header').getByRole('button',{name:'Add model equipment',exact:true})).toBeVisible({timeout:120000});
 }
 await page.locator('.layer-header').getByRole('button',{name:'Add model equipment',exact:true}).click();await expect(page.locator('.native-palette')).toBeVisible();
});

test('the guided tour runs actual physics and marks a native sensor-bias experiment on the HMI',async({page},info)=>{
 await page.goto('./#workspace/example/guideline36-two-zone?layer=control');await ready(page);await expect(page.getByRole('article',{name:'Equipment-generated control'})).toContainText('Generated · read-only',{timeout:60000});await page.getByRole('button',{name:'Explore the layers',exact:true}).click();const tour=page.getByRole('region',{name:'Guided layers tour'});
 await expect(page.getByRole('region',{name:'Generated layers'})).toBeHidden();
 for(let index=0;index<3;index++)await tour.getByRole('button',{name:'Continue',exact:true}).click();
 await tour.getByRole('button',{name:'Add numbers and run simulation',exact:true}).click();
 await expect(page.locator('.simulation-panel [role=status]').first()).toHaveText('Simulation complete',{timeout:120000});await expect(page.locator('.apar-panel [role=status]')).toHaveText('APAR evaluation complete',{timeout:120000});expect(await page.locator('.apar-results li').filter({has:page.getByText('Applicable',{exact:true})}).count()).toBeGreaterThan(0);
 await tour.getByRole('button',{name:'Continue',exact:true}).click();await expect(page.locator('.control-simulation [role=status]')).toHaveText('Control execution complete',{timeout:120000});await tour.getByRole('button',{name:'Continue',exact:true}).click();
 const target=tour.getByRole('combobox',{name:'Tour fault target',exact:true});const value=await target.locator('option').filter({hasText:/Supply air temperature.*temperatureSensorBiasC/}).first().getAttribute('value');expect(value).toBeTruthy();await target.selectOption(value!);await tour.getByRole('button',{name:'Run tour fault',exact:true}).click();await expect(tour.getByRole('status')).toContainText('Fault experiment complete',{timeout:120000});await expect(page.locator('.apar-panel [role=status]')).toHaveText('APAR evaluation complete',{timeout:120000});await expect.poll(()=>page.locator('.apar-results li.fault').count(),{timeout:120000}).toBeGreaterThan(0);
 await tour.getByRole('button',{name:'Finish tour',exact:true}).click();await layer(page,'Analytics');await page.locator('.apar-results li.fault').first().scrollIntoViewIfNeeded();await page.screenshot({path:info.outputPath('native-sensor-bias-apar-fault-evidence.png')});await layer(page,'HMI');const flagged=page.locator('.binding-list li[data-property-id$=":supply-temp"] [data-tone="danger"],.binding-list li[data-property-id$=":supply-temp"][data-quality="fault-injected"]').first();await expect(flagged).toBeVisible({timeout:120000});await flagged.scrollIntoViewIfNeeded();await page.screenshot({path:info.outputPath('native-sensor-bias-reading-quality.png')});
});
