import test from 'node:test';
import assert from 'node:assert/strict';
import {setTimeout as delay} from 'node:timers/promises';
import {beginEditorPointer,endEditorPointer,noteEditorActivity,editorIdle,whenEditorIdle,afterEditorIdle,EDITOR_IDLE_MS} from '../src/lib/editor-activity';
import {modelEditing,pendingModelCommands} from '../src/lib/model-session';
import {compileProject,inspectEditorDocument,renderOperator,validateProject,exportBrick} from '../src/lib/wasm';
import {expectedEngineIdentity} from '../src/lib/engine-identity';

test('derived generation waits through a held pointer, rapid typing and an outstanding editor command',async()=>{
 beginEditorPointer(901);let ran=false;const deferred=afterEditorIdle(async()=>{ran=true;return 'latest'});
 await delay(EDITOR_IDLE_MS+30);assert.equal(ran,false,'a held gesture must not count as idle');
 endEditorPointer(901);await delay(EDITOR_IDLE_MS/2);noteEditorActivity();await delay(EDITOR_IDLE_MS/2+20);assert.equal(ran,false,'typing restarts the quiet window');
 pendingModelCommands.value++;await delay(EDITOR_IDLE_MS+20);assert.equal(ran,false);pendingModelCommands.value--;
 await deferred;assert.equal(ran,true);assert.equal(editorIdle.value,true);
});

test('deferred compiler/render requests coalesce while editor operations stay immediate',async()=>{
 const original=globalThis.Worker,operations:string[]=[],held:Array<()=>void>=[];
 class FakeWorker{onmessage:((e:MessageEvent)=>void)|null=null;onerror:unknown;postMessage(r:{id:number;operation:string}){operations.push(r.operation);const reply=()=>this.onmessage?.({data:{id:r.id,value:{},identity:expectedEngineIdentity}} as MessageEvent);if(r.operation==='validate_project')held.push(reply);else queueMicrotask(reply)}terminate(){}}
 globalThis.Worker=FakeWorker as unknown as typeof Worker;
 try{
  beginEditorPointer(902);const old=compileProject('old'),oldDone=assert.rejects(old,/Superseded/),latest=compileProject('latest');
  const render=renderOperator({} as Parameters<typeof renderOperator>[0],[],{} as Parameters<typeof renderOperator>[2]);
  await inspectEditorDocument({} as Parameters<typeof inspectEditorDocument>[0]);
  assert.deepEqual(operations,['editor_state']);await delay(EDITOR_IDLE_MS+20);assert.deepEqual(operations,['editor_state']);
  endEditorPointer(902);await Promise.all([oldDone,latest,render]);assert.equal(operations.filter(op=>op==='compile_project').length,1);assert.equal(operations.filter(op=>op==='render_operator').length,1);
  const validation=validateProject('model'),brick=exportBrick('graph');
  await delay(10);assert.equal(held.length,1);assert.equal(operations.includes('export_brick'),false,'derived jobs must not fill the shared worker queue');
  beginEditorPointer(903);held[0]!();await delay(20);assert.equal(operations.includes('export_brick'),false,'queued work must recheck activity after the previous job finishes');
  endEditorPointer(903);await Promise.all([validation,brick]);assert.equal(operations.filter(op=>op==='export_brick').length,1);
 }finally{endEditorPointer(902);endEditorPointer(903);globalThis.Worker=original}
});

test('model editing keeps in-flight derived results from publishing until the editor settles',async()=>{
 let complete!:()=>void,published=false;const commit=afterEditorIdle(()=>new Promise<void>(resolve=>{complete=resolve})).then(()=>published=true);modelEditing.value=true;complete();await delay(EDITOR_IDLE_MS+20);assert.equal(published,false);modelEditing.value=false;await commit;assert.equal(published,true);
});
