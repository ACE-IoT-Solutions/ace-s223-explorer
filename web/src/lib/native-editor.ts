import { onMounted, onUnmounted, ref, shallowRef, watch, type Ref } from 'vue';
import type { ProjectDocument } from '../types/project';
import type { EditorCatalog, EditorEntity, EditorOperation, EditorResponse, EditorState, EditorTarget } from '../../../contracts/editor-generated';
import {registerUnitLabels} from './native-unit-labels';
import {whenEditorIdle} from './editor-activity';
import {pendingModelCommands} from './model-session';
import { inspectEditorDocument, operateEditorDocument, readEditorCatalog } from './wasm';

/** Async presentation/session state. Rust owns documents, identities, choices and geometry. */
export function useNativeEditor(document: Ref<ProjectDocument>, commit: (document: ProjectDocument, presentationOnly?:boolean) => void,includeControlGeometry?:Ref<boolean>) {
  const catalog = shallowRef<EditorCatalog | null>(null);
  const snapshot = shallowRef<EditorState | null>(null);
  const selection = ref<EditorTarget | null>(null);
  const createdTargets = shallowRef<EditorTarget[]>([]);
  const inspected = shallowRef<EditorEntity | null>(null);
  function inspect(next: EditorState) { inspected.value = next.entities.find(entity => !!selection.value && entity.target.kind === selection.value.kind && entity.target.id === selection.value.id && entity.target.owner === selection.value.owner) ?? null; }
  const status = ref('Loading editor');
  const busy = ref(false);
  let disposed = false;
  let revision = 0;
  let gesture: { base: ProjectDocument; original: EditorState | null } | null = null;
  const previewOperation = shallowRef<EditorOperation | null>(null);
  let snapshotDocument: ProjectDocument | null = null;
  let commandTail = Promise.resolve(false);

  let stateRequest:{base:ProjectDocument;selection:string;controls:boolean;revision:number;promise:Promise<void>}|null=null;
  function refresh():Promise<void>{
    const base=document.value,selected=selection.value,controls=includeControlGeometry?.value??false,key=JSON.stringify(selected);
    if(stateRequest?.base===base&&stateRequest.selection===key&&stateRequest.controls===controls&&stateRequest.revision===revision)return stateRequest.promise;
    const promise=refreshSnapshot(base,selected,controls);stateRequest={base,selection:key,controls,revision,promise};
    void promise.finally(()=>{if(stateRequest?.promise===promise)stateRequest=null});return promise;
  }
  async function refreshSnapshot(base:ProjectDocument,selected:EditorTarget|null,controls:boolean) {
    const token = ++revision;
    inspected.value = null;
    status.value = 'Loading editor selection';
    try {
      await whenEditorIdle();
      if (disposed || token !== revision || base !== document.value || gesture) return;
      const next = await inspectEditorDocument(base, selected,controls);
      if (disposed || token !== revision || base !== document.value) return;
      snapshot.value = next;
      snapshotDocument = base;
      inspect(next);
      status.value = 'Editor ready';
    } catch (error) {
      if (!disposed && token === revision) status.value = `Editor unavailable: ${String(error)}`;
    }
  }
  function select(target: EditorTarget | null) {
    if (selection.value?.kind === target?.kind && selection.value?.id === target?.id && selection.value?.owner === target?.owner) return;
    cancelGesture();
    selection.value = target;
    // Never leave the previous target's editable fields under a new selection.
    inspected.value = null;
    if (!busy.value) void refresh();
  }
  function accept(response: EditorResponse) {
    revision += 1;
    snapshot.value = response.state;
    snapshotDocument = response.document;
    previewOperation.value = null;
    status.value = response.applied ? 'Editor ready' : response.diagnostics.map(item => item.message).join(' ') || 'The edit was rejected.';
    if (!response.applied) return false;
    createdTargets.value = response.createdTargets;
    if (response.created) selection.value = response.created;
    inspect(response.state);
    commit(response.document,response.presentationOnly===true);
    snapshotDocument = document.value;
    return true;
  }
  async function applyFrom(base: ProjectDocument, operation: EditorOperation) {
    const token = ++revision;
    busy.value = true;
    pendingModelCommands.value+=1;
    status.value = 'Applying edit';
    try {
      const response = await operateEditorDocument(base, operation, selection.value,includeControlGeometry?.value??false);
      if (disposed || document.value !== base) return false;
      return accept(response);
    } catch (error) {
      if (!disposed && token === revision) status.value = `Edit failed: ${String(error)}`;
      return false;
    } finally {
      pendingModelCommands.value-=1;
      busy.value = false;
    }
  }
  async function apply(operation: EditorOperation) {
    cancelGesture();
    const command = commandTail.catch(() => false).then(() => applyFrom(document.value, operation));
    commandTail = command;
    return command;
  }
  function beginGesture() {
    if (busy.value) return false;
    if (gesture) return true;
    revision += 1;
    gesture = { base: document.value, original: snapshot.value };
    return true;
  }
  function preview(operation: EditorOperation) {
    beginGesture();
    // Pointer movement only updates a browser placement outline. Rust performs
    // document validation, containment and routing once at the final position.
    if (gesture) previewOperation.value = operation;
  }
  async function commitGesture(operation: EditorOperation) {
    const base = gesture?.base ?? document.value;
    gesture = null;
    // A single accepted final operation produces one browser undo snapshot.
    try { return await applyFrom(base, operation); }
    finally { previewOperation.value = null; }
  }
  function cancelGesture() {
    if (!gesture) return;
    snapshot.value = gesture.original;
    gesture = null;
    previewOperation.value = null;
    revision += 1;
    busy.value = false;
    if (!disposed) void refresh();
  }
  if(includeControlGeometry)watch(includeControlGeometry,()=>void refresh());
  watch(document, () => { if (snapshotDocument === document.value) return; gesture = null; previewOperation.value = null; busy.value = false; void refresh(); });
  onMounted(async () => {
    try {
      const value = await readEditorCatalog();
      if (disposed) return;
      registerUnitLabels(value.units);
      catalog.value = value;
      await refresh();
    } catch (error) { if (!disposed) status.value = `Editor unavailable: ${String(error)}`; }
  });
  onUnmounted(() => { disposed = true; revision += 1; previewOperation.value = null; gesture = null; });
  return { catalog, snapshot, previewOperation, selection, createdTargets, inspected, status, busy, select, refresh, apply, beginGesture, preview, commitGesture, cancelGesture };
}
