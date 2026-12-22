import test from 'node:test';
import assert from 'node:assert/strict';
import {expectedEngineIdentity} from '../src/lib/engine-identity';
import {simulateGraph,stopSimulationWorker} from '../src/lib/wasm';
import type {SimulationRequest} from '../../contracts/simulation-generated';

test('progress renews the deadline; a timed-out worker is terminated before the next run',async context=>{
 const original=globalThis.Worker,workers:FakeWorker[]=[];
 class FakeWorker{
  onmessage:((event:MessageEvent)=>void)|null=null;onerror:unknown;terminated=false;request:{id:number;args:string[]}|null=null;
  handles=0;
  constructor(){workers.push(this)}
  postMessage(request:{id:number;operation:string;args:string[]}){
   if(request.operation==='retain_dataset'){this.emit({id:request.id,value:{handle:`${request.args[1]}:${++this.handles}`}});return}
   this.request=request;
  }
  terminate(){this.terminated=true}
  emit(value:Record<string,unknown>){this.onmessage?.({data:{identity:expectedEngineIdentity,...value}} as MessageEvent)}
 }
 globalThis.Worker=FakeWorker as unknown as typeof Worker;
 context.mock.timers.enable({apis:['setTimeout']});
 try{
  const first=simulateGraph('first',{} as SimulationRequest);
  const rejected=assert.rejects(first,/timed out/);
  await new Promise<void>(resolve=>setImmediate(resolve));
  const old=workers[0]!,oldId=old.request!.id;
  context.mock.timers.tick(30000);old.emit({id:oldId,progress:{timeSeconds:15}});
  context.mock.timers.tick(59999);assert.equal(old.terminated,false);
  context.mock.timers.tick(1);await rejected;assert.equal(old.terminated,true);
  const next=simulateGraph('different graph',{} as SimulationRequest);let settled=false;next.then(()=>settled=true);
  await new Promise<void>(resolve=>setImmediate(resolve));
  const current=workers[1]!;assert.match(current.request!.args[0]!,/:[1-9][0-9]*$/);assert.notEqual(current.request!.args[0],'different graph');
  old.emit({id:oldId,value:{result:'stale'}});await Promise.resolve();assert.equal(settled,false);
  current.emit({id:current.request!.id,value:{result:'current'}});assert.deepEqual(await next,{result:'current'});
  stopSimulationWorker();assert.equal(current.terminated,false,'finished workers keep their native caches');
 }finally{stopSimulationWorker();context.mock.timers.reset();globalThis.Worker=original}
});
