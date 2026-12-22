import test from 'node:test';
import assert from 'node:assert/strict';
import {RetainedDatasets,type NativeInvocation} from '../src/lib/retained-datasets';
import type {Operation} from '../src/lib/wasm-protocol';
function fixture(){
 const calls:{operation:Operation;args:string[];retained:boolean}[]=[];let sequence=0,session=0;
 const native:NativeInvocation=async<T>(operation:Operation,args:string[],_progress?,retained=false)=>{
  calls.push({operation,args:[...args],retained});
  return (operation==='retain_dataset'?{handle:`${args[1]}:${++sequence}`}:{operation,args}) as T;
 };
 return {calls,bridge:new RetainedDatasets(native,()=>`worker-${++session}`)};
}
test('repeated operations transport source once and then only an opaque worker handle',async()=>{
 const {calls,bridge}=fixture();const source='captured RDF source';
 await bridge.invoke('inspect_guideline36',[source]);await bridge.invoke('workspace_manifests',[source]);
 assert.equal(calls.filter(c=>c.operation==='retain_dataset').length,1);
 assert.equal(calls.filter(c=>c.args.includes(source)).length,1);
 assert.deepEqual(calls[2],{operation:'workspace_manifests',args:['worker-1:1'],retained:true});
 assert.equal(bridge.busy,false);
});
test('revision changes get distinct snapshots and LRU eviction releases the unused handle',async()=>{
 const {calls,bridge}=fixture();for(const source of ['a','b','c','a','d'])await bridge.invoke('inspect_guideline36',[source]);
 assert.deepEqual(calls.filter(c=>c.operation==='release_dataset').map(c=>c.args),[['worker-1:2']]);
 assert.equal(calls.filter(c=>c.operation==='retain_dataset').length,4);
 await bridge.invoke('inspect_guideline36',['b']);assert.equal(calls.filter(c=>c.operation==='retain_dataset').length,5);
});
test('reset cancels a queued request before it can register and gives the new worker a new session',async()=>{
 const {calls,bridge}=fixture();const old=bridge.invoke('inspect_guideline36',['old']);bridge.reset();
 await assert.rejects(old,/cancelled/);assert.equal(calls.length,0);
 await bridge.invoke('inspect_guideline36',['new']);assert.deepEqual(calls[0]!.args,['new','worker-2']);
});
test('late registration after cancellation cannot populate the new worker cache',async()=>{
 let resolve!:(value:{handle:string})=>void;let scope=0;const calls:Operation[]=[];
 const native:NativeInvocation=async<T>(operation:Operation)=>{
  calls.push(operation);if(operation==='retain_dataset')return await new Promise<{handle:string}>(r=>{resolve=r}) as T;
  return {} as T;
 };
 const bridge=new RetainedDatasets(native,()=>`worker-${++scope}`);const old=bridge.invoke('inspect_guideline36',['old']);
 await new Promise<void>(r=>setImmediate(r));assert.equal(bridge.busy,true);bridge.reset();resolve({handle:'worker-1:1'});
 await assert.rejects(old,/cancelled/);assert.deepEqual(calls,['retain_dataset']);assert.equal(bridge.busy,false);
});
test('graph calls remain serial without retransferring the source',async()=>{
 const {bridge,calls}=fixture();await Promise.all([bridge.invoke('inspect_guideline36',['a']),bridge.invoke('workspace_manifests',['a']),bridge.invoke('inspect_guideline36',['b'])]);
 assert.deepEqual(calls.map(c=>c.operation),['retain_dataset','inspect_guideline36','workspace_manifests','retain_dataset','inspect_guideline36']);
});
test('malformed registry responses and unsupported calls fail without a cached token',async()=>{
 const native:NativeInvocation=async<T>()=>({handle:'wrong-worker:1'}) as T;
 const bridge=new RetainedDatasets(native,()=> 'current-worker');
 await assert.rejects(bridge.invoke('inspect_guideline36',['a']),/Invalid retained dataset response/);
 await assert.rejects(bridge.invoke('compile_project',['a']),/Invalid retained dataset operation/);
 assert.throws(()=>new RetainedDatasets(native,()=> 'scope',4),/capacity/);
});

test('retained physical execution forwards its progress callback',async()=>{
 const seen:unknown[]=[];
 const native:NativeInvocation=async<T>(operation:Operation,args:string[],progress?,retained=false)=>{
  if(operation==='retain_dataset')return {handle:`${args[1]}:1`} as T;
  assert.equal(retained,true);progress?.({timestamp:60});return {done:true} as T;
 };
 const bridge=new RetainedDatasets(native,()=> 'worker');
 assert.deepEqual(await bridge.invoke('simulate_from_graph',['source','{}'],value=>seen.push(value)),{done:true});
 assert.deepEqual(seen,[{timestamp:60}]);
});
