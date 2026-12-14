<script setup lang="ts">
import {computed,onUnmounted,ref,shallowRef} from 'vue';
import {AceButton} from '../vendor/ace';
import {validateTurtle} from '../lib/wasm';
import type {CompileResult} from '../types/project';
const result=shallowRef<CompileResult|null>(null),busy=ref(false),view=ref('asserted');
const status=ref('Run the model once, then switch between the assertions and the actual inferred statements.');
let disposed=false;onUnmounted(()=>{disposed=true});
const shown=computed(()=>view.value==='asserted'?result.value?.semantic?.assertedTurtle:result.value?.semantic?.inferredTurtle);
async function run(){
 busy.value=true;status.value='Running the pinned model inference engine…';
 try{
  const response=await fetch(`${import.meta.env.BASE_URL}models/one-model-running.ttl`);if(!response.ok)throw Error('Running model could not be loaded');
  const checked=await validateTurtle(await response.text());if(disposed)return;
  result.value=checked;if(!checked.semantic?.complete)throw Error(checked.diagnostics.map(item=>item.message).join('; ')||'The inference evaluation did not complete');status.value='Inference complete. Find connectedTo in the inferred graph and trace a conclusion to its asserted connection endpoints and direction classes. hasDomain is already asserted in this model; compare its provenance in the assertion view.';
 }catch(error){if(!disposed)status.value=`Inference could not finish: ${String(error)}`}
 finally{if(!disposed)busy.value=false}
}
</script>
<template><aside class="inference-demo" aria-label="Explore asserted and inferred relationships"><h5>Explore asserted and inferred relationships</h5><p>Use the same instrumented AHU as the other lessons. Its connection endpoints and interface directions support derived connectedTo paths. Its service domains are already asserted.</p><AceButton variant="secondary" :loading="busy" @click="run">Run inference</AceButton><p role="status">{{status}}</p><div v-if="result" class="toggle" role="group" aria-label="Graph statement provenance"><AceButton :variant="view==='asserted'?'secondary':'ghost'" :aria-pressed="view==='asserted'" @click="view='asserted'">Asserted statements</AceButton><AceButton :variant="view==='inferred'?'secondary':'ghost'" :aria-pressed="view==='inferred'" @click="view='inferred'">Inferred statements</AceButton></div><pre v-if="shown" tabindex="0" :aria-label="`${view} running-model graph`"><code>{{shown}}</code></pre></aside></template>
<style scoped>
.inference-demo{margin:24px 0;padding:20px;border:1px solid var(--ace-secondary-border);border-radius:var(--ace-radius-md);background:var(--ace-bg-soft);font-size:15px;line-height:1.6}.inference-demo h5{font-size:18px;margin:0 0 12px}.toggle{display:flex;gap:8px;flex-wrap:wrap}pre{max-height:340px;overflow:auto;white-space:pre;background:var(--ace-bg);padding:16px;font:13px/1.6 var(--ace-font-mono)}
</style>
