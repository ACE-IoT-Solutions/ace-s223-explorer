<script setup lang="ts">
import {computed,onUnmounted,ref,shallowRef} from 'vue';
import {AceButton} from '../vendor/ace';
import {generateGraphArtifacts} from '../lib/wasm';
import {moveLessonObservation,lessonSensor,observedProperty,supplyLocation,returnLocation} from '../lib/lesson-experiment';
import type {GeneratedArtifacts} from '../types/artifacts';
const before=shallowRef<GeneratedArtifacts|null>(null),after=shallowRef<GeneratedArtifacts|null>(null);
const busy=ref(false),status=ref('Move one Sensor observation from the supply outlet to the return inlet and compare the generated layers. Your workspace model is preserved.');
let disposed=false;onUnmounted(()=>{disposed=true});
const rows=computed(()=>after.value?.layers?.map(layer=>({layer,before:before.value?.layers?.find(previous=>previous.id===layer.id)}))??[]);
async function run(){
 busy.value=true;status.value='Generating layers before and after one observation-location change…';
 try{
  const response=await fetch(`${import.meta.env.BASE_URL}models/one-model-running.trig`);if(!response.ok)throw Error('Teaching model could not be loaded');
  const source=await response.text(),moved=moveLessonObservation(source);
  const baseline=await generateGraphArtifacts(source),updated=await generateGraphArtifacts(moved);if(disposed)return;
  before.value=baseline;after.value=updated;status.value='Comparison complete. The Sensor and observed Property identities stay fixed; its observation location changed. Read the actual layer requirements and diagnostics below.';
 }catch(error){if(!disposed)status.value=`Layer experiment could not finish: ${String(error)}`}
 finally{if(!disposed)busy.value=false}
}
</script>
<template><aside class="layer-demo" aria-label="Change one triple, watch the layers"><h5>Try it: change one triple</h5><p>Change <code>hasObservationLocation</code> for the supply Sensor. Keep <code>observes</code> and its Property unchanged.</p><dl><dt>Sensor</dt><dd><code>{{lessonSensor}}</code></dd><dt>Observed Property (unchanged)</dt><dd><code>{{observedProperty}}</code></dd><dt>Before</dt><dd><code>{{supplyLocation}}</code></dd><dt>After</dt><dd><code>{{returnLocation}}</code></dd></dl><AceButton variant="secondary" :loading="busy" @click="run">Move observation and regenerate layers</AceButton><p role="status">{{status}}</p><template v-if="after"><ul class="layer-results"><li v-for="row in rows" :key="row.layer.id"><strong>{{row.layer.label}}</strong><p>{{row.before?.coverage.supported??0}} / {{row.before?.coverage.total??0}} requirements satisfied → {{row.layer.coverage.supported}} / {{row.layer.coverage.total}}</p><ul><li v-for="(missing,index) in row.layer.coverage.missing" :key="index">{{missing.reason}}</li><li v-for="(diagnostic,index) in row.layer.diagnostics" :key="`diagnostic-${index}`">{{diagnostic.message}}</li></ul></li></ul><details v-if="after.diagnostics.length"><summary>Model and generator diagnostics</summary><ul><li v-for="(item,index) in after.diagnostics" :key="index">{{item.message}}</li></ul></details></template></aside></template>
<style scoped>
.layer-demo{margin:24px 0;padding:20px;border:1px solid var(--ace-border);border-radius:var(--ace-radius-md);background:var(--ace-bg-soft);font-size:15px;line-height:1.6}.layer-demo h5{font-size:18px;margin:0 0 12px}.layer-demo code{overflow-wrap:anywhere}.layer-demo dd{margin:0 0 8px}.layer-results{list-style:none;padding:0}.layer-results>li{margin:12px 0;padding:12px;border:1px solid var(--ace-border)}
</style>
