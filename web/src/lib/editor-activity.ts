import {onMounted,onUnmounted,ref,watch,type Ref} from 'vue';
import {modelEditing,pendingModelCommands} from './model-session';
export const EDITOR_IDLE_MS=450;
export const editorIdle=ref(true),editorActivityRevision=ref(0);
const pointers=new Set<number>();let timer:ReturnType<typeof setTimeout>|undefined;
function arm(){clearTimeout(timer);if(pointers.size||modelEditing.value||pendingModelCommands.value)return;timer=setTimeout(()=>{if(!pointers.size&&!modelEditing.value&&!pendingModelCommands.value)editorIdle.value=true},EDITOR_IDLE_MS)}
export function noteEditorActivity(){editorActivityRevision.value++;editorIdle.value=false;arm()}
export function beginEditorPointer(id:number){pointers.add(id);noteEditorActivity()}
export function endEditorPointer(id:number){if(pointers.delete(id))noteEditorActivity()}
watch([modelEditing,pendingModelCommands],noteEditorActivity,{flush:'sync'});
const idleWaiters=new Set<()=>void>();
watch(editorIdle,idle=>{if(idle){const ready=[...idleWaiters];idleWaiters.clear();for(const resolve of ready)resolve()}},{flush:'sync'});
export function whenEditorIdle():Promise<void>{if(editorIdle.value)return Promise.resolve();return new Promise(resolve=>idleWaiters.add(resolve))}
const waiting=new Map<string,()=>void>();
/** Coalesce obsolete renders/compiles before they enter the shared model worker. */
export async function afterEditorIdle<T>(work:()=>Promise<T>,key?:string):Promise<T>{
 const execute=()=>work().then(value=>editorIdle.value?value:whenEditorIdle().then(()=>value));
 if(editorIdle.value)return execute();let cancelled=false;const cancel=()=>{cancelled=true};if(key){waiting.get(key)?.();waiting.set(key,cancel)}
 await whenEditorIdle();if(key&&waiting.get(key)===cancel)waiting.delete(key);if(cancelled)throw new Error('Superseded deferred model update');if(!editorIdle.value)return afterEditorIdle(work,key);return execute();
}
export function useEditorActivity(root:Ref<HTMLElement|null>){
 const owned=new Set<number>();
 const down=(e:PointerEvent)=>{owned.add(e.pointerId);beginEditorPointer(e.pointerId)},up=(e:PointerEvent)=>{if(owned.delete(e.pointerId))endEditorPointer(e.pointerId)},move=(e:PointerEvent)=>{if(owned.has(e.pointerId))noteEditorActivity()},release=()=>{for(const id of owned)endEditorPointer(id);owned.clear()},pulse=()=>noteEditorActivity();
 let target:HTMLElement|null=null;
 onMounted(()=>{target=root.value;target?.addEventListener('pointerdown',down,true);target?.addEventListener('pointermove',move,true);for(const event of ['input','keydown','wheel'])target?.addEventListener(event,pulse,{capture:true,passive:true});window.addEventListener('pointerup',up,true);window.addEventListener('pointercancel',up,true);window.addEventListener('blur',release)});
 onUnmounted(()=>{target?.removeEventListener('pointerdown',down,true);target?.removeEventListener('pointermove',move,true);for(const event of ['input','keydown','wheel'])target?.removeEventListener(event,pulse,true);window.removeEventListener('pointerup',up,true);window.removeEventListener('pointercancel',up,true);window.removeEventListener('blur',release);release()});
}
