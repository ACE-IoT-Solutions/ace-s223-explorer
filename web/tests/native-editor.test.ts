import { test } from 'node:test';
import assert from 'node:assert/strict';
import {isDeepStrictEqual} from 'node:util';
import {readFileSync,existsSync} from 'node:fs';
import init,{editor_operation,editor_state,migrate_project} from '../pkg/s223_wasm.js';
await init({module_or_path:readFileSync(new URL('../pkg/s223_wasm_bg.wasm',import.meta.url))});
const reference=()=>JSON.parse(readFileSync(new URL('../../examples/single-duct-vav.json',import.meta.url),'utf8'));
const change=(document:unknown,operation:unknown)=>JSON.parse(editor_operation(JSON.stringify({document,operation}),'null'));

test('semantic editor implementations exist only behind the actual WASM boundary',()=>{
 for(const name of ['editor','physicalEditing','physicalGeometry','systemEditing','systemGeometry','useSystemCanvas'])assert.equal(existsSync(new URL(`../src/lib/${name}.ts`,import.meta.url)),false,name);
});
test('native rejection preserves document for invalid physical containment',()=>{
 const document=reference();
 const result=change(document,{op:'set',target:{kind:'equipment',id:'ahu',owner:null},field:'containedIn',value:'fan'});
 assert.equal(result.applied,false);
 assert.deepEqual(JSON.parse(migrate_project(JSON.stringify(result.document))).document,JSON.parse(migrate_project(JSON.stringify(document))).document);
 assert.ok(result.diagnostics.length);
});
test('native rename follows the physical port through mapped aliases and connections',()=>{
 const result=change(reference(),{op:'set',target:{kind:'port',id:'supply-air-out',owner:'ahu'},field:'identifier',value:'supply-outlet'});
 assert.equal(result.applied,true);
 assert.equal(result.document.connections.find((edge:any)=>edge.id==='c5').from.port,'supply-outlet');
 assert.ok(result.document.equipment.some((node:any)=>node.ports.some((port:any)=>port.mapsTo?.equipment==='ahu'&&port.mapsTo.port==='supply-outlet')));
});
test('native group movement moves each descendant and internal authored hint once',()=>{
 const document=reference();document.connections.find((edge:any)=>edge.id==='c7').route=[{x:1040,y:380}];
 const result=change(document,{op:'translate',ids:['ahu','coil'],delta:{x:23.125,y:17.5},snap:false});
 assert.equal(result.applied,true);
 for(const node of document.equipment.filter((node:any)=>node.containedIn==='ahu')){
  const moved=result.document.equipment.find((item:any)=>item.id===node.id);
  assert.equal(moved.layout.x,node.layout.x+23.125);assert.equal(moved.layout.y,node.layout.y+17.5);
 }
 assert.deepEqual(result.document.connections.find((edge:any)=>edge.id==='c7').route,[{x:1063.125,y:397.5}]);
});
test('native selected port choices distinguish direction, semantic role and accepted physical media',()=>{
 const state=JSON.parse(editor_state(JSON.stringify(reference()),JSON.stringify({kind:'port',id:'water-in',owner:'coil'})));
 const port=state.entities.find((entity:any)=>entity.target.kind==='port'&&entity.target.id==='water-in'&&entity.target.owner==='coil');
 assert.ok(port.fields.some((field:any)=>field.field==='direction'));
 assert.ok(port.fields.some((field:any)=>field.field==='semanticRole'));
 const media=port.fields.find((field:any)=>field.field==='medium').choices.map((choice:any)=>choice.value);
 assert.ok(media.includes('chilled-water'));assert.ok(media.includes('hot-water'));assert.ok(media.includes('mix-fluid'));assert.ok(!media.includes('control'));
});
test('native cascade policy protects dependent records before explicit removal',()=>{
 const document=reference(),target={kind:'equipment',id:'ahu',owner:null};
 const rejected=change(document,{op:'delete',target,cascade:false});assert.equal(rejected.applied,false);
 const deleted=change(document,{op:'delete',target,cascade:true});assert.equal(deleted.applied,true);
 assert.ok(!deleted.document.equipment.some((node:any)=>node.id==='ahu'));
 assert.ok(deleted.document.equipment.every((node:any)=>node.containedIn!=='ahu'));
});

test('new project and waypoint edits are interpreted by the native engine',()=>{
 const cleared=change(reference(),{op:'new'});assert.equal(cleared.applied,true);assert.equal(cleared.document.equipment.length,0);assert.equal(cleared.state.frames.length,0);assert.equal(cleared.document.functionBlocks.length,0);
 const added=change(reference(),{op:'waypoint',id:'c7',index:null,point:null});assert.equal(added.applied,true);
 const hints=added.document.connections.find((edge:any)=>edge.id==='c7').route;assert.equal(hints.length,1);
 assert.deepEqual(added.state.lines.find((edge:any)=>edge.id==='c7').authoredPoints,hints);
 const deleted=change(added.document,{op:'waypoint',id:'c7',index:0,point:null});assert.equal(deleted.applied,true);assert.deepEqual(deleted.document.connections.find((edge:any)=>edge.id==='c7').route,[]);
});
test('native layout inspector moves a physical frame with its descendants exactly once',()=>{
 const document=reference();const state=JSON.parse(editor_state(JSON.stringify(document),JSON.stringify({kind:'equipment',id:'ahu',owner:null})));
 const frame=state.frames.find((frame:any)=>frame.target.id==='ahu');
 const edited=change(document,{op:'set',target:{kind:'equipment',id:'ahu',owner:null},field:'layoutX',value:frame.bounds.x+17.125});assert.equal(edited.applied,true);
 for(const child of document.equipment.filter((node:any)=>node.containedIn==='ahu'))assert.equal(edited.document.equipment.find((node:any)=>node.id===child.id).layout.x,child.layout.x+17.125);
});

test('the final native response proves geometry equivalence and rejects semantic reuse',()=>{
 const document=reference();
 const moved=change(document,{op:'translate',ids:['fan'],delta:{x:24,y:12},snap:false});
 assert.equal(moved.applied,true);assert.equal(moved.presentationOnly,true);
 const route=change(document,{op:'waypoint',id:'c7',index:null,point:null});
 assert.equal(route.applied,true);assert.equal(route.presentationOnly,true);
 const renamed=change(document,{op:'set',target:{kind:'equipment',id:'fan',owner:null},field:'name',value:'Renamed fan'});
 assert.equal(renamed.applied,true);assert.equal(renamed.presentationOnly,false);
 const generated=JSON.parse(migrate_project(readFileSync(new URL('../../examples/guideline36-two-zone.json',import.meta.url),'utf8'))).document;
 const refreshed=change(generated,{op:'translate',ids:[generated.equipment[0].id],delta:{x:24,y:12},snap:false});
 assert.equal(refreshed.applied,true);
 // A refresh is allowed to change the generated program, but it must never
 // inherit the pre-refresh geometry proof if its retained program differs.
 const withoutGeometry=(value:any)=>{const v=structuredClone(value);for(const e of v.equipment)e.layout={x:0,y:0};for(const c of v.connections)c.route=[];for(const b of v.functionBlocks??[])b.layout=null;for(const s of v.systems??[])s.layout=null;for(const z of v.semanticZones??[])z.layout=null;return v};
 assert.equal(refreshed.presentationOnly,isDeepStrictEqual(withoutGeometry(generated),withoutGeometry(refreshed.document)));
});
