// Real deployed-module ABI/performance witness for the complete generated default.
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {createHash,webcrypto} from 'node:crypto';
import {performance} from 'node:perf_hooks';
import init,{compile_project,editor_state,editor_operation,generate_workspace_layers,generate_workspace_stages,guideline36_from_graph,guideline36_source_diagram} from '../web/pkg/s223_wasm.js';
if(!globalThis.crypto)globalThis.crypto=webcrypto;
const output=process.argv[2]??'verification/fifth-pass/default-wasm';fs.mkdirSync(output,{recursive:true});
const bytes=fs.readFileSync(new URL('../web/pkg/s223_wasm_bg.wasm',import.meta.url));await init({module_or_path:bytes});
const input=fs.readFileSync(new URL('../examples/guideline36-two-zone.json',import.meta.url),'utf8');
let start=performance.now();const state=JSON.parse(editor_state(input,'','false'));const editorMs=performance.now()-start;
assert.equal(state.controls.nodes.length,0);assert.ok(state.nodes.length>10);assert.deepEqual(state.diagnostics,[]);assert.ok(state.lines.every(line=>line.path),'every physical/observation route remains visible');
start=performance.now();const compiled=JSON.parse(compile_project(input));const compileMs=performance.now()-start;
assert.equal(compiled.semantic.complete,true);assert.equal(compiled.semantic.applicable,true);assert.equal(compiled.semantic.conforms,true);assert.equal(compiled.semantic.issues.length,0);assert.ok(compiled.dataset);
start=performance.now();const artifacts=JSON.parse(generate_workspace_layers(compiled.dataset,''));const generationMs=performance.now()-start;
for(const key of ['scene','svg','brick','fdd','cdl'])assert.ok(artifacts[key],`${key}: ${JSON.stringify(artifacts.diagnostics)}`);
assert.deepEqual(artifacts.stages,[]);
const functionResources=artifacts.layers.find(layer=>layer.id==='control').implementation.filter(resource=>resource.role==='Function implementation');
assert.equal(functionResources.length,JSON.parse(input).functionBlocks.length);
for(const resource of functionResources)assert.ok(!/^(urn:|https?:\/\/)/.test(resource.label),`Function title is readable: ${resource.label}`);
for(const entry of artifacts.lineage)for(const use of entry.uses.filter(use=>use.layer==='control'))assert.ok(!/urn:|https?:\/\//.test(use.role),`Control use role is readable: ${use.role}`);
const sharedSetpoint='urn:pid:guideline36-two-zone:entity:supply-temp-setpoint';
for(const [id,port] of [['g36.vav-1.vav-reheat.convert.TSupSet.offset','u'],['g36.vav-2.vav-reheat.convert.TSupSet.offset','u']]){
 const target=`urn:pid:guideline36-two-zone:entity:${id}`;
 assert.ok(artifacts.cdl.bindings.some(b=>b.propertyId===sharedSetpoint&&b.functionId===target&&b.portName===port&&b.direction==='internal-input'));
 assert.ok(artifacts.lineage.find(e=>e.iri===sharedSetpoint).uses.some(u=>u.layer==='control'&&u.target===target));
}

start=performance.now();const stages=JSON.parse(generate_workspace_stages(compiled.dataset));const stagesMs=performance.now()-start;
assert.ok(stages.stages.length>1,'actual native model/context stages');
start=performance.now();const sourceCanvas=JSON.parse(guideline36_source_diagram('vav-reheat',JSON.parse(fs.readFileSync(new URL('../data/g36/vav-reheat/document.json',import.meta.url),'utf8')).root.class));const sourceCanvasMs=performance.now()-start;
assert.deepEqual(sourceCanvas.diagnostics,[]);assert.ok(sourceCanvas.cxfJson);assert.ok(Array.isArray(sourceCanvas.scopePath));assert.ok(Array.isArray(sourceCanvas.bindings));
start=performance.now();const analytics=JSON.parse(guideline36_from_graph(compiled.dataset,'[]','{}'));const analyticsMs=performance.now()-start;
assert.ok(analytics.instances.length);assert.equal(analytics.results.length,15*analytics.instances.length);
assert.ok(artifacts.fdd.guideline36Instances.length);
for(const instance of analytics.instances){const apar=artifacts.fdd.aparInstances.find(p=>p.handlerId===instance.handlerId);assert.ok(apar);assert.equal(instance.bindings.supply,apar.bindings.supply);}
// Valid measured-property/readout aliases and native Function producers must not create false input gaps.
const loadProject=name=>JSON.parse(fs.readFileSync(new URL(`../examples/${name}.json`,import.meta.url),'utf8'));
const controlLayer=artifact=>artifact.layers.find(layer=>layer.id==='control');
const alias=loadProject('apar-instrumented-ahu'),reading=structuredClone(alias.properties.find(p=>p.id==='supply-temp'));
Object.assign(reading,{id:'sat-reading',owner:'sensor',unit:'http://qudt.org/vocab/unit/K',behavior:null,setpoint:null,deadband:null});alias.properties.push(reading);
alias.sensors.find(sensor=>sensor.observes==='supply-temp').property='sat-reading';
const aliasCompiled=JSON.parse(compile_project(JSON.stringify(alias)));assert.equal(aliasCompiled.semantic.conforms,true);
const aliasArtifact=JSON.parse(generate_workspace_layers(aliasCompiled.dataset,''));
const aliasIri='urn:pid:apar-instrumented-ahu:entity:supply-temp';
assert.ok(!controlLayer(aliasArtifact).coverage.missing.some(m=>m.iri===aliasIri&&m.reason.includes('Unobserved')));
assert.ok(aliasArtifact.lineage.find(e=>e.iri===aliasIri).uses.some(u=>u.layer==='simulation'&&u.target==='urn:pid:apar-instrumented-ahu:entity:sensor'));
const pumpIri='urn:pid:apar-instrumented-ahu:entity:heating-pump-supply-temperature';
assert.ok(aliasArtifact.lineage.find(e=>e.iri===pumpIri).uses.some(u=>u.layer==='simulation'&&u.target==='urn:pid:apar-instrumented-ahu:entity:heating-pump'));
const computed=loadProject('sequence-fan-pressure');
computed.properties.push({id:'calculated-fan-demand',owner:'ahu-controller',name:'Calculated fan demand',quantityKind:'http://qudt.org/vocab/quantitykind/DimensionlessRatio',unit:'http://qudt.org/vocab/unit/UNITLESS',behavior:'observable'});
for(const [id,port] of [['pressure-pi','y'],['fan-slew','u']])computed.functionBlocks.find(f=>f.id===id).bindings.push({port,property:'calculated-fan-demand'});
computed.functionWires=computed.functionWires.filter(w=>!(w.from.functionId==='pressure-pi'&&w.to.functionId==='fan-slew'));
const computedCompiled=JSON.parse(compile_project(JSON.stringify(computed)));assert.ok(computedCompiled.dataset);assert.ok(computedCompiled.semantic.issues.every(i=>!i.severity.endsWith('#Violation')));
const computedArtifact=JSON.parse(generate_workspace_layers(computedCompiled.dataset,'')),computedIri='urn:pid:sequence-fan-pressure:entity:calculated-fan-demand';
assert.ok(computedArtifact.cdl.bindings.some(b=>b.propertyId===computedIri&&b.direction==='output'));
assert.ok(!computedArtifact.cdl.bindings.some(b=>b.propertyId===computedIri&&b.direction==='input'));
assert.ok(!controlLayer(computedArtifact).coverage.missing.some(m=>m.iri===computedIri&&m.reason.includes('Unobserved')));
const deleted=JSON.parse(editor_operation(JSON.stringify({document:JSON.parse(input),operation:{op:'delete',target:{kind:'equipment',id:'sensor'},cascade:true}}),'','false'));
assert.equal(deleted.applied,true);
const suspendedCompiled=JSON.parse(compile_project(JSON.stringify(deleted.document)));assert.ok(suspendedCompiled.dataset);
const suspended=JSON.parse(generate_workspace_layers(suspendedCompiled.dataset,'')),suspendedControl=controlLayer(suspended);
assert.ok(suspendedControl.coverage.supported<suspendedControl.coverage.total,'suspended intent cannot show fully-supported coverage');
assert.ok(suspendedControl.coverage.missing.some(m=>m.iri==='urn:pid:guideline36-two-zone:entity:ahu'));
for(const layer of ['scene','svg','brick','fdd'])assert.ok(suspended[layer]);
const result={status:'pass',runtime:'actual Node WebAssembly',wasmSha256:createHash('sha256').update(bytes).digest('hex'),modelSha256:createHash('sha256').update(input).digest('hex'),scriptSha256:createHash('sha256').update(fs.readFileSync(new URL(import.meta.url))).digest('hex'),elementaryFunctions:JSON.parse(input).functionBlocks.length,editorMs,compileMs,generationMs,generationMode:'current native workspace layers; baseline stages requested separately',stagesMs,stageCount:stages.stages.length,sourceCanvasMs,sourceCxfNative:true,allPhysicalRoutesVisible:true,coverageChecks:{functionDisplayLabels:true,suspendedIntentNamed:true,sharedPropertyInternalConsumers:true,observedReadingAlias:true,computedOutputNotExternalInput:true,actualSensorAndPumpConsumerIRIs:true},analyticsMs,physicalNodes:state.nodes.length,semanticIssues:compiled.semantic.issues.length,allFiveNativeArtifacts:true,aparInstances:artifacts.fdd.aparInstances.length,guideline36Instances:analytics.instances.length,sharedOriginalPropertyIdentities:true};
fs.writeFileSync(`${output}/result.json`,JSON.stringify(result,null,2)+'\n');console.log(JSON.stringify(result,null,2));
