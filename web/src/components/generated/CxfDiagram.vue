<script setup lang="ts">
import {computed,nextTick,onUnmounted,ref,shallowRef,watch} from 'vue';
import {CdlDiagram} from '@ace-iot/cdl-diagram-vue';
import '@ace-iot/cdl-diagram-vue/style.css';
import type {SignalValues} from '@ace-iot/cdl-diagram';
import {createCdlDiagramClient,type CxfDiagramResult} from '../../lib/cdl-diagram-client';
import {editorIdle,whenEditorIdle} from '../../lib/editor-activity';
const props=withDefaults(defineProps<{source:string;scopePath?:string[];selectedConnector?:string|null;values?:SignalValues}>(),{scopePath:()=>[],values:()=>({})});
const emit=defineEmits<{select:[id:string]}>();
const scope=ref<string[]>([]),selection=ref<string|null>(null),output=shallowRef<CxfDiagramResult|null>(null),status=ref('Preparing CDL diagram');
const viewer=ref<InstanceType<typeof CdlDiagram>|null>(null);
let client:ReturnType<typeof createCdlDiagramClient>|null=null,revision=0,disposed=false,timer:ReturnType<typeof setTimeout>|undefined;
watch([()=>props.source,()=>props.scopePath],()=>{scope.value=[...props.scopePath];selection.value=null;output.value=null},{immediate:true});
watch(()=>props.selectedConnector,id=>{if(id)selection.value=id},{immediate:true});
watch([()=>props.source,scope,editorIdle],()=>{
 const token=++revision;clearTimeout(timer);if(!editorIdle.value)return;
 timer=setTimeout(async()=>{
  status.value='Preparing CDL diagram';
  try{
   client??=createCdlDiagramClient();const result=await client.render(props.source,scope.value);
   await whenEditorIdle();if(disposed||token!==revision)return;
   output.value=result;status.value=result.scene?'CDL diagram ready':'CXF needs the listed corrections';
   await nextTick();if(!disposed&&token===revision)viewer.value?.fit();
  }catch(error){if(!disposed&&token===revision)status.value=String(error)}
 },0);
},{immediate:true});
const instance=computed(()=>output.value?.instances.find(item=>item.id===selection.value)??output.value?.instances.find(item=>item.connectors.some(port=>port.id===selection.value||port.elements.some(element=>element.id===selection.value)))??null);
const connector=computed(()=>instance.value?.connectors.find(port=>port.id===selection.value||port.elements.some(element=>element.id===selection.value))??null);
function select(id:string){selection.value=id;emit('select',id)}
function navigate(id:string){const path:unknown=JSON.parse(id);if(Array.isArray(path)&&path.every(item=>typeof item==='string'))scope.value=path.slice(1)}
onUnmounted(()=>{disposed=true;revision++;clearTimeout(timer);client?.dispose()});
</script>
<template>
 <section class="shared-cxf-diagram" aria-label="CDL block diagram" data-cdl-renderer="@ace-iot/cdl-diagram-vue">
  <p role="status">{{status}}</p>
  <CdlDiagram v-if="output?.scene" ref="viewer" :scene="output.scene" :selection="selection" :values="values" @select="select" @navigate="navigate" @back="scope=scope.slice(0,-1)">
   <template #details><div v-if="instance" class="cdl-instance-details"><strong>{{instance.path.join(' · ')}}</strong><code>{{instance.classId}}</code><slot name="selection" :id="selection" :instance="instance" :connector="connector"><p v-if="connector">{{connector.declaration.name}} · {{connector.declaration.data_type}}</p><details v-if="Object.keys(instance.effectiveParameters).length"><summary>Effective parameters</summary><dl><template v-for="(value,name) in instance.effectiveParameters" :key="name"><dt>{{name}}</dt><dd>{{JSON.stringify(value.value)}}</dd></template></dl></details></slot></div></template>
  </CdlDiagram>
  <ul v-if="output?.diagnostics.length" aria-label="CXF inspection diagnostics"><li v-for="(diagnostic,index) in output.diagnostics" :key="index">{{diagnostic.path}}: {{diagnostic.message}}</li></ul>
 </section>
</template>
<style scoped>
.shared-cxf-diagram :deep(.cdl-diagram){--cdl-background:var(--ace-bg);--cdl-surface:var(--ace-bg-panel);--cdl-text:var(--ace-text);--cdl-muted:var(--ace-text-muted);--cdl-border:var(--ace-border-strong);--cdl-accent:var(--ace-primary-text);--cdl-height:520px;font-family:var(--ace-font-body)}
.cdl-instance-details{padding:12px;border-top:1px solid var(--ace-border)}code{display:block;overflow-wrap:anywhere;font-size:12px;color:var(--ace-text-muted)}dl{display:grid;grid-template-columns:auto 1fr;gap:4px 12px}dd{margin:0;overflow-wrap:anywhere}
</style>
