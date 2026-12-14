<script setup lang="ts">
import {useId} from 'vue';
import {AceField} from '../../vendor/ace';
import type {EditorChoice} from '../../../../contracts/editor-generated';
defineProps<{label:string;choices:EditorChoice[];modelValue:string|null;disabled?:boolean}>();
const emit=defineEmits<{'update:modelValue':[value:string|null]}>();
const id=useId();
</script>
<template>
 <AceField :for="id" :label="label" hint="Choose the declared service before placing this component."><select :id="id" :value="modelValue??''" :disabled="disabled" @change="emit('update:modelValue',($event.target as HTMLSelectElement).value||null)"><option value="">Choose a service</option><option v-for="choice in choices" :key="choice.value" :value="choice.value">{{choice.label}}</option></select></AceField>
</template>
