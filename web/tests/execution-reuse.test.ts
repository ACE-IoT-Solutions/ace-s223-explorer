import test from 'node:test';
import assert from 'node:assert/strict';
import {expectedEngineIdentity} from '../src/lib/engine-identity';

test('native geometry revisions preserve active and completed runs, history, and explicit stop/reset',async()=>{
 const original=globalThis.Worker;
 const jobs:{worker:FakeWorker;id:number;operation:string;args:string[]}[]=[];
 let hold=false;
 class FakeWorker{
  onmessage:((event:MessageEvent)=>void)|null=null;onerror:unknown;terminated=false;
  postMessage(request:{id:number;operation:string;args:string[]}){
   const job={worker:this,...request};jobs.push(job);
   if(hold&&request.operation.startsWith('simulate_'))return;
   queueMicrotask(()=>this.reply(job));
  }
  reply(job:{id:number;operation:string;args:string[]}){
   let value:unknown={};
   if(job.operation==='migrate_project')value={document:JSON.parse(job.args[0]!),diagnostics:[]};
   if(job.operation==='compile_project')value={document:null,dataset:'exact-model-dataset',turtle:'',diagnostics:[]};
   if(job.operation.startsWith('simulate_'))value={result:{samples:[]},series:[],diagnostics:[]};
   this.onmessage?.({data:{id:job.id,value,identity:expectedEngineIdentity}} as MessageEvent);
  }
  terminate(){this.terminated=true}
 }
 globalThis.Worker=FakeWorker as unknown as typeof Worker;
 try{
  const p=await import('../src/lib/project');
  await p.initializeProject();
  const clone=()=>JSON.parse(JSON.stringify(p.project.value));
  const request=JSON.parse(JSON.stringify(p.simulationPreset.value));
  const physical=()=>jobs.filter(j=>j.operation.startsWith('simulate_'));
  await p.ensureSimulation(request);
  const result=JSON.stringify(p.simulation.value),revision=p.executionRevision.value,count=physical().length;
  const move=()=>{const next=clone();next.equipment[0].layout.x+=24;p.updateProject(next,true)};
  move();await p.ensureSimulation(request);p.undo();await p.ensureSimulation(request);p.redo();await p.ensureSimulation(request);
  assert.equal(p.executionRevision.value,revision);assert.equal(physical().length,count);
  assert.equal(p.simulationStale.value,false);assert.equal(JSON.stringify(p.simulation.value),result);
  hold=true;
  const active=p.runSimulation(request),running=physical().at(-1)!;
  move();assert.equal(running.worker.terminated,false);
  assert.equal(p.ensureSimulation(request),active,'automatic update joins the active run');
  running.worker.reply(running);await active;assert.equal(p.simulationStale.value,false);
  p.stopSimulation();move();await p.ensureSimulation(request);assert.equal(physical().at(-1),running);
  p.resetSimulation();move();await p.ensureSimulation(request);assert.equal(p.simulation.value,null);assert.equal(physical().at(-1),running);
  const cancelled=p.runSimulation(request),obsolete=physical().at(-1)!;
  const changed=clone();changed.equipment[0].name+=' changed';p.updateProject(changed);
  await cancelled;assert.equal(obsolete.worker.terminated,true);assert.equal(p.executionRevision.value,revision+1);
  hold=false;await p.ensureSimulation(request);assert.equal(physical().length,count+3,'a semantic change starts a new run');
  await p.ensureSimulation({...request,durationSeconds:request.durationSeconds+1});assert.equal(physical().length,count+4,'a changed request starts a fresh run');
  await p.runSimulation(request);assert.equal(physical().length,count+5,'explicit Run never reuses a completed attempt');
 }finally{globalThis.Worker=original}
});
