<script setup lang="ts">
import {computed,nextTick,onUnmounted,ref,shallowRef,watch} from 'vue';
import {AceButton,AceField} from '../../vendor/ace';
import {project,modelRevision,readOnlyMode} from '../../lib/project';
import {selectedSource,selectSource,sourceLabel} from '../../lib/layers';
import ControlValueField from '../generated/ControlValueField.vue';
import CxfDiagram from '../generated/CxfDiagram.vue';
import {readGuidelineSourceDiagram} from '../../lib/wasm';
import type {G36SourceCanvas,G36SourceComposite} from '../../../../contracts/g36-generated';
const props=defineProps<{diagrams:G36SourceComposite[];sequenceIds:string[];ownerIri?:string|null}>();
const selected=ref(''),expanded=ref(false),browser=ref<HTMLElement|null>(null),selection=ref<string|null>(null);
const output=shallowRef<G36SourceCanvas|null>(null),status=ref('Open the source canvas to inspect its blocks');let revision=0,disposed=false;
const available=computed(()=>props.diagrams.filter(item=>props.sequenceIds.includes(item.sequenceId)&&item.root));
const current=computed(()=>available.value.find(item=>item.sequenceId===selected.value)??available.value[0]);
watch(()=>props.sequenceIds,()=>{selected.value='';selection.value=null});
watch([current,expanded,modelRevision,()=>props.ownerIri,readOnlyMode],async()=>{
 const item=current.value;if(!item||!expanded.value)return;const token=++revision;status.value='Preparing source CXF';output.value=null;
 try{
  const result=await readGuidelineSourceDiagram(item.sequenceId,item.classIri,!readOnlyMode.value&&props.ownerIri?project.value:undefined,!readOnlyMode.value?props.ownerIri??undefined:undefined,item.sourcePath);
  if(disposed||token!==revision)return;output.value=result;status.value=result.cxfJson?'Source CXF ready':'Source CXF unavailable';
 }catch(error){if(token===revision)status.value=String(error)}
},{immediate:true});
const selectedConnector=computed(()=>output.value?.bindings.find(item=>item.propertyIri===selectedSource.value)?.connectorId??null);
const propertyBindings=computed(()=>[...new Map((output.value?.bindings??[]).map(item=>[item.propertyIri,item])).values()]);
const selectedBinding=computed(()=>output.value?.bindings.find(item=>item.connectorId===selection.value));
function select(id:string){selection.value=id;const binding=output.value?.bindings.find(item=>item.connectorId===id);if(binding)selectSource(binding.propertyIri)}
function inspectFunction(id:string){const functionId=output.value?.functionIds[id];if(functionId)window.dispatchEvent(new CustomEvent('workspace-model-action',{detail:{kind:'primitive-control',functionId,iri:props.ownerIri??undefined}}))}
async function open(){expanded.value=true;await nextTick();browser.value?.scrollIntoView({block:'start',behavior:'smooth'})}
onUnmounted(()=>{disposed=true;revision++});
defineExpose({open});
</script>
<template>
 <details v-if="available.length" ref="browser" class="source-control-browser" :open="expanded" @toggle="expanded=($event.target as HTMLDetailsElement).open">
  <summary>Source sequence structure · reusable blocks</summary>
  <p><strong>{{output?.mode??(ownerIri&&!readOnlyMode?'Loading current model instance':'Source definition reference')}} · read-only</strong> Inspect the original source composites and exact connections. Open a composite to navigate inside it; select a connector to trace its model Property.</p>
  <nav aria-label="Source sequence roots"><AceButton v-for="item in available" :key="item.sequenceId" variant="secondary" @click="selected=item.sequenceId;selection=null">{{item.label}}</AceButton></nav>
  <section v-if="current" aria-label="Source composite">
   <h3>{{current.label}}</h3><p role="status">{{status}}</p>
   <CxfDiagram v-if="expanded&&output?.cxfJson" :key="current.sequenceId" :source="output.cxfJson" :scope-path="output.scopePath" :selected-connector="selectedConnector" @select="select">
    <template #selection="{id,instance,connector}">
     <p v-if="connector">{{connector.declaration.name}} · {{connector.declaration.direction}} · {{JSON.stringify(connector.declaration.data_type)}}</p>
     <AceButton v-if="selectedBinding" variant="link" :data-property-id="selectedBinding.propertyIri" @click="selectSource(selectedBinding.propertyIri)">{{selectedBinding.label}}</AceButton>
     <AceButton v-if="output.functionIds[instance.id]&&output.mode==='generated instance'" variant="secondary" @click="inspectFunction(instance.id)">Inspect actual model Function</AceButton>
     <details v-if="Object.keys(instance.effectiveParameters).length"><summary>Effective source instance parameters</summary><dl><template v-for="(value,name) in instance.effectiveParameters" :key="name"><dt>{{name}}</dt><dd>{{JSON.stringify(value.value)}}</dd></template></dl></details>
     <code>{{id}}</code>
    </template>
   </CxfDiagram>
   <details v-if="propertyBindings.length" class="source-model-bindings"><summary>Model Property bindings</summary><ul><li v-for="binding in propertyBindings" :key="binding.propertyIri"><AceButton variant="link" :data-property-id="binding.propertyIri" @click="select(binding.connectorId)">{{binding.label}}</AceButton></li></ul></details>
   <ul v-if="output?.diagnostics.length"><li v-for="(item,index) in output.diagnostics" :key="index">{{item.message}}</li></ul>
   <section v-if="output?.designerValues.length" class="source-model-design"><h4>Design settings read from the model</h4><ul><li v-for="item in output.designerValues" :key="item.key"><AceButton v-if="item.sourceIri" variant="link" :data-property-id="item.sourceIri" @click="selectSource(item.sourceIri)">{{sourceLabel(item.sourceIri)}}</AceButton><strong v-else>{{item.label}}</strong><span>{{item.value??'Needed'}} {{item.unit}}</span><small>{{item.label}}</small></li></ul></section>
   <details v-if="output&&Object.keys(output.parameters).length"><summary>Actual source instance parameters · {{Object.keys(output.parameters).length}}</summary><template v-for="(value,name) in output.parameters" :key="name"><AceField v-if="value" :label="String(name)"><ControlValueField :model-value="value" :label="String(name)" disabled/></AceField></template></details>
  </section>
 </details>
</template>
<style scoped>
.source-control-browser{padding:12px;margin:14px 0;border:1px solid var(--ace-border);border-radius:var(--ace-radius-md);font-size:13px}.source-control-browser summary{cursor:pointer;font-weight:600}.source-control-browser nav{display:flex;gap:8px;flex-wrap:wrap;align-items:center}.source-control-browser h3{font-size:16px}.source-control-browser code,.source-control-browser small{display:block;overflow-wrap:anywhere;font-size:12px;color:var(--ace-text-muted)}dl{display:grid;grid-template-columns:auto 1fr;gap:4px 12px}dd{margin:0;overflow-wrap:anywhere}
</style>
