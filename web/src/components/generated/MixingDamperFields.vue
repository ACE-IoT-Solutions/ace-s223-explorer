<script setup lang="ts">
import {AceButton,AceCheckbox,AceField,AceNumberInput,AceTextInput} from '../../vendor/ace';
import type {NetworkParameters,MixingDamperModel} from '../../../../contracts/simulation-generated';
const props=defineProps<{modelValue:NetworkParameters}>();
const emit=defineEmits<{'update:modelValue':[value:NetworkParameters]}>();
function toggle(enabled:boolean){const next=JSON.parse(JSON.stringify(props.modelValue));if(enabled)next.mixingDamper={damperId:'',commandProperty:'',minimumOutdoorFraction:0};else delete next.mixingDamper;emit('update:modelValue',next)}
function field<K extends keyof MixingDamperModel>(key:K,value:MixingDamperModel[K]){if(props.modelValue.mixingDamper)emit('update:modelValue',{...props.modelValue,mixingDamper:{...props.modelValue.mixingDamper,[key]:value}})}
</script>
<template><fieldset class="mixing-fields"><legend>Modulating outdoor-air damper</legend><AceCheckbox :model-value="!!modelValue.mixingDamper" @update:model-value="toggle">Use the modeled mixing damper</AceCheckbox><template v-if="modelValue.mixingDamper"><AceField label="Outdoor-air damper resource"><AceTextInput :model-value="modelValue.mixingDamper.damperId" @update:model-value="field('damperId',$event)"/></AceField><AceField label="Damper command Property"><AceTextInput :model-value="modelValue.mixingDamper.commandProperty" @update:model-value="field('commandProperty',$event)"/></AceField><AceField label="Minimum outdoor fraction"><AceNumberInput :model-value="modelValue.mixingDamper.minimumOutdoorFraction" :min="0" :max="1" :step=".01" @update:model-value="$event!==null&&field('minimumOutdoorFraction',$event)"/></AceField><AceButton variant="link" @click="toggle(false)">Use fixed outdoor-air fraction</AceButton></template></fieldset></template>
<style scoped>.mixing-fields{margin-top:16px;display:grid;gap:12px;padding:14px;border:1px solid var(--ace-border);border-radius:var(--ace-radius-md)}legend{font-weight:600;font-size:14px}</style>
