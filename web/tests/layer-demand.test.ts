import test from 'node:test';
import assert from 'node:assert/strict';
import {expectedEngineIdentity} from '../src/lib/engine-identity';

test('requested-layer calls coalesce and a full dependency check completes before its caller resumes',async()=>{
 const original=globalThis.Worker,requests:{worker:FakeWorker;id:number;operation:string;args:string[]}[]=[],ready=new Set<string>();
 let held=false;
 class FakeWorker{
  onmessage:((event:MessageEvent)=>void)|null=null;onerror:unknown;handles=0;
  postMessage(request:{id:number;operation:string;args:string[]}){const job={worker:this,...request};requests.push(job);if(!held||!request.operation.startsWith('generate_workspace'))queueMicrotask(()=>this.reply(job))}
  reply(job:{id:number;operation:string;args:string[]}){
   let value:unknown={};
   if(job.operation==='retain_dataset')value={handle:`${job.args[1]}:${++this.handles}`};
   if(job.operation==='migrate_project')value={document:JSON.parse(job.args[0]!),diagnostics:[]};
   if(job.operation==='compile_project')value={document:null,dataset:'exact-dataset',diagnostics:[]};
   if(job.operation.startsWith('generate_workspace')){
    const layer=job.operation==='generate_workspace_layers'?'all':job.args[1];
    for(const id of layer==='all'?['hmi','brick','analytics','simulation','control','guideline36','rdf']:[layer!,'rdf'])ready.add(id);
    value={diagnostics:[],layers:['hmi','brick','analytics','simulation','control','guideline36','rdf'].map(id=>({id,pending:!ready.has(id)})),lineage:[]};
   }
   this.onmessage?.({data:{id:job.id,value,identity:expectedEngineIdentity}} as MessageEvent);
  }
  terminate(){}
 }
 globalThis.Worker=FakeWorker as unknown as typeof Worker;
 try{
  const p=await import('../src/lib/project');await p.initializeProject();
  const generation=()=>requests.filter(j=>j.operation.startsWith('generate_workspace'));
  await Promise.all([p.generateArtifacts('hmi'),p.generateArtifacts('hmi')]);assert.equal(generation().length,1);assert.match(p.artifactState.value,/other layers prepare when opened/);assert.doesNotMatch(p.artifactState.value,/ready/i);
  await p.generateArtifacts('hmi');assert.equal(generation().length,1);
  held=true;const brick=p.generateArtifacts('brick');
  await new Promise(r=>setImmediate(r));const full=p.generateArtifacts();
  await new Promise(r=>setImmediate(r));const subset=generation().at(-1)!;assert.equal(subset.operation,'generate_workspace_layer');assert.equal(generation().length,2,'aggregate waits outside the worker until the subset finishes');
  let subsetDone=false;void brick.then(()=>subsetDone=true);
  subset.worker.reply(subset);await new Promise(r=>setImmediate(r));assert.equal(subsetDone,false,'obsolete subset must await the newer aggregate');
  for(let i=0;i<100&&generation().length<3;i++)await new Promise(r=>setTimeout(r,10));
  const aggregate=generation().at(-1)!;assert.equal(aggregate.operation,'generate_workspace_layers');aggregate.worker.reply(aggregate);await Promise.all([brick,full]);
  assert.ok(p.artifacts.value!.layers.every(l=>!l.pending));assert.equal(p.artifactState.value,'All model views generated');
  await p.generateArtifacts('control');assert.equal(generation().length,3,'complete aggregate satisfies later subsets');
 }finally{globalThis.Worker=original}
});
