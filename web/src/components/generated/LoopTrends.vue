<script setup lang="ts">
import {computed} from 'vue';
import type {SimulationResult} from '../../../../contracts/simulation-generated';
import {selectSource} from '../../lib/layers';
import SharedTrendChart from './SharedTrendChart.vue';
const props=defineProps<{result:SimulationResult}>();
const loops=computed(()=>props.result.pairedTrends.map(pair=>({
 id:pair.measuredProperty,label:pair.measuredLabel,unit:pair.unitLabel??pair.unit,
 series:[{iri:pair.measuredProperty,label:pair.measuredLabel,color:'var(--ace-secondary)',key:'measured' as const},{iri:pair.setpointProperty,label:pair.setpointLabel,color:'var(--ace-warning-text)',key:'setpoint' as const}].map(item=>({...item,samples:pair.samples.map(sample=>({timeSeconds:sample.timeSeconds,value:sample[item.key]}))}))
})));
</script>
<template><section v-if="loops.length" class="loop-trends" aria-label="Measured values and setpoints"><h3>Measured and setpoint · one scale per loop</h3><article v-for="loop in loops" :key="loop.id"><h4>{{loop.label}}</h4><div class="legend"><button v-for="series in loop.series" :key="series.iri" type="button" :data-property-id="series.iri" :style="{color:series.color}" @click="selectSource(series.iri)">{{series.label}}</button></div><SharedTrendChart :label="loop.label" :unit="loop.unit" :series="loop.series"/></article></section></template>
<style scoped>.loop-trends article{padding:12px 0;border-top:1px solid var(--ace-border)}h4{font-size:16px}.legend{display:flex;gap:12px;flex-wrap:wrap}.legend button{font:inherit;font-size:13px;background:none;border:0;text-decoration:underline;cursor:pointer}</style>
