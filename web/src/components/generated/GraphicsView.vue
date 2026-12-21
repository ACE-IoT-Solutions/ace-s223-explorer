<script setup lang="ts">
import {spatialOperator,faultAwareOperatorSvg,type InjectedFault} from '../../lib/spatial-operator';
import {selectSource,sourceLabel} from '../../lib/layers';
import {computed,nextTick,onUnmounted,ref,watch} from 'vue';
import {editorIdle,whenEditorIdle} from '../../lib/editor-activity';
import SimulationProgress from '../workspace/SimulationProgress.vue';
import {AceBadge,AceButton,AceField,AceNumberInput} from '../../vendor/ace';
import type {PointSeries,Scene} from '../../types/artifacts';
import type {AparEvaluation,AparInstance} from '../../../../contracts/fdd-generated';
import type {OperatorOutput} from '../../../../contracts/operator-generated';
import {readEngineOperations,renderOperator} from '../../lib/wasm';
const props=defineProps<{scene:Scene;svg:string|null;series:PointSeries[];aparInstances:AparInstance[];aparEvaluation:AparEvaluation|null;injectedFaults?:InjectedFault[];stale?:boolean;simulationRunning?:boolean;simulationTime?:number|null}>();
const emit=defineEmits<{pending:[value:boolean]}>();
const viewport=ref<HTMLElement|null>(null),zoom=ref<number|null>(100),displayMode=ref<'spatial'|'operator'|'engineering'>('spatial');
const imageWidth=computed(()=>zoom.value===null?'100%':`${(displayMode.value==='operator'&&output.value?output.value.width:displayMode.value==='spatial'&&output.value?.spatialSvg?output.value.spatialWidth:props.scene.width)*zoom.value/100}px`);
function pan(left:number,top:number){viewport.value?.scrollBy({left,top,behavior:'smooth'})}
const sampleIndex=ref(0),clock=ref<number|null>(null),maximumAge=ref<number|null>(null),output=ref<OperatorOutput|null>(null),status=ref('Preparing operator display');
const sampleCount=computed(()=>Math.max(0,...props.series.map(series=>series.samples.length)));
watch(sampleCount,count=>{sampleIndex.value=Math.max(0,count-1)},{immediate:true});
let revision=0,disposed=false;
watch(()=>[props.scene,props.series,props.aparInstances,props.aparEvaluation,props.injectedFaults,sampleIndex.value,clock.value,maximumAge.value,editorIdle.value],async()=>{
 const token=++revision;emit('pending',true);if(!editorIdle.value){status.value='Previous display · waiting for editor interaction';return}status.value=output.value?'Updating operator display':'Preparing operator display';
 try{
  const operations=await readEngineOperations();if(token!==revision||disposed)return;
  if(!operations.includes('render_operator')){output.value=null;status.value='The current engine provides the engineering graphic. A matching engine update is needed for operator readings.';return}
  const options={sampleIndex:sampleCount.value?sampleIndex.value:null,currentTimeSeconds:clock.value,staleAfterSeconds:maximumAge.value,aparInstances:props.aparInstances,aparEvaluation:props.aparEvaluation,injectedFaults:props.injectedFaults??[]};
  const result=await renderOperator(props.scene,props.series,options);
  await whenEditorIdle();if(token!==revision||disposed)return;output.value=result;await nextTick();if(token!==revision||disposed)return;status.value='Operator display ready';
 }catch(error){if(token===revision&&!disposed){output.value=null;status.value=String(error)}}finally{if(token===revision&&!disposed)emit('pending',false)}
},{immediate:true});
onUnmounted(()=>{disposed=true;revision++;emit('pending',false)});
const pointReadings=computed(()=>[...new Map((output.value?.readings??[]).map(reading=>[reading.propertyId,reading])).values()]);
const modelReadings=computed(()=>pointReadings.value.filter(reading=>reading.quality==='model-value'));
function owners(propertyId:string){return [...new Set(output.value?.readings.filter(reading=>reading.propertyId===propertyId).map(reading=>sourceLabel(reading.symbolId)))].join(', ')}
const displayedSvg=computed(()=>displayMode.value==='spatial'?spatialOperator(props.scene,props.svg,output.value,props.injectedFaults??[]):displayMode.value==='engineering'?props.svg??'':faultAwareOperatorSvg(output.value?.svg??'',props.injectedFaults??[]));
function quality(iri:string,fallback:string){return props.injectedFaults?.some(fault=>fault.iri===iri)?'fault-injected':fallback}
function qualityLabel(iri:string,value:string){return quality(iri,value).replaceAll('-',' ')}
function qualityTone(iri:string,value:string){const state=quality(iri,value);return state==='good'?'success':state==='fault-injected'?'danger':state==='model-value'?'info':state==='missing'?'neutral':'warning'}

function download(){if(!displayedSvg.value)return;const url=URL.createObjectURL(new Blob([displayedSvg.value],{type:'image/svg+xml'})),anchor=document.createElement('a');anchor.href=url;anchor.download=displayMode.value==='engineering'?'system-graphic.svg':'operator-display.svg';anchor.click();URL.revokeObjectURL(url)}
</script>
<template>
 <article class="panel output-panel artifact-panel graphics-panel"><div class="panel-heading"><div><span class="eyebrow">OPERATIONS AND ENGINEERING</span><h2>System graphic</h2></div><AceButton variant="secondary" :disabled="!displayedSvg" @click="download">Download SVG</AceButton></div>
 <details class="graphic-description"><summary>About this display <SimulationProgress v-if="simulationRunning" :elapsed="simulationTime"/><span v-else class="display-status">{{status}}</span></summary><p>The model’s physical connections, equipment and sampled values share one spatial display. Select a reading to trace the same Property through every layer.</p></details><p v-if="stale" class="previous-result" role="status">Previous model results are shown while the updated layers run.</p>
 <div class="display-modes" role="group" aria-label="Graphic view"><AceButton :variant="displayMode==='spatial'?'secondary':'ghost'" :aria-pressed="displayMode==='spatial'" @click="displayMode='spatial'">Spatial HMI</AceButton><AceButton :variant="displayMode==='operator'?'secondary':'ghost'" :aria-pressed="displayMode==='operator'" @click="displayMode='operator'">Reading summary</AceButton><AceButton :variant="displayMode==='engineering'?'secondary':'ghost'" :aria-pressed="displayMode==='engineering'" @click="displayMode='engineering'">Symbols only</AceButton></div>
 <div class="graphics-tools" role="toolbar" aria-label="Generated graphic controls"><AceButton variant="ghost" size="sm" @click="pan(-180,0)">Scroll left</AceButton><AceButton variant="ghost" size="sm" @click="pan(180,0)">Scroll right</AceButton><AceButton variant="ghost" size="sm" @click="pan(0,-180)">Scroll up</AceButton><AceButton variant="ghost" size="sm" @click="pan(0,180)">Scroll down</AceButton><AceNumberInput aria-label="Generated graphic zoom percent" v-model="zoom" :min="25" :max="250" :step="10" unit="%" placeholder="Fit" /><AceButton variant="secondary" size="sm" @click="zoom=null">Fit graphic</AceButton><AceButton variant="secondary" size="sm" @click="zoom=100">Native size</AceButton></div>
 <div v-if="displayedSvg" ref="viewport" class="generated-svg" tabindex="0" :style="{'--operator-width':imageWidth}" role="img" :aria-label="displayMode==='engineering'?'Generated process and instrumentation diagram':'Equipment operator display with sampled values'" v-html="displayedSvg"/><p v-else class="artifact-empty">The generator did not return an SVG graphic.</p>
 <details v-if="modelReadings.length" class="model-value-readings"><summary>Design values read from the model · {{modelReadings.length}}</summary><ul><li v-for="reading in modelReadings" :key="reading.propertyId"><AceButton variant="link" :data-property-id="reading.propertyId" @click="selectSource(reading.propertyId)">{{reading.label}}</AceButton><span>{{reading.formattedValue}} {{reading.unitLabel}}</span><AceBadge tone="info">Model value</AceBadge></li></ul></details>
 <section class="binding-section"><h3>Point bindings</h3><div v-if="sampleCount" class="sample-scrubber"><label for="graphic-sample">Simulation sample</label><input id="graphic-sample" v-model.number="sampleIndex" type="range" min="0" :max="sampleCount-1" step="1"><span>{{sampleIndex+1}} of {{sampleCount}}</span></div>
 <details class="sample-clock"><summary>Sample freshness settings</summary><p>Use the same time clock as the supplied trace. Leave values empty to use the model engine’s defaults.</p><div class="clock-fields"><AceField for="graphic-clock" label="Current sample-clock time (seconds)"><AceNumberInput id="graphic-clock" v-model="clock" /></AceField><AceField for="graphic-age" label="Maximum sample age (seconds)"><AceNumberInput id="graphic-age" v-model="maximumAge" /></AceField></div></details>
 <p v-if="output&&!output.readings.length" class="artifact-empty">No point bindings were generated.</p><ul v-if="output" class="binding-list"><li v-for="reading in pointReadings" :key="`${reading.propertyId}-${reading.symbolId}`" :data-property-id="reading.propertyId" :data-symbol-id="reading.symbolId" :data-quality="quality(reading.propertyId,reading.quality)" @click="selectSource(reading.propertyId)"><div><strong>{{reading.label}}</strong><code>{{reading.propertyId}}</code><small>On {{owners(reading.propertyId)}}</small></div><div class="binding-reading"><strong>{{reading.formattedValue}}<template v-if="reading.unitLabel">{{' '+reading.unitLabel}}</template></strong><AceBadge :tone="qualityTone(reading.propertyId,reading.quality)">{{qualityLabel(reading.propertyId,reading.quality)}}</AceBadge><small v-if="reading.timestamp!==null">t = {{reading.timestamp}} s</small></div></li></ul>
 </section><ul v-if="output?.diagnostics.length" class="artifact-diagnostics"><li v-for="(diagnostic,index) in output.diagnostics" :key="index"><strong>{{diagnostic.code}}</strong><span>{{diagnostic.message}}</span></li></ul>
 </article>
</template>
<style scoped>
.model-value-readings{margin:12px 0;font-size:13px}.model-value-readings summary{cursor:pointer;font-weight:600}.model-value-readings ul{list-style:none;padding:0}.model-value-readings li{display:flex;gap:10px;align-items:center;flex-wrap:wrap;border-bottom:1px solid var(--ace-border);padding:6px}.graphics-panel{grid-column:1/-1}.generated-svg{background:var(--ace-bg-panel);color:var(--ace-text);max-height:700px;overflow:auto}.generated-svg :deep(svg){width:var(--operator-width);max-width:none;max-height:none;height:auto}.graphic-description{font-size:12px;margin:4px 0}.graphic-description summary{cursor:pointer}.graphic-description summary :deep(.simulation-progress){margin-left:8px}.display-status::before{content:" · ";}.panel-heading .eyebrow{margin-bottom:2px;font-size:10px}.panel-heading h2{font-size:18px;margin:4px 0}.graphics-tools{display:flex;gap:8px;flex-wrap:nowrap;overflow-x:auto;align-items:center;margin:12px 0}.graphics-tools>*{flex-shrink:0}.graphics-tools>button:nth-child(-n+4){order:2}.graphics-tools :deep(.ace-number-input){width:210px}.sample-clock{font-size:14px;margin:16px 0}.sample-clock summary{cursor:pointer}.clock-fields{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:16px;margin-top:12px}.binding-reading{justify-items:end}
</style>
