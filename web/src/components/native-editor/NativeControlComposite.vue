<script setup lang="ts">
import {AceButton,AceField} from '../../vendor/ace';
import {computed,ref} from 'vue';
import type {CdlArtifact} from '../../types/artifacts';
import type {Diagnostic} from '../../../../contracts/generated';
import type {EditorControlNode,EditorTarget} from '../../../../contracts/editor-generated';
const props=defineProps<{cdl:CdlArtifact|null;nodes:EditorControlNode[];selection:EditorTarget|null;status:string;diagnostics:Diagnostic[]}>();
const emit=defineEmits<{select:[target:EditorTarget];refresh:[]}>();
const format=ref('Modelica');
function escaped(value:string){return value.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')}
function mentioned(line:string,node:EditorControlNode){return new RegExp(`(^|[^A-Za-z0-9_])${escaped(node.cdlInstanceId)}([^A-Za-z0-9_]|$)`).test(line)}
const lines=computed(()=>(format.value==='Modelica'?props.cdl?.modelica:props.cdl?.cxfJson)?.split('\n').map((text,index)=>({text,index,nodes:props.nodes.filter(node=>mentioned(text,node))}))??[]);
const selectedId=computed(()=>props.selection?.kind==='control'?props.selection.id:null);
function download(){if(!props.cdl)return;const modelica=format.value==='Modelica',text=modelica?props.cdl.modelica:props.cdl.cxfJson;const url=URL.createObjectURL(new Blob([text],{type:modelica?'text/plain':'application/ld+json'})),anchor=document.createElement('a');anchor.href=url;anchor.download=modelica?'control.mo':'control.cxf.jsonld';anchor.click();URL.revokeObjectURL(url)}
</script>
<template>
 <section class="control-composite panel" aria-label="Generated control composite"><h2>Generated CDL composite</h2><p>The compiled source is generated from RDF. Select a block to highlight its native instance identifier; select a source reference to return to the block.</p>
  <div class="actions"><AceButton variant="secondary"  :disabled="status==='Generating model views'" @click="emit('refresh')">Update CDL composite</AceButton><AceButton variant="secondary"  :disabled="!cdl" @click="download">Download {{ format }}</AceButton></div>
  <p role="status">{{ status }}</p><AceField for="control-source-format" label="Source format"><select id="control-source-format" v-model="format"><option>Modelica</option><option>CXF JSON-LD</option></select></AceField>
  <ul v-if="diagnostics.length" aria-label="Control generation diagnostics"><li v-for="(diagnostic,index) in diagnostics" :key="index"><strong>{{ diagnostic.code }}</strong>: {{ diagnostic.message }}</li></ul>
  <p v-if="!cdl">Complete the model checks and required control connections to generate executable source.</p>
  <div v-else class="control-source" tabindex="0" :aria-label="`${format} source`"><div v-for="line in lines" :key="line.index" class="source-line" :class="{highlighted:line.nodes.some(node=>node.target.id===selectedId)}"><code>{{ line.text || ' ' }}</code><div v-if="line.nodes.length" class="source-links"><AceButton variant="link" size="sm" v-for="node in line.nodes" :key="node.target.id" @click="emit('select',node.target)">Select {{ node.label }}</AceButton></div></div></div>
 </section>
</template>
<style scoped>
.control-composite{padding:16px;margin-top:12px;font-size:14px;line-height:1.5;min-width:0}.control-composite h2{font-size:18px;margin:0 0 12px}.actions{display:flex;gap:6px;flex-wrap:wrap}.control-source{max-height:420px;overflow:auto;margin-top:14px;padding:10px;border:1px solid var(--ace-border);border-radius:var(--ace-radius-md);background:var(--ace-bg)}.source-line code{font:13px/1.6 var(--ace-font-mono,monospace);white-space:pre}.source-line.highlighted{background:var(--ace-primary-soft);border-left:3px solid var(--ace-primary-border);padding-left:6px}.source-links{display:flex;flex-wrap:wrap;gap:6px}
</style>
