import {ref,shallowRef,type Ref} from 'vue';
import type {EditorClipboard,EditorOperation,EditorTarget} from '../../../contracts/editor-generated';
import type {Point,ProjectDocument} from '../types/project';
import {copyEditorTargets} from './wasm';

/** Browser session clipboard is opaque; Rust closes, validates and remaps the fragment. */
export function useNativeClipboard(document:Ref<ProjectDocument>,targets:()=>EditorTarget[],point:()=>Point|null,apply:(operation:EditorOperation)=>Promise<boolean>){
 const clipboard=shallowRef<EditorClipboard|null>(null),status=ref(''),busy=ref(false);
 async function copy(){if(busy.value)return;busy.value=true;try{const result=await copyEditorTargets(document.value,targets());clipboard.value=result.clipboard;status.value=result.diagnostics.map(item=>item.message).join(' ')||(result.clipboard?'Selection copied.':'The selection could not be copied.')}catch(error){status.value=String(error)}finally{busy.value=false}}
 async function paste(){const anchor=point();if(!clipboard.value||!anchor||busy.value)return;busy.value=true;try{if(await apply({op:'paste',clipboard:clipboard.value,point:anchor,snap:false}))status.value='Selection pasted.';else status.value='Paste was rejected; review the editor diagnostic.'}catch(error){status.value=String(error)}finally{busy.value=false}}
 return{clipboard,status,busy,copy,paste};
}
