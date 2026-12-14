<script setup lang="ts">
import { computed } from 'vue';
import { layerDescriptions, type LearningLayer } from '../data/layer-learning';
import evidence from '../data/layer-learning-evidence.json' with {type:'json'};
const props=defineProps<{layer?:LearningLayer}>();
const rows=computed(()=>layerDescriptions.filter(item=>!props.layer||item.id===props.layer));
const counts=(evidence as typeof evidence&{layerCounts?:Record<string,{reads:number;adds:number;supported:number;required:number}>}).layerCounts;
</script>
<template><div class="layer-table"><table><caption>One S223 model, with inputs and settings for each use · small authored AHU</caption><thead><tr><th scope="col">Layer</th><th scope="col">Uses from the model</th><th scope="col">Inputs and settings used</th></tr></thead><tbody><tr v-for="item in rows" :key="item.id"><th scope="row">{{item.title}}</th><td>{{item.reads}}<small v-if="counts?.[item.id]">{{counts[item.id]!.reads}} model resources · {{counts[item.id]!.supported}} / {{counts[item.id]!.required}} requirements satisfied</small></td><td>{{item.adds}}<small v-if="counts?.[item.id]">{{counts[item.id]!.adds}} supplied context records in this captured example</small></td></tr></tbody></table><p>These counts describe model resources and supplied context records, including defaults and implementation details. They come from the native manifest for the named teaching model. The workspace reports its current model and context; the recognised two-zone example has different counts.</p></div></template>
<style scoped>
.layer-table{overflow:auto;margin:20px 0}table{border-collapse:collapse;width:100%;font-size:14px;line-height:1.6}caption{text-align:left;font-weight:600;padding:0 0 12px}th,td{vertical-align:top;text-align:left;padding:12px;border:1px solid var(--ace-border)}thead{background:var(--ace-bg-soft)}th{color:var(--ace-text)}td{color:var(--ace-text-muted)}small{display:block;margin-top:8px;color:var(--ace-text)}.layer-table>p{font-size:13px;color:var(--ace-text-muted)}
</style>
