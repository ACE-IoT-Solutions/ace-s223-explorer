<script setup lang="ts">
import {computed} from 'vue';
const props=defineProps<{label:string;unit:string;color:string;samples:{timeSeconds:number;value:number}[]}>();
const finite=computed(()=>props.samples.filter(s=>Number.isFinite(s.timeSeconds)&&Number.isFinite(s.value)));
const extent=computed(()=>{
 const xs=finite.value.map(s=>s.timeSeconds),ys=finite.value.map(s=>s.value);let min=Math.min(...ys),max=Math.max(...ys);
 if(!ys.length)return{x0:0,x1:1,min:0,max:1};if(min===max){min-=.5;max+=.5}
 return{x0:Math.min(...xs),x1:Math.max(...xs),min,max};
});
const x=(value:number)=>72+(value-extent.value.x0)/(extent.value.x1-extent.value.x0||1)*500;
const y=(value:number)=>164-(value-extent.value.min)/(extent.value.max-extent.value.min)*140;
const points=computed(()=>finite.value.map(s=>`${x(s.timeSeconds)},${y(s.value)}`).join(' '));
const ticks=computed(()=>[0,.5,1].map(r=>({time:extent.value.x0+r*(extent.value.x1-extent.value.x0),value:extent.value.min+r*(extent.value.max-extent.value.min)})));
const number=(n:number)=>Math.abs(n)>=1000?n.toFixed(0):Number(n.toPrecision(4)).toString();
</script>
<template><svg class="trend-chart" viewBox="0 0 600 224" role="img" :aria-label="`${label}: ${unit} versus time in seconds`"><title>{{label}} over simulation time</title><g v-for="tick in ticks" :key="tick.time+'-'+tick.value"><line x1="72" x2="572" :y1="y(tick.value)" :y2="y(tick.value)" class="grid"/><text x="64" :y="y(tick.value)+4" text-anchor="end">{{number(tick.value)}}</text><text :x="x(tick.time)" y="186" text-anchor="middle">{{number(tick.time)}}</text></g><path d="M72 24V164H572" class="axis"/><polyline :points="points" fill="none" :stroke="color" stroke-width="2"/><text x="322" y="212" text-anchor="middle">Time (s)</text><text x="10" y="15">{{unit}}</text></svg></template>
<style scoped>.trend-chart{display:block;width:100%;height:auto!important;min-height:180px;margin:12px 0;background:var(--ace-bg);border-radius:var(--ace-radius-md)}text{font:12px var(--ace-font-body);fill:var(--ace-text-muted)}.axis{fill:none;stroke:var(--ace-text-muted)}.grid{stroke:var(--ace-border);stroke-dasharray:3 4}</style>
