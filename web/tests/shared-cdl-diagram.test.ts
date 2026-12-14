import test from 'node:test';
import assert from 'node:assert/strict';
import {existsSync,readFileSync,readdirSync} from 'node:fs';
import {createInspector} from '@ace-iot/cdl-inspector';
import {buildDiagram,formatSignalValue,symbolForType} from '@ace-iot/cdl-diagram';
const inspector=await createInspector(readFileSync(new URL('../node_modules/@ace-iot/cdl-inspector/wasm/cdl_inspect_bg.wasm',import.meta.url)));
const corpus=new URL('../public/evidence/corpus/',import.meta.url);
test('published inspector and diagram build every exported corpus CXF without a host parser or router',()=>{
 for(const name of readdirSync(corpus)){
  const file=new URL(`${name}/control.jsonld`,corpus);if(!existsSync(file))continue;
  const source=readFileSync(file,'utf8');
  const result=inspector.inspectCxf(source);assert.ok(result.ok,JSON.stringify(result.diagnostics));if(!result.ok)continue;
  const before=JSON.stringify(result.model),scene=buildDiagram(result.model);
  assert.equal(JSON.stringify(result.model),before,'viewer must not mutate source projection');
  assert.ok(Number.isFinite(scene.width)&&Number.isFinite(scene.height),name);
  assert.ok(scene.nodes.length,name);
  for(const node of scene.nodes){assert.ok(result.instances.some(item=>item.id===node.id),node.id);for(const port of [...node.inputs,...node.outputs])assert.ok(result.instances.some(item=>item.connectors.some(connector=>connector.id===port.id||connector.elements.some(element=>element.id===port.id))),port.id)}
  assert.deepEqual(buildDiagram(result.model),scene,'same exact source must retain geometry');
 }
});
test('shared inspection errors are explicit and signal presentation preserves false and zero',()=>{
 assert.equal(inspector.inspectCxf('{broken').ok,false);
 assert.equal(formatSignalValue({value:false,quality:'good'}),'false');assert.equal(formatSignalValue({value:0,quality:'good'}),'0');assert.equal(formatSignalValue({quality:'missing'}),'—');
 assert.ok(symbolForType('Buildings.Controls.OBC.CDL.Reals.Add').source);
});

test('native source exports use shared inspector identities for model Functions and Property aliases',async()=>{
 const {default:init,guideline36_source_diagram}=await import('../pkg/s223_wasm.js');
 await init({module_or_path:readFileSync(new URL('../pkg/s223_wasm_bg.wasm',import.meta.url))});
 const project=readFileSync(new URL('../../examples/guideline36-two-zone.json',import.meta.url),'utf8');
 for(const sequence of ['vav-reheat','supply-temperature','supply-fan','trim-respond']){
  const document=JSON.parse(readFileSync(new URL(`../../data/g36/${sequence}/document.json`,import.meta.url),'utf8'));
  const source=JSON.parse(guideline36_source_diagram(sequence,document.root.class,undefined,undefined,undefined));
  assert.deepEqual(source.diagnostics,[]);
  const inspected=inspector.inspectCxf(source.cxfJson);assert.ok(inspected.ok,JSON.stringify(inspected.diagnostics));if(!inspected.ok)continue;
  const scene=buildDiagram(inspected.model,{scopePath:source.scopePath});assert.ok(scene.nodes.length,sequence);
 }
 const document=JSON.parse(readFileSync(new URL('../../data/g36/vav-reheat/document.json',import.meta.url),'utf8'));
 const source=JSON.parse(guideline36_source_diagram('vav-reheat',document.root.class,project,'urn:pid:guideline36-two-zone:entity:vav-1',undefined));
 assert.equal(source.mode,'generated instance');assert.deepEqual(source.diagnostics,[]);
 const inspected=inspector.inspectCxf(source.cxfJson);assert.ok(inspected.ok,JSON.stringify(inspected.diagnostics));if(!inspected.ok)return;
 const instanceIds=new Set(inspected.instances.map(item=>item.id));
 const connectorIds=new Set(inspected.instances.flatMap(item=>item.connectors.flatMap(port=>[port.id,...port.elements.map(element=>element.id)])));
 assert.ok(Object.keys(source.functionIds).length>0);assert.ok(source.bindings.length>0);
 for(const id of Object.keys(source.functionIds))assert.ok(instanceIds.has(id),id);
 for(const binding of source.bindings)assert.ok(connectorIds.has(binding.connectorId),binding.connectorId);
 const primitive=Object.entries(source.functionIds).find(([,id])=>id==='g36.vav-1.vav-reheat.conLoo.conCoo');assert.ok(primitive);
});
