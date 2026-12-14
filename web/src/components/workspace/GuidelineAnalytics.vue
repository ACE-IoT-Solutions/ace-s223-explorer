<script setup lang="ts">
import {ref,watch} from 'vue';
import {AceBadge,AceButton} from '../../vendor/ace';
import {compileResult,readOnlyDataset,readOnlyGraph,simulation} from '../../lib/project';
import {inspectGuideline36,readEngineOperations} from '../../lib/wasm';
import {selectSource,sourceLabel} from '../../lib/layers';
import type {G36AnalyticsChannel} from '../../../../contracts/g36-generated';
const channels=ref<G36AnalyticsChannel[]>([]);let revision=0;
watch([compileResult,readOnlyDataset,readOnlyGraph],async()=>{const token=++revision,dataset=readOnlyDataset.value??readOnlyGraph.value??compileResult.value?.dataset;channels.value=[];if(!dataset)return;try{if(!(await readEngineOperations()).includes('inspect_guideline36'))return;const result=await inspectGuideline36(dataset);if(token===revision&&'configurations' in result)channels.value=result.analyticsChannels??[]}catch{/* Other analytics layers retain their own diagnostics. */}},{immediate:true});
function sample(iri:string){return simulation.value?.series.find(series=>series.propertyId===iri)?.samples.at(-1)}
</script>
<template><section v-if="channels.length" class="guideline-analytics panel" aria-label="Source-generated Guideline 36 terminal alarms"><h2>Guideline 36 terminal alarm outputs</h2><p>These are outputs of the imported terminal sequences. The source’s terminal scope is separate from AHU fault assessment.</p><ul><li v-for="channel in channels" :key="channel.propertyIri"><AceButton variant="link" :data-property-id="channel.propertyIri" @click="selectSource(channel.propertyIri)">{{channel.label}}</AceButton><span>{{sourceLabel(channel.ownerIri)}}</span><AceBadge :tone="sample(channel.propertyIri)?'info':'neutral'">{{sample(channel.propertyIri)?`Source output ${sample(channel.propertyIri)!.value}`:'No simulated source output'}}</AceBadge><small>{{channel.sourceSequence}} · {{channel.sourcePort}} · {{channel.scope}}</small></li></ul></section></template>
<style scoped>.guideline-analytics{padding:16px;font-size:14px}.guideline-analytics h2{font-size:20px}.guideline-analytics p{font-size:13px}.guideline-analytics ul{list-style:none;padding:0;max-height:350px;overflow:auto}.guideline-analytics li{display:flex;align-items:center;gap:10px;flex-wrap:wrap;border-bottom:1px solid var(--ace-border);padding:8px}.guideline-analytics small{display:block;flex-basis:100%;color:var(--ace-text-muted);overflow-wrap:anywhere}</style>
