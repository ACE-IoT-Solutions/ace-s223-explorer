import {expect,test,type Page} from '@playwright/test';
import {mkdirSync,writeFileSync} from 'node:fs';
import type {TestInfo} from '@playwright/test';
import type {ProjectDocument} from '../../../contracts/generated';

test.setTimeout(180000);
type Rpc={operation:string;args:string[];value:Record<string,unknown>;error?:string};
const ready=(page:Page)=>expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:60000});
async function observe(page:Page){
 await page.addInitScript(()=>{
  const state=globalThis as typeof globalThis&{labRpc:unknown[]};state.labRpc=[];
  const send=Worker.prototype.postMessage,attached=new WeakSet<Worker>();
  Worker.prototype.postMessage=function(this:Worker,message:unknown,...rest:unknown[]){
   if(!attached.has(this)){attached.add(this);const pending=new Map<number,{operation:string;args:string[]}>();
    this.addEventListener('message',event=>{const input=pending.get(event.data.id);if(input){state.labRpc.push({...input,value:event.data.value,error:event.data.error});pending.delete(event.data.id)}});
    Object.defineProperty(this,'__labPending',{value:pending});
   }
   const input=message as {id:number;operation:string;args:string[]};
   if(['compile_project','editor_operation','simulate_from_graph','generate_workspace_layers'].includes(input.operation)){
    (this as Worker&{__labPending:Map<number,unknown>}).__labPending.set(input.id,{operation:input.operation,args:input.args});
   }
   return Reflect.apply(send,this,[message,...rest]);
  };
 });
}
async function calls(page:Page,operation:string):Promise<Rpc[]>{return page.evaluate(op=>(globalThis as typeof globalThis&{labRpc:Rpc[]}).labRpc.filter(row=>row.operation===op),operation)}
async function latest(page:Page,operation:string){const rows=await calls(page,operation);expect(rows.length).toBeGreaterThan(0);return rows.at(-1)!}
async function open(page:Page){await observe(page);await page.goto('./#workspace/example/apar-instrumented-ahu?layer=simulation');await ready(page);await expect(page.locator('.simulation-panel [role=status]').first()).toHaveText('Simulation complete',{timeout:120000});await expect.poll(async()=>(await calls(page,'simulate_from_graph')).length).toBeGreaterThan(0)}
async function layer(page:Page,name:string){await page.getByRole('tab',{name:new RegExp(`^${name}`)}).click()}
async function selectRecord(page:Page,id:string){
 const search=page.getByRole('searchbox',{name:'Find model element',exact:true});
 if(!await search.isVisible())await page.getByRole('button',{name:'Inspector',exact:true}).click();
 const label=id==='sensor'?'Supply air temperature sensor':'Supply air temperature';await search.fill(label);await page.locator('.model-records button').filter({has:page.getByText(label,{exact:true})}).first().click();
}
async function mutation(page:Page,action:()=>Promise<unknown>){const count=(await calls(page,'editor_operation')).length;await action();await expect.poll(async()=>(await calls(page,'editor_operation')).length,{timeout:60000}).toBeGreaterThan(count);await ready(page);const row=await latest(page,'editor_operation');expect(row.error).toBeUndefined();expect(row.value.applied).toBe(true);return row.value.document as ProjectDocument}
const inputDocument=(rpc:Rpc)=>JSON.parse(rpc.args[0]) as ProjectDocument;
async function receipt(info:TestInfo,name:string,value:unknown){mkdirSync(info.outputDir,{recursive:true});const path=info.outputPath(`${name}.json`);writeFileSync(path,JSON.stringify(value,null,2)+'\n');await info.attach(name,{path,contentType:'application/json'})}
async function nativeLayers(page:Page,previous:number){await expect.poll(async()=>(await calls(page,'generate_workspace_layers')).length,{timeout:120000}).toBeGreaterThan(previous);return (await latest(page,'generate_workspace_layers')).value}
async function waitSimulation(page:Page,count:number){await expect.poll(async()=>(await calls(page,'simulate_from_graph')).length,{timeout:120000}).toBeGreaterThan(count);await expect(page.locator('.simulation-panel [role=status]').first()).toHaveText('Simulation complete',{timeout:120000});const row=await latest(page,'simulate_from_graph');expect(row.error).toBeUndefined();expect(row.value.result).toBeTruthy();return row}
function result(rpc:Rpc){return rpc.value.result as {samples:Array<{propertyValues:Record<string,number>}>}}
function coverage(artifact:Record<string,unknown>,id:string){return (artifact.layers as Array<{id:string;coverage:{supported:number;total:number;missing:Array<{iri:string;reason:string}>}}>).find(layer=>layer.id===id)!.coverage}

test('C15 lab moves the actual Sensor observation interface, inspects native effects and restores it',async({page},info)=>{
 await open(page);const initial=inputDocument(await latest(page,'compile_project')),beforeLayers=(await latest(page,'generate_workspace_layers')).value;
 await selectRecord(page,'sensor');const inspector=page.getByRole('complementary',{name:'Selection inspector',exact:true});
 await inspector.locator('.related-records button').filter({hasText:/sat-sensor|observation/i}).first().click();
 const location=inspector.getByRole('combobox',{name:'Measurement location',exact:true});await expect(location).toHaveValue('ahu:supply-air-out');
 const layerCount=(await calls(page,'generate_workspace_layers')).length;const changed=await mutation(page,()=>location.selectOption('ahu:return-air-in'));
 expect(changed.sensors.find(s=>s.id==='sat-sensor')?.observationLocation).toBe('ahu:return-air-in');
 const baseline=JSON.parse((await latest(page,'editor_operation')).args[0]).document as ProjectDocument;const restored=structuredClone(changed);restored.sensors.find(s=>s.id==='sat-sensor')!.observationLocation='ahu:supply-air-out';expect(restored).toEqual(baseline);
 for(const name of ['HMI','Analytics','Control']){await layer(page,name);await expect(page.locator('.layer-header')).toBeVisible()}
 const native=await latest(page,'editor_operation'),generated=await nativeLayers(page,layerCount);expect(coverage(generated,'hmi').missing.some(item=>item.iri.endsWith(':supply-temp')&&item.reason.includes('physical owner binding'))).toBe(true);expect(coverage(generated,'analytics').supported).toBeLessThan(coverage(beforeLayers,'analytics').supported);expect(coverage(generated,'control')).toEqual(coverage(beforeLayers,'control'));await receipt(info,'native-observation-edit',{diagnostics:native.value.diagnostics,observation:changed.sensors.find(s=>s.id==='sat-sensor'),beforeSemantic:beforeLayers.semantic,beforeLayers:beforeLayers.layers,semantic:generated.semantic,layers:generated.layers});
 await page.getByRole('button',{name:'Undo',exact:true}).click();await ready(page);await expect(location).toHaveValue('ahu:supply-air-out');
});

test('C15 lab removes only hasSetpoint and restores the native relationship',async({page},info)=>{
 await open(page);const initial=inputDocument(await latest(page,'compile_project')),beforeLayers=(await latest(page,'generate_workspace_layers')).value;
 await selectRecord(page,'supply-temp');const inspector=page.getByRole('complementary',{name:'Selection inspector',exact:true});
 const setpoint=inspector.getByRole('combobox',{name:'Setpoint',exact:true});await expect(setpoint).toHaveValue('supply-temp-setpoint');
 const layerCount=(await calls(page,'generate_workspace_layers')).length;const changed=await mutation(page,()=>setpoint.selectOption(''));
 expect(changed.properties.find(p=>p.id==='supply-temp')?.setpoint??null).toBeNull();expect(changed.properties.some(p=>p.id==='supply-temp-setpoint')).toBe(true);
 const baseline=JSON.parse((await latest(page,'editor_operation')).args[0]).document as ProjectDocument;const restored=structuredClone(changed);restored.properties.find(p=>p.id==='supply-temp')!.setpoint='supply-temp-setpoint';expect(restored).toEqual(baseline);
 await layer(page,'Analytics');await expect(page.locator('.apar-panel')).toContainText(/setpoint|required|missing/i,{timeout:120000});
 const generated=await nativeLayers(page,layerCount);expect(coverage(generated,'analytics').missing.some(item=>item.reason==='Setpoint: expected one semantic property; found 0')).toBe(true);expect(coverage(generated,'control')).toEqual(coverage(beforeLayers,'control'));await receipt(info,'native-setpoint-edit',{before:initial.properties.find(p=>p.id==='supply-temp'),after:changed.properties.find(p=>p.id==='supply-temp'),beforeSemantic:beforeLayers.semantic,beforeLayers:beforeLayers.layers,semantic:generated.semantic,layers:generated.layers,fdd:generated.fdd});
 await page.getByRole('button',{name:'Undo',exact:true}).click();await ready(page);await expect(setpoint).toHaveValue('supply-temp-setpoint');
});

test('C15 lab edits only the PI parameter and changes the actual simulated response',async({page},info)=>{
 await open(page);const initial=inputDocument(await latest(page,'compile_project')),before=await latest(page,'simulate_from_graph');
 await layer(page,'Control');await page.getByRole('button',{name:'Open control authoring',exact:true}).click();await ready(page);
 const pi=page.locator('.control-node[data-target="cooling-pi"] .control-block');await pi.focus();await pi.press('Enter');
 const gain=page.getByRole('spinbutton',{name:'k real',exact:true});await expect(gain).toHaveValue('0.05');
 const count=(await calls(page,'simulate_from_graph')).length;
 const changed=await mutation(page,()=>gain.fill('0.1'));
 expect(changed.functionBlocks.find(f=>f.id==='cooling-pi')?.parameters?.k).toEqual({type:'real',value:0.1});
 const baseline=JSON.parse((await latest(page,'editor_operation')).args[0]).document as ProjectDocument;const restored=structuredClone(changed);restored.functionBlocks.find(f=>f.id==='cooling-pi')!.parameters=initial.functionBlocks.find(f=>f.id==='cooling-pi')!.parameters;expect(restored).toEqual(baseline);
 await layer(page,'Simulation');const after=await waitSimulation(page,count);expect(result(after).samples).not.toEqual(result(before).samples);
 await receipt(info,'native-pi-response',{before:result(before).samples.slice(0,5),after:result(after).samples.slice(0,5),firstChangedIndex:result(before).samples.findIndex((sample,index)=>JSON.stringify(sample)!==JSON.stringify(result(after).samples[index])),exactParameterDelta:true});
 await page.getByRole('button',{name:'Undo',exact:true}).click();await ready(page);
});

test('C15 lab changes only the simulation request and retains identical RDF/model identity',async({page},info)=>{
 await open(page);const before=await latest(page,'simulate_from_graph'),editCount=(await calls(page,'editor_operation')).length;
 await page.getByText('Air boundary and path assumptions',{exact:true}).first().click();
 const outdoor=page.getByRole('spinbutton',{name:'Outdoor air (°C)',exact:true});const original=await outdoor.inputValue();const count=(await calls(page,'simulate_from_graph')).length;
 await outdoor.fill(String(Number(original)+10));const after=await waitSimulation(page,count);
 expect(after.args[0]).toBe(before.args[0]);expect((await calls(page,'editor_operation')).length).toBe(editCount);
 const beforeRequest=JSON.parse(before.args[1]),afterRequest=JSON.parse(after.args[1]);expect(afterRequest.outdoorAirC).toBe(beforeRequest.outdoorAirC+10);afterRequest.outdoorAirC=beforeRequest.outdoorAirC;expect(afterRequest).toEqual(beforeRequest);
 expect(result(after).samples).not.toEqual(result(before).samples);
 const paired=page.locator('.loop-trends article').filter({has:page.locator('button[data-property-id="urn:pid:apar-instrumented-ahu:entity:supply-temp"]')});await expect(paired).toBeVisible();await expect(paired.getByRole('img')).toHaveCount(1);await expect(paired.locator('svg [data-series-label]')).toHaveCount(2);await expect(paired.locator('svg polyline')).toHaveCount(2);
 const pair=((after.value.result as {pairedTrends:Array<{measuredProperty:string;setpointProperty:string;unit:string;samples:Array<{measured:number|null;setpoint:number|null}>}>}).pairedTrends).find(item=>item.measuredProperty==='urn:pid:apar-instrumented-ahu:entity:supply-temp');expect(pair?.setpointProperty).toBe('urn:pid:apar-instrumented-ahu:entity:supply-temp-setpoint');expect(pair?.samples.length).toBe(result(after).samples.length);expect(pair?.samples.every(sample=>sample.setpoint===13)).toBe(true);
 await receipt(info,'native-shared-scale-pair',pair);
 await page.getByText('All property traces and conservation balances',{exact:true}).click();const desired=page.locator('.property-trace[data-property$=":supply-temp-setpoint"]');await expect(desired).toBeVisible();await expect(desired).toContainText('13.000 to 13.000');expect(result(after).samples.every(sample=>sample.propertyValues['urn:pid:apar-instrumented-ahu:entity:supply-temp-setpoint']===13)).toBe(true);
 await receipt(info,'native-request-delta',{before:beforeRequest,outdoorAirC:beforeRequest.outdoorAirC+10,sameDataset:true,authoredEdits:0,beforeSamples:result(before).samples.slice(0,5),afterSamples:result(after).samples.slice(0,5)});
 const restoreCount=(await calls(page,'simulate_from_graph')).length;await outdoor.fill(original);await expect(outdoor).toHaveValue(original);const restored=await waitSimulation(page,restoreCount);expect(result(restored).samples).toEqual(result(before).samples);
});

test('C16 terminal lab removes the real Zone 1 Sensor and recreates its native required observation',async({page},info)=>{
 await observe(page);await page.goto('./#workspace/example/guideline36-two-zone?layer=control');await ready(page);
 const generated=page.getByRole('article',{name:'Equipment-generated control'});await expect(generated).toContainText('Generated · read-only',{timeout:120000});
 await generated.getByRole('combobox',{name:'System or equipment'}).selectOption('urn:pid:guideline36-two-zone:entity:vav-1');
 const search=page.getByRole('searchbox',{name:'Find model element',exact:true});if(!await search.isVisible())await page.getByRole('button',{name:'Inspector',exact:true}).click();
 await search.fill('Zone 1 Temperature Sensor');await page.locator('.model-records button').filter({has:page.getByText('Zone 1 Temperature Sensor',{exact:true})}).click();await ready(page);
 const inspector=page.getByRole('complementary',{name:'Selection inspector',exact:true});await expect(inspector.locator('.native-source')).toHaveText('urn:pid:guideline36-two-zone:entity:zone-1-temperature-sensor');
 await inspector.getByRole('button',{name:'Delete',exact:true}).click();const dialog=page.getByRole('dialog',{name:'Delete model element',exact:true});await expect(dialog).toContainText('Affected layers:');
 await dialog.getByRole('button',{name:'Delete with dependent records',exact:true}).click();await expect(dialog).toBeHidden();
 await expect(generated.getByText('Needs model',{exact:true})).toBeVisible({timeout:120000});await expect(generated.getByRole('region',{name:'Paused automatic control generation'})).toBeVisible();
 await generated.getByRole('button',{name:'Add required observation',exact:true}).first().click();const form=page.getByRole('region',{name:'Add sensor observation',exact:true});
 await form.getByRole('combobox',{name:'Sensor class',exact:true}).selectOption('temperature-sensor');await form.getByRole('combobox',{name:'Observed property',exact:true}).selectOption('zone-1-temperature');await expect(form.getByRole('combobox',{name:'Measurement location',exact:true})).toHaveValue('zone-1');
 await form.getByRole('button',{name:'Create sensor observation',exact:true}).click();await ready(page);await expect(generated.getByText('Generated · read-only',{exact:true})).toBeVisible({timeout:120000});await expect(generated.getByText('Needs model',{exact:true})).toHaveCount(0);
 const recreated=(await latest(page,'editor_operation')).value.document as ProjectDocument;const observation=recreated.sensors.find(sensor=>sensor.observes==='zone-1-temperature');expect(observation?.observationLocation).toBe('zone-1');
 const refreshed=(await latest(page,'compile_project')).value.document as ProjectDocument;const generatedOwner=refreshed.generatedControls?.find(owner=>owner.owner==='urn:pid:guideline36-two-zone:entity:vav-1');expect(generatedOwner?.functionIds.length).toBeGreaterThan(0);expect(generatedOwner?.detached).toBe(false);await receipt(info,'native-terminal-sensor-recovery',{observation,generatedOwner});
});

test('A30 internal Property lineage links to the actual native Function consumer',async({page},info)=>{
 await open(page);const property='urn:pid:apar-instrumented-ahu:entity:heating-setpoint',consumer='urn:pid:apar-instrumented-ahu:entity:heating-pi-hold';
 const search=page.getByRole('searchbox',{name:'Find model element',exact:true});if(!await search.isVisible())await page.getByRole('button',{name:'Inspector',exact:true}).click();
 await search.fill('Heating setpoint');await page.locator('.model-records button').filter({has:page.getByText('Heating setpoint',{exact:true})}).click();await ready(page);
 const generated=(await latest(page,'generate_workspace_layers')).value;
 const entry=(generated.lineage as Array<{iri:string;uses:Array<{layer:string;role:string;target:string}>}>).find(item=>item.iri===property);expect(entry?.uses.some(use=>use.layer==='control'&&use.target===consumer)).toBe(true);
 const link=page.locator(`.lineage-panel button[data-source-id="${consumer}"]`);await expect(link).toBeVisible();await link.click();await ready(page);
 await expect(page.getByRole('complementary',{name:'Selection inspector',exact:true}).locator('.native-source')).toHaveText(consumer);
 await receipt(info,'native-internal-consumer-lineage',entry);
});
