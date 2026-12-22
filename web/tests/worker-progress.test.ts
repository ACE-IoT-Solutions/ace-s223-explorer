import test from 'node:test';
import assert from 'node:assert/strict';
import {expectedEngineIdentity} from '../src/lib/engine-identity';
import {simulateGraph,stopSimulationWorker} from '../src/lib/wasm';
import type {Sample,SimulationRequest} from '../../contracts/simulation-generated';

test('solver progress never settles a final result or crosses cancelled worker sessions',async()=>{
 const original=globalThis.Worker,workers:FakeWorker[]=[];
 class FakeWorker{
  onmessage:((event:MessageEvent)=>void)|null=null;onerror:unknown;request:{id:number}|null=null;
  handles=0;
  constructor(){workers.push(this)}
  postMessage(request:{id:number;operation:string;args:string[]}){
   if(request.operation==='retain_dataset'){this.emit({id:request.id,value:{handle:`${request.args[1]}:${++this.handles}`}});return}
   this.request=request;
  }
  terminate(){}
  emit(value:Record<string,unknown>){this.onmessage?.({data:{identity:expectedEngineIdentity,...value}} as MessageEvent)}
 }
 globalThis.Worker=FakeWorker as unknown as typeof Worker;
 const firstSamples:number[]=[],secondSamples:number[]=[];
 try{
  let settled=false;
  const first=simulateGraph('first',{} as SimulationRequest,sample=>firstSamples.push(sample.timeSeconds));first.then(()=>settled=true,()=>settled=true);
  await new Promise<void>(resolve=>setImmediate(resolve));
  const firstWorker=workers[0]!,firstId=firstWorker.request!.id;
  firstWorker.emit({id:firstId,progress:{timeSeconds:15} as Sample});await Promise.resolve();
  assert.deepEqual(firstSamples,[15]);assert.equal(settled,false);
  stopSimulationWorker();await assert.rejects(first,/stopped/);
  const second=simulateGraph('second',{} as SimulationRequest,sample=>secondSamples.push(sample.timeSeconds));
  await new Promise<void>(resolve=>setImmediate(resolve));
  const current=workers[1]!,currentId=current.request!.id;
  firstWorker.emit({id:firstId,progress:{timeSeconds:99}});current.emit({id:firstId,progress:{timeSeconds:99}});
  assert.deepEqual(firstSamples,[15]);assert.deepEqual(secondSamples,[]);
  current.emit({id:currentId,progress:{timeSeconds:30}});current.emit({id:currentId,value:{result:'completed'}});
  assert.deepEqual(secondSamples,[30]);assert.deepEqual(await second,{result:'completed'});
 }finally{stopSimulationWorker();globalThis.Worker=original}
});
