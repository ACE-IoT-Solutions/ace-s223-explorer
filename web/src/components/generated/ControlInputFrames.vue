<script setup lang="ts">
import {computed,ref} from 'vue';
import {AceButton,AceField,AceNumberInput} from '../../vendor/ace';
import type {ControlValue} from '../../../../contracts/generated';
import ControlValueField from './ControlValueField.vue';
const props=defineProps<{modelValue:ControlValue[];label:string;disabled?:boolean}>();
const emit=defineEmits<{'update:modelValue':[values:ControlValue[]]}>();
const index=ref<number|null>(1),frame=computed(()=>props.modelValue[Math.min(props.modelValue.length-1,Math.max(0,(index.value??1)-1))]);
const clone=(value:ControlValue)=>JSON.parse(JSON.stringify(value));
function set(value:ControlValue){const next=JSON.parse(JSON.stringify(props.modelValue));next[(index.value??1)-1]=value;emit('update:modelValue',next)}
</script>
<template><div class="input-frames"><AceField :label="label"><ControlValueField v-if="modelValue[0]" :model-value="modelValue[0]" :label="label" :disabled="disabled" @update:model-value="emit('update:modelValue',modelValue.map(()=>clone($event)))"/></AceField><details v-if="modelValue.length>1"><summary>Individual input frames · {{modelValue.length}} samples</summary><AceField label="Input frame number"><AceNumberInput v-model="index" :min="1" :max="modelValue.length" :disabled="disabled"/></AceField><ControlValueField v-if="frame" :model-value="frame" :label="`${label} frame ${index}`" :disabled="disabled" @update:model-value="set"/></details><p v-else-if="!modelValue.length">A value is needed before this input can run.</p></div></template>
<style scoped>.input-frames{padding:12px 0;border-top:1px solid var(--ace-border)}details{margin-top:10px}summary{cursor:pointer;font-size:13px}</style>
