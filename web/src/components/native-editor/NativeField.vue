<script setup lang="ts">
import { computed, ref, watch, useId } from 'vue';
import type { EditorFieldView, EditorOperation } from '../../../../contracts/editor-generated';
import {AceButton,AceField,AceMultiSelect,AceNumberInput,AceTextInput} from '../../vendor/ace';
const props = defineProps<{ field: EditorFieldView; disabled?: boolean }>();
const emit = defineEmits<{ operation: [operation: EditorOperation] }>();
const id = useId();
const error = ref('');
const search=ref('');
watch(()=>props.field.target,()=>{search.value=''});
function choiceVisible(label:string,value:string){return `${label} ${value}`.toLowerCase().includes(search.value.toLowerCase())}
const jsonDraft = ref('');
watch(() => props.field.value, value => { jsonDraft.value = JSON.stringify(value, null, 2); error.value = ''; }, { immediate: true });
const structured = computed(() => props.field.input.endsWith('Json') || props.field.input === 'nullableBoolean');
const selected = computed(() => structured.value ? JSON.stringify(props.field.value ?? null) : String(props.field.value ?? ''));
const selectedMany = computed(() => Array.isArray(props.field.value) ? props.field.value.map(value => structured.value ? JSON.stringify(value) : String(value)) : []);
const isMultiple = computed(() => props.field.input.startsWith('multiselect'));
function send(value: unknown) {
  error.value = '';
  emit('operation', { op: 'set', target: props.field.target, field: props.field.field, value });
}
function change(event: Event) {
  const control = event.target as HTMLSelectElement;
  try {
    if(props.field.field==='binding'&&(control.value==='null'||control.value==='')){const port=(props.field.value as {port?:string}|null)?.port;if(!port)throw new Error();send({port,property:null});return}
    if (isMultiple.value) send([...control.selectedOptions].map(option => structured.value ? JSON.parse(option.value) : option.value));
    else send(structured.value ? JSON.parse(control.value) : control.value === '' && !props.field.required ? (props.field.field==='binding'?{port:(props.field.value as {port:string}).port,property:null}:null) : control.value);
  } catch { error.value = 'This field value could not be decoded.'; }
}
function saveJson() { try { send(JSON.parse(jsonDraft.value)); } catch { error.value = 'Enter valid JSON before applying this field.'; } }
</script>
<template>
  <AceField class="native-field" :for="id" :label="field.label" :hint="field.help ?? undefined" :error="error">
    <label v-if="field.choices.length>24" class="choice-search">Search {{ field.label.toLowerCase() }} choices<AceTextInput v-model="search" type="search" :disabled="disabled" /></label>
    <select :id="id" v-if="field.input === 'nullableBoolean'" :aria-label="field.label" :value="selected" :disabled="disabled" @change="change"><option value="null">Unset</option><option value="true">Yes</option><option value="false">No</option></select>
    <fieldset v-else-if="isMultiple" :disabled="disabled" class="native-multiple"><AceMultiSelect :id="id" :aria-label="field.label" :model-value="selectedMany" :options="field.choices" @update:model-value="send(structured ? $event.map(value=>JSON.parse(value)) : $event)" /></fieldset>
    <select :id="id" v-else-if="field.input.startsWith('select')" :aria-label="field.label" :multiple="isMultiple" :size="isMultiple ? Math.min(6, Math.max(3, field.choices.length)) : undefined" :value="isMultiple ? selectedMany : selected" :disabled="disabled" :required="field.required" @change="change">
      <option v-if="!isMultiple && !field.required" :value="structured ? 'null' : ''">Unassigned</option>
      <option v-if="!isMultiple && selected && selected !== 'null' && !field.choices.some(choice => choice.value === selected)" :value="selected">Current unavailable value: {{ selected }}</option>
      <option v-for="choice in field.choices" :key="choice.value" :value="choice.value" :hidden="!choiceVisible(choice.label,choice.value)">{{ choice.label }}</option>
    </select>
    <template v-else-if="field.input === 'json'"><textarea :id="id" v-model="jsonDraft" :aria-label="field.label" :disabled="disabled" spellcheck="false" /><AceButton variant="secondary" :disabled="disabled" @click="saveJson">Apply {{ field.label.toLowerCase() }}</AceButton></template>
    <AceNumberInput v-else-if="field.input === 'number' || field.input === 'nullableNumberText'" :id="id" :aria-label="field.label" :model-value="field.value === null ? null : Number(field.value)" :disabled="disabled" @update:model-value="send(field.input === 'nullableNumberText' && $event !== null ? String($event) : $event)" />
    <AceTextInput v-else :id="id" :aria-label="field.label" :model-value="String(field.value ?? '')" :disabled="disabled" @change="send(field.input === 'nullableText' && ($event.target as HTMLInputElement).value === '' ? null : ($event.target as HTMLInputElement).value)" />
  </AceField>
</template>
<style scoped>
.native-field{margin:16px 0;min-width:0;font-size:14px}.native-field textarea{min-height:160px;font-family:monospace}.native-multiple{margin:0;padding:0;border:0;min-width:0}
</style>
