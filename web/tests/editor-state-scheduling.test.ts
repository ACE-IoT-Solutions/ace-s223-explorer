import test from 'node:test';
import assert from 'node:assert/strict';
import {createRenderer,defineComponent,nextTick,ref} from 'vue';
import {useNativeEditor} from '../src/lib/native-editor';
import {expectedEngineIdentity} from '../src/lib/engine-identity';
import type {ProjectDocument} from '../src/types/project';
type Host={parent:Host|null;children:Host[];text:string};
const node=(text=''):Host=>({parent:null,children:[],text});
const renderer=createRenderer<Host,Host>({patchProp(){},insert(child,parent){child.parent=parent;parent.children.push(child)},remove(child){if(child.parent)child.parent.children=child.parent.children.filter(item=>item!==child)},createElement:()=>node(),createText:node,createComment:node,setText(target,text){target.text=text},setElementText(target,text){target.text=text},parentNode:target=>target.parent,nextSibling:()=>null});
test('native state requests coalesce without reusing an invalidated gesture response',async()=>{
 const original=globalThis.Worker,held:{worker:FakeWorker;id:number}[]=[];
 class FakeWorker{onmessage:((event:MessageEvent)=>void)|null=null;onerror:unknown;postMessage(request:{id:number;operation:string}){if(request.operation==='editor_state')held.push({worker:this,id:request.id});else queueMicrotask(()=>this.reply(request.id,{}))}reply(id:number,value:unknown){this.onmessage?.({data:{id,value,identity:expectedEngineIdentity}} as MessageEvent)}terminate(){}}
 globalThis.Worker=FakeWorker as unknown as typeof Worker;
 const document=ref({} as ProjectDocument),controls=ref(false);let session!:ReturnType<typeof useNativeEditor>;
 const app=renderer.createApp(defineComponent({setup(){session=useNativeEditor(document,value=>document.value=value,controls);return()=>null}}));
 const respond=(index:number)=>{const request=held[index]!;request.worker.reply(request.id,{entities:[]})};
 try{app.mount(node());const first=session.refresh(),second=session.refresh();await nextTick();await Promise.resolve();assert.equal(held.length,1,'same immutable document/selection/geometry must enter WASM once');respond(0);await Promise.all([first,second]);assert.equal(session.status.value,'Editor ready');assert.equal(session.beginGesture(),true);const pending=session.refresh();await pending;assert.equal(held.length,1,'inspection must not enter WASM during a gesture');session.preview({op:'translate',ids:['pump'],delta:{x:30,y:10},snap:false});assert.equal(session.previewOperation.value?.op,'translate');session.select(null);assert.equal(session.previewOperation.value?.op,'translate','reselecting the same source must preserve the active gesture');assert.equal(held.length,1,'drag feedback must not request native geometry');session.cancelGesture();assert.equal(session.previewOperation.value,null);await nextTick();await Promise.resolve();assert.equal(held.length,2,'cancel refreshes once after the gesture ends');respond(1);await nextTick();await Promise.resolve();assert.equal(session.status.value,'Editor ready')}finally{app.unmount();globalThis.Worker=original}
});
