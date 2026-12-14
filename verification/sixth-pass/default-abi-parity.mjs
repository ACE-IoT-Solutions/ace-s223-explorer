// Sixth-only current-default ABI and native/WASM artifact parity; no historical writes.
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {createHash,webcrypto} from 'node:crypto';
import {performance} from 'node:perf_hooks';
import init,{compile_project,generate_workspace_layers} from '../../web/pkg/s223_wasm.js';
globalThis.crypto ??= webcrypto;
const root=new URL('../../',import.meta.url);
const read=path=>fs.readFileSync(new URL(path,root));
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const cli=process.env.S223_NATIVE_CLI;
assert.ok(cli,'Explicit current native CLI required');
const bytes=read('web/pkg/s223_wasm_bg.wasm');
await init({module_or_path:bytes});
const source=read('examples/guideline36-two-zone.json');
let start=performance.now();
const compiled=JSON.parse(compile_project(source.toString()));
const compileMs=performance.now()-start;
assert.ok(compiled.semantic.conforms&&compiled.semantic.complete&&compiled.semantic.applicable);
assert.deepEqual(compiled.semantic.issues,[]);
start=performance.now();
const wasm=JSON.parse(generate_workspace_layers(compiled.dataset,''));
const generationMs=performance.now()-start;
const native=JSON.parse(execFileSync(cli,['generate-project',new URL('examples/guideline36-two-zone.json',root).pathname],{encoding:'utf8',maxBuffer:128*1024*1024}));
for(const artifact of [wasm,native]){
 for(const key of ['scene','svg','brick','fdd','cdl'])assert.ok(artifact[key],key);
 assert.deepEqual(artifact.scene.diagnostics,[]);
 assert.ok(artifact.fdd.aparInstances.some(i=>i.usesRuntimeParameters&&Object.keys(i.parameterBindings).length===3));
 for(const line of artifact.scene.lines){
  assert.ok(line.path.length>=2,line.id);
  for(let i=1;i<line.path.length;i++)assert.ok(Math.abs(line.path[i].x-line.path[i-1].x)<1e-7||Math.abs(line.path[i].y-line.path[i-1].y)<1e-7,line.id);
 }
}
const sorted=(values,key='id')=>[...values].sort((a,b)=>String(a[key]).localeCompare(String(b[key])));
const topology=artifact=>({
 symbols:sorted(artifact.scene.symbols).map(s=>({id:s.id,class:s.kind,x:s.x,y:s.y})),
 groups:sorted(artifact.scene.groups).map(g=>({id:g.id,x:g.x,y:g.y,width:g.width,height:g.height})),
 lines:sorted(artifact.scene.lines).map(l=>({id:l.id,path:l.path,lineClass:l.lineClass})),
 controlBindings:artifact.cdl.bindings.map(b=>JSON.stringify(b)).sort(),
 runtimeTargets:artifact.fdd.aparInstances.map(i=>({id:i.handlerId,bindings:i.parameterBindings})),
});
assert.deepEqual(topology(wasm),topology(native));
const receipt={scope:'Actual final Node WASM ABI and native default artifact parity; no browser latency or whole physical-trace claim',wasmSha256:sha(bytes),nativeCliSha256:sha(fs.readFileSync(cli)),projectSha256:sha(source),compileMs,generationMs,semanticConforms:true,nativeArtifactParity:true,symbols:wasm.scene.symbols.length,physicalRoutes:wasm.scene.lines.length,controlBindings:wasm.cdl.bindings.length,aparInstances:wasm.fdd.aparInstances.length,allThreeDynamicMinimumTargets:true};
fs.writeFileSync(new URL('default-abi-parity.json',import.meta.url),JSON.stringify(receipt,null,2)+'\n');
console.log(JSON.stringify(receipt,null,2));
