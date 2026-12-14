<script setup lang="ts">
import {computed} from 'vue';
const props=defineProps<{label:string;unit:string;series:{label:string;color:string;samples:{timeSeconds:number;value:number|null}[]}[]}>();
const extent=computed(()=>{const samples=props.series.flatMap(series=>series.samples).filter(sample=>sample.value!==null&&Number.isFinite(sample.value)&&Number.isFinite(sample.timeSeconds));let min=Math.min(...samples.map(sample=>sample.value!)),max=Math.max(...samples.map(sample=>sample.value!));if(!samples.length)return{x0:0,x1:1,min:0,max:1};if(min===max){min-=.5;max+=.5}return{x0:Math.min(...samples.map(sample=>sample.timeSeconds)),x1:Math.max(...samples.map(sample=>sample.timeSeconds)),min,max}});
const x=(value:number)=>68+(value-extent.value.x0)/(extent.value.x1-extent.value.x0||1)*500,y=(value:number)=>165-(value-extent.value.min)/(extent.value.max-extent.value.min)*140;
const segments=(samples:{timeSeconds:number;value:number|null}[])=>{
 const result:string[][]=[];let current:string[]=[];
 for(const sample of samples){if(sample.value===null||!Number.isFinite(sample.value)){if(current.length)result.push(current);current=[]}else current.push(`${x(sample.timeSeconds)},${y(sample.value)}`)}
 if(current.length)result.push(current);return result.map(segment=>segment.join(' '));
};
const number=(value:number)=>Number(value.toPrecision(4)).toString();
</script>
<template><svg viewBox="0 0 600 220" role="img" :aria-label="`${label}: measured and setpoint in ${unit} on a shared scale`"><g v-for="fraction in [0,.5,1]" :key="fraction"><line x1="68" x2="568" :y1="25+fraction*140" :y2="25+fraction*140"/><text x="60" :y="29+fraction*140" text-anchor="end">{{number(extent.max-fraction*(extent.max-extent.min))}}</text><text :x="68+fraction*500" y="187" text-anchor="middle">{{number(extent.x0+fraction*(extent.x1-extent.x0))}}</text></g><g v-for="series in series" :key="series.label" :data-series-label="series.label"><polyline v-for="(points,index) in segments(series.samples)" :key="index" :points="points" :stroke="series.color" fill="none" stroke-width="2"/></g><text x="68" y="15">{{unit}}</text><text x="318" y="211" text-anchor="middle">Time (s)</text></svg></template>
<style scoped>svg{display:block;width:100%;height:auto;min-height:180px;background:var(--ace-bg);border-radius:var(--ace-radius-md);margin:12px 0}text{font:12px var(--ace-font-body);fill:var(--ace-text-muted)}line{stroke:var(--ace-border);stroke-dasharray:3 4}</style>
