import test from 'node:test';
import assert from 'node:assert/strict';
import {expectedEngineIdentity} from '../src/lib/engine-identity';
import {compileProject,readEditorCatalog,readCapabilities,simulateProject,stopSimulationWorker,inspectEditorDocument,readEngineOperations} from '../src/lib/wasm';

test('editor and model share a worker while stopping physics preserves their channel',async()=>{
 const original=globalThis.Worker,workers:FakeWorker[]=[],requests:{operation:string;args?:string[]}[]=[];
 class FakeWorker{
  onmessage:((event:MessageEvent)=>void)|null=null;onerror:unknown;terminated=false;
  constructor(){workers.push(this)}
  postMessage(request:{id:number;operation:string;args?:string[]}){requests.push(request);queueMicrotask(()=>this.onmessage?.({data:{id:request.id,value:request.operation==='engine_entrypoints'?['editor_state']:{operation:request.operation},identity:expectedEngineIdentity}} as MessageEvent))}
  terminate(){this.terminated=true}
 }
 globalThis.Worker=FakeWorker as unknown as typeof Worker;
 try{
  await Promise.all([readEditorCatalog(),readCapabilities(),compileProject('{}')]);assert.equal(workers.length,1);
  await simulateProject('{}',{} as Parameters<typeof simulateProject>[1]);assert.equal(workers.length,2);
  stopSimulationWorker();assert.equal(workers[1]!.terminated,false);assert.equal(workers[0]!.terminated,false);
  await simulateProject('{"changed":true}',{} as Parameters<typeof simulateProject>[1]);
  assert.equal(workers.length,2,'a completed solver worker is reused, including for a different model');
  await readEditorCatalog();assert.equal(workers.length,2);
  const document={} as Parameters<typeof inspectEditorDocument>[0];await inspectEditorDocument(document);await inspectEditorDocument(document,null,true);
  assert.deepEqual(requests.filter(request=>request.operation==='editor_state').map(request=>request.args?.[2]),['false','true']);
  await Promise.all([readEngineOperations(),readEngineOperations()]);assert.equal(requests.filter(request=>request.operation==='engine_entrypoints').length,1);
 }finally{globalThis.Worker=original}
});
