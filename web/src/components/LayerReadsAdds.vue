<script setup lang="ts">
import { computed } from 'vue';
import { layerDescriptions, type LearningLayer } from '../data/layer-learning';
import evidence from '../data/layer-learning-evidence.json' with {type:'json'};
const props=defineProps<{layer?:LearningLayer}>();
const rows=computed(()=>layerDescriptions.filter(item=>!props.layer||item.id===props.layer));
const counts=(evidence as typeof evidence&{layerCounts?:Record<string,{reads:number;adds:number;supported:number;required:number;designerInputs?:number}>}).layerCounts;
</script>
<template><div class="layer-table"><table><caption>One two-zone S223 model, five uses</caption><thead><tr><th scope="col">Use</th><th scope="col">Reads</th><th scope="col">You add</th></tr></thead><tbody><tr v-for="item in rows" :key="item.id"><th scope="row">{{item.title}}</th><td>{{item.reads}}</td><td><strong>{{counts?.[item.id]?.designerInputs??0}} required inputs</strong><p>{{item.adds}}</p></td></tr></tbody></table><p>Reuse settings already supplied by the model or example. Your additional inputs are the values you choose to enter or override.</p><details><summary>Inspect the captured model-resource inventory</summary><p v-for="item in rows" :key="item.id">{{item.title}}: {{counts?.[item.id]?.reads??0}} model resources. Defaults and implementation records describe supplied software context, rather than a list of values for you to enter.</p></details></div></template>
<style scoped>
.layer-table{overflow:auto;margin:20px 0}table{border-collapse:collapse;width:100%;font-size:14px;line-height:1.6}caption{text-align:left;font-weight:600;padding:0 0 12px}th,td{vertical-align:top;text-align:left;padding:12px;border:1px solid var(--ace-border)}thead{background:var(--ace-bg-soft)}th{color:var(--ace-text)}td{color:var(--ace-text-muted)}small{display:block;margin-top:8px;color:var(--ace-text)}.layer-table>p{font-size:13px;color:var(--ace-text-muted)}
</style>
