<script setup lang="ts">
import {AceCheckbox,AceNumberInput,AceTextInput} from '../../vendor/ace';
import type {ControlValue} from '../../../../contracts/generated';
const props=defineProps<{modelValue:ControlValue;label:string;disabled?:boolean}>();
const emit=defineEmits<{'update:modelValue':[value:ControlValue]}>();
function arrayValue(index:number,value:ControlValue){if(props.modelValue.type!=='array')return;const next=[...props.modelValue.value];next[index]=value;emit('update:modelValue',{type:'array',value:next})}
</script>
<template><fieldset v-if="modelValue.type==='array'" class="array-value"><legend>{{label}}</legend><ControlValueField v-for="(value,index) in modelValue.value" :key="index" :model-value="value" :label="`${label} [${index+1}]`" :disabled="disabled" @update:model-value="arrayValue(index,$event)"/></fieldset><AceCheckbox v-else-if="modelValue.type==='boolean'" :model-value="modelValue.value" :disabled="disabled" @update:model-value="emit('update:modelValue',{type:'boolean',value:$event})">{{label}}</AceCheckbox><AceNumberInput v-else-if="modelValue.type==='real'||modelValue.type==='integer'" :aria-label="label" :model-value="modelValue.value" :step="modelValue.type==='integer'?1:.1" :disabled="disabled" @update:model-value="$event!==null&&emit('update:modelValue',{type:modelValue.type,value:$event})"/><AceTextInput v-else :aria-label="label" :model-value="modelValue.value" :disabled="disabled" @update:model-value="emit('update:modelValue',{type:modelValue.type,value:$event})"/></template>
<style scoped>.array-value{display:grid;gap:8px;padding:10px;border:1px solid var(--ace-border);border-radius:var(--ace-radius-md)}legend{font-size:13px}</style>
