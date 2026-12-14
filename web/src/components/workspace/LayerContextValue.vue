<script setup lang="ts">
import {computed,ref} from 'vue';
import {AceButton} from '../../vendor/ace';
import {sourceLabel,selectSource,sourceIdentity} from '../../lib/layers';
import {displayName} from '../../lib/presentation-labels';
const props=defineProps<{value:unknown}>();
const limit=ref(20),array=computed(()=>Array.isArray(props.value)?props.value:null),entries=computed(()=>props.value&&typeof props.value==='object'&&!array.value?Object.entries(props.value):null);
const iri=computed(()=>typeof props.value==='string'&&/^(urn:|https?:)/.test(props.value)?props.value:null);
function label(key:string){const name=sourceLabel(sourceIdentity(key));return name==='Model item'?/^(urn:|https?:)/.test(key)?'Unlabelled model resource':displayName(key):name}
</script>
<template><div class="context-value"><template v-if="array"><ul><li v-for="(item,index) in array.slice(0,limit)" :key="index"><LayerContextValue :value="item"/></li></ul><AceButton v-if="array.length>limit" variant="link" @click="limit+=20">Show {{Math.min(20,array.length-limit)}} more values</AceButton></template><dl v-else-if="entries"><template v-for="[key,item] in entries" :key="key"><dt>{{label(key)}}</dt><dd><LayerContextValue :value="item"/></dd></template></dl><AceButton v-else-if="iri" variant="link" :data-source-id="iri" :title="iri" @click="selectSource(iri)">{{sourceLabel(iri)==='Model item'?'Unlabelled model resource':sourceLabel(iri)}}</AceButton><span v-else>{{value===null||value===undefined?'Not supplied':typeof value==='boolean'?(value?'Yes':'No'):String(value)}}</span></div></template>
<style scoped>.context-value{font-size:12px;overflow-wrap:anywhere}dl{display:grid;grid-template-columns:minmax(100px,1fr) minmax(0,1.3fr);gap:4px 8px;margin:6px 0}dt{color:var(--ace-text-muted)}dd{margin:0}ul{list-style:none;margin:0;padding:0}li{padding:2px 0}.context-value :deep(button){font-size:12px;text-align:left;white-space:normal}</style>
