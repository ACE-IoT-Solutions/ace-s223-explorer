<script setup lang="ts">
import gainSetting from '../data/lesson-context-experiment.json' with {type:'json'};
import {computed,onUnmounted,ref,shallowRef} from 'vue';
import {AceButton} from '../vendor/ace';
import {readWorkspaceManifests,simulateGraph} from '../lib/wasm';
import {changeLessonGain,moveLessonObservation,lessonSensor,observedProperty,supplyLocation,returnLocation} from '../lib/lesson-experiment';
import type {GeneratedArtifacts,SimulationEnvelope,SimulationRequest} from '../types/artifacts';
type Summary=Awaited<ReturnType<typeof readWorkspaceManifests>>;
const comparisons=shallowRef<{kind:'observation'|'gain';before:Summary;after:Summary}[]>([]);
const before=shallowRef<Summary|null>(null),after=shallowRef<Summary|null>(null),experiment=ref<'observation'|'gain'>('observation');
const gainBefore=shallowRef<SimulationEnvelope|null>(null),gainAfter=shallowRef<SimulationEnvelope|null>(null);
const value=(run:SimulationEnvelope|null)=>run?.series.find(item=>item.propertyId===observedProperty)?.samples.at(-1)?.value;
const responseChanged=computed(()=>JSON.stringify(gainBefore.value?.series)!==JSON.stringify(gainAfter.value?.series));
const busy=ref(false),status=ref('Move one Sensor observation from the supply outlet to the return inlet and compare the generated layers. Your workspace model is preserved.');
let disposed=false;onUnmounted(()=>{disposed=true});
const rowsFor=(comparison:{before:Summary;after:Summary})=>comparison.after.layers.filter(layer=>['hmi','brick','analytics','simulation','control'].includes(layer.id)).map(layer=>({layer,before:comparison.before.layers.find(previous=>previous.id===layer.id),changed:comparison.before.fingerprints[layer.id]!==comparison.after.fingerprints[layer.id]||JSON.stringify(comparison.before.layers.find(previous=>previous.id===layer.id))!==JSON.stringify(layer)}));
async function run(){
 experiment.value='observation';busy.value=true;status.value='Generating layers before and after one observation-location change…';
 try{
  const response=await fetch(`${import.meta.env.BASE_URL}models/one-model-running.trig`);if(!response.ok)throw Error('Teaching model could not be loaded');
  const source=await response.text(),moved=moveLessonObservation(source);
  const baseline=await readWorkspaceManifests(source),updated=await readWorkspaceManifests(moved);if(disposed)return;
  before.value=baseline;after.value=updated;comparisons.value=[{kind:'observation',before:baseline,after:updated},...comparisons.value.filter(item=>item.kind!=='observation')];status.value='Comparison complete. The Sensor and observed Property identities stay fixed; its observation location changed. Read the actual layer requirements and diagnostics below.';
 }catch(error){if(!disposed)status.value=`Layer experiment could not finish: ${String(error)}`}
 finally{if(!disposed)busy.value=false}
}
async function runGain(){
 experiment.value='gain';busy.value=true;status.value='Comparing the same building model with two PI gains…';
 try{
  const [model,request]=await Promise.all([fetch(`${import.meta.env.BASE_URL}models/one-model-running.trig`),fetch(`${import.meta.env.BASE_URL}models/one-model-simulation-request.json`)]);
  if(!model.ok||!request.ok)throw Error('Teaching experiment could not be loaded');
  const source=await model.text(),changed=changeLessonGain(source),inputs=await request.json() as SimulationRequest;
  const baseline=await readWorkspaceManifests(source),updated=await readWorkspaceManifests(changed);
  const first=await simulateGraph(source,inputs),second=await simulateGraph(changed,inputs);
  if(disposed)return;if(!first.result||!second.result)throw Error([...first.diagnostics,...second.diagnostics].map(item=>item.message).join('; '));
  before.value=baseline;after.value=updated;comparisons.value=[...comparisons.value.filter(item=>item.kind!=='gain'),{kind:'gain',before:baseline,after:updated}];gainBefore.value=first;gainAfter.value=second;
  status.value='S223 equipment, connections and observations are unchanged. One S231 PI gain changed; compare the actual native response and the affected uses below.';
 }catch(error){if(!disposed)status.value=`PI experiment could not finish: ${String(error)}`}finally{if(!disposed)busy.value=false}
}
</script>
<template><aside class="layer-demo" aria-label="Change one triple, watch the layers"><h5>Predict, change, then follow the effects</h5><div class="experiment-predictions"><section><h6>Model edit</h6><p>Predict which location-dependent uses change when an observation moves. Its Property identity stays fixed.</p></section><section><h6>Algorithm setting</h6><p>PI gain: {{gainSetting.before}} → {{gainSetting.after}} with the same run inputs.</p><p>Predict what a PI gain changes. The S223 equipment and observations stay fixed; the response can change.</p></section></div><p>Change <code>hasObservationLocation</code> for the supply Sensor. Keep <code>observes</code> and its Property unchanged.</p><dl><dt>Sensor</dt><dd><code>{{lessonSensor}}</code></dd><dt>Observed Property (unchanged)</dt><dd><code>{{observedProperty}}</code></dd><dt>Before</dt><dd><code>{{supplyLocation}}</code></dd><dt>After</dt><dd><code>{{returnLocation}}</code></dd></dl><AceButton variant="secondary" :disabled="busy" :loading="busy&&experiment==='observation'" @click="run">Move observation and regenerate layers</AceButton><AceButton variant="secondary" :disabled="busy" @click="runGain">Change PI gain and compare response</AceButton><p role="status">{{status}}</p><p v-if="gainBefore&&gainAfter">Supply temperature at the end: {{value(gainBefore)?.toFixed(3)}} °C → {{value(gainAfter)?.toFixed(3)}} °C. {{responseChanged?'The sampled response changed.':'This run produced the same sampled response; a gain change does not guarantee a visible effect in every operating condition.'}}</p><div v-if="comparisons.length" class="comparison-results"><section v-for="comparison in comparisons" :key="comparison.kind"><h6>{{comparison.kind==='observation'?'Model edit: observation location':'Algorithm setting: PI gain'}}</h6><ul class="layer-results"><li v-for="row in rowsFor(comparison)" :key="row.layer.id"><strong>{{row.layer.label}} · {{row.changed?'model use changed':'model use unchanged'}}</strong><p>{{row.before?.coverage.supported??0}} / {{row.before?.coverage.total??0}} requirements satisfied → {{row.layer.coverage.supported}} / {{row.layer.coverage.total}}</p><ul><li v-for="(missing,index) in row.layer.coverage.missing" :key="index">{{missing.reason}}</li><li v-for="(diagnostic,index) in row.layer.diagnostics" :key="`diagnostic-${index}`">{{diagnostic.message}}</li></ul></li></ul><details v-if="comparison.after.diagnostics.length"><summary>Model and generator diagnostics</summary><ul><li v-for="(item,index) in comparison.after.diagnostics" :key="index">{{item.message}}</li></ul></details></section></div></aside></template>
<style scoped>
.comparison-results{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,260px),1fr));gap:16px}.comparison-results h6{font-size:16px}.experiment-predictions{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:16px}.experiment-predictions h6{font-size:16px;margin:0}.layer-demo{margin:24px 0;padding:20px;border:1px solid var(--ace-border);border-radius:var(--ace-radius-md);background:var(--ace-bg-soft);font-size:15px;line-height:1.6}.layer-demo h5{font-size:18px;margin:0 0 12px}.layer-demo code{overflow-wrap:anywhere}.layer-demo dd{margin:0 0 8px}.layer-results{list-style:none;padding:0}.layer-results>li{margin:12px 0;padding:12px;border:1px solid var(--ace-border)}
</style>
