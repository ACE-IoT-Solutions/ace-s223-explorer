<script setup lang="ts">
import {computed,ref,watch} from 'vue';
import {AceButton,AceCheckbox,AceField,AceNumberInput} from '../../vendor/ace';
import type {SimulationInputs,SimulationRequest} from '../../../../contracts/simulation-generated';
const props=defineProps<{inputs:SimulationInputs|null;request:SimulationRequest;busy:boolean}>();
const emit=defineEmits<{run:[request:SimulationRequest]}>();
const choice=ref(''),value=ref<number|null>(1),occupied=ref(true);
const selected=computed(()=>props.inputs?.faults[Number(choice.value)]??null);
watch(()=>props.request,request=>{occupied.value=request.occupied??true},{immediate:true});
watch(()=>props.inputs,()=>{choice.value='';value.value=1});
watch(selected,item=>{if(item)value.value=item.field==='fanSpeedMultipliers'?item.minimum:item.maximum});
function run(fault:boolean){
 const request:SimulationRequest=JSON.parse(JSON.stringify(props.request));delete request.faults;
 if(request.network)delete request.network.faults;
 request.occupied=occupied.value;
 const item=selected.value;if(fault&&item&&value.value!==null)request.faults={temperatureSensorBiasC:{},stuckValvePositions:{},stuckDamperPositions:{},fanSpeedMultipliers:{},[item.field]:{[item.id]:value.value}};
 emit('run',request);
}
</script>
<template><section v-if="inputs" class="fault-experiment" aria-label="Physical fault experiment"><h3>Run a physical fault experiment</h3><p>Controllers remain active. Choose an actual model target and compare its faulted run with a healthy run using the same assumptions. An injected physical fault can remain undetected by the applicable APAR rules.</p><AceCheckbox v-model="occupied" class="operating-choice">Occupied operating boundary</AceCheckbox><AceField for="physical-fault-target" label="Fault target"><select id="physical-fault-target" v-model="choice" :disabled="busy||!inputs.supported"><option value="">Choose a model target</option><option v-for="(item,index) in inputs.faults" :key="item.field+'-'+item.id" :value="String(index)">{{item.label}} · {{item.field==='temperatureSensorBiasC'?'temperature bias':item.field==='fanSpeedMultipliers'?'actual fan speed fraction':'stuck position'}} ({{item.unit}})</option></select></AceField><AceField v-if="choice!==''&&selected" for="physical-fault-value" :label="`Fault value (${selected.unit})`"><AceNumberInput id="physical-fault-value" v-model="value" :min="selected.minimum" :max="selected.maximum" :step=".1" :disabled="busy"/></AceField><p v-if="!inputs.supported">This model is available for authoring and generated views, but its physical plant is not supported for simulation.</p><ul v-if="inputs.diagnostics.length" class="artifact-diagnostics"><li v-for="(item,index) in inputs.diagnostics" :key="index"><strong>{{item.code}}</strong>{{item.message}}</li></ul><div class="actions"><AceButton variant="secondary" :disabled="busy||!inputs.supported" @click="run(false)">Run healthy comparison</AceButton><AceButton :disabled="busy||!inputs.supported||choice===''||value===null" @click="run(true)">Run selected fault</AceButton></div></section></template>
<style scoped>.fault-experiment{padding:16px;border:1px solid var(--ace-border);border-radius:var(--ace-radius-md);margin:20px 0;display:grid;gap:12px}.fault-experiment h3{font-size:20px}.operating-choice{display:flex;gap:10px;align-items:center}.actions{display:flex;gap:12px;flex-wrap:wrap}</style>
