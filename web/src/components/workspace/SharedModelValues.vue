<script setup lang="ts">
import {nativeUnitLabel} from '../../lib/native-unit-labels';
import {computed} from 'vue';
import {AceButton} from '../../vendor/ace';
import {modelContextValues,type ModelContextValue} from '../../lib/layer-context';
import {focusTarget,readOnlyMode} from '../../lib/project';
import {selectSource} from '../../lib/layers';
const props=defineProps<{values?:Record<string,ModelContextValue>}>();
const displayed=computed(()=>props.values??modelContextValues.value);
const rows=computed(()=>[...new Map(Object.values(displayed.value).map(value=>[value.iri,value])).values()]);
function edit(iri:string){selectSource(iri);focusTarget.value=iri;window.dispatchEvent(new CustomEvent('workspace-model-action',{detail:{kind:'inspect',iri}}))}
</script>
<template><section v-if="Object.keys(displayed).length" class="shared-model-values" aria-label="Shared design values"><h3>Design values read from the model</h3><p>Edit the Property once to update every consumer.</p><div v-for="value in rows" :key="value.iri" class="shared-value" :data-property-id="value.iri"><strong>{{value.label}}</strong><span>{{value.value}} {{nativeUnitLabel(value.unit)}}</span><AceButton variant="link" @click="edit(value.iri)">{{readOnlyMode?'Inspect model value':'Edit model value'}}</AceButton></div></section></template>
<style scoped>.shared-model-values{padding:12px;background:var(--ace-bg);border:1px solid var(--ace-border);border-radius:var(--ace-radius-md);margin:12px 0}.shared-model-values h3{font-size:15px;margin:0}.shared-model-values p{font-size:12px;margin:5px 0}.shared-value{display:flex;gap:10px;flex-wrap:wrap;align-items:center;padding:8px 0;border-top:1px solid var(--ace-border);font-size:13px}.shared-value>strong{flex:1;min-width:140px}</style>
