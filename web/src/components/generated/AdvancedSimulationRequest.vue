<script setup lang="ts">
import {ref,watch} from 'vue';
import {AceButton,AceField} from '../../vendor/ace';
import type {SimulationRequest} from '../../types/artifacts';
import JsonSourceField from './JsonSourceField.vue';
import instrumented from '../../../../examples/apar-instrumented-ahu-request.json';
const props=defineProps<{request:unknown;busy:boolean}>();
const emit=defineEmits<{run:[request:SimulationRequest]}>();
const text=ref(''),error=ref('');
watch(()=>props.request,value=>{text.value=JSON.stringify(value,null,2);error.value=''},{immediate:true});
function run(){try{const request=JSON.parse(text.value);error.value='';emit('run',request)}catch{error.value='Enter valid simulation request JSON.'}}
</script>
<template>
 <details class="advanced-simulation"><summary>Advanced simulation request</summary><p>Use the complete native request for explicit physical parameters, measurement offsets and stuck actuator positions. Fault targets must exist in the current model; the engine checks their eligibility. These educational assumptions are kept separate from the RDF model.</p><AceButton variant="secondary" :disabled="busy" @click="text=JSON.stringify(instrumented,null,2)">Load instrumented AHU assumptions</AceButton><AceButton variant="ghost" :disabled="busy" @click="text=JSON.stringify(request,null,2)">Use current form values</AceButton><JsonSourceField id="advanced-simulation-request" v-model="text" label="Simulation request JSON" :rows="14"/><AceField v-if="error" label="Request error" :error="error"/><AceButton :loading="busy" @click="run">Run advanced simulation</AceButton>
 </details>
</template>
<style scoped>
.advanced-simulation{margin:20px 0;padding:16px;border:1px solid var(--ace-border);border-radius:var(--ace-radius-md);font-size:14px;line-height:1.6}.advanced-simulation summary{font-weight:700;cursor:pointer}.advanced-simulation :deep(.ace-button){margin-right:8px;margin-bottom:8px}
</style>
