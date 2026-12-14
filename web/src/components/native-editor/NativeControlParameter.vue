<script setup lang="ts">
import {computed,ref,watch,useId} from 'vue';
import {AceButton,AceField,AceNumberInput,AceTextInput} from '../../vendor/ace';
import type {EditorControlParameter} from '../../../../contracts/editor-generated';
import type {ControlValue} from '../../../../contracts/generated';
const props=defineProps<{parameter:EditorControlParameter;disabled?:boolean;implementation?:string}>();
const parameterLabel=computed(()=>{const name=props.parameter.name,kind=props.implementation??'';if(name==='k')return /(?:PID|SupplyAirTemperature)/i.test(kind)?'Proportional gain':/Constant/.test(kind)?'Constant value':'Gain';return ({Ti:'Integral time (s)',Td:'Derivative time (s)',yMin:'Minimum output',yMax:'Maximum output',reverseActing:'Reverse acting',y_start:'Initial output',r:'Reset value',eOn:'Enable threshold',eOff:'Disable threshold'} as Record<string,string>)[name]??name.replace(/([a-z])([A-Z])/g,'$1 $2')});
const emit=defineEmits<{change:[value:ControlValue|null]}>();
const id=useId(),draft=ref(''),error=ref('');
const declaration=computed(()=>props.parameter.declaration);
const array=computed(()=>declaration.value.dimensions.length>0);
watch(()=>props.parameter.effective,value=>{draft.value=value&&value.type!=='expression'?(value.type==='array'?JSON.stringify(value.value,null,2):String(value.value)):'';error.value=''}, {immediate:true});
function number(value:number|null){if(value===null||!Number.isFinite(value)){error.value='Enter a finite number.';return}if(declaration.value.dataType==='integer'&&!Number.isInteger(value)){error.value='Enter a whole number for this Integer parameter.';return}error.value='';if(declaration.value.dataType==='integer')emit('change',{type:'integer',value});else emit('change',{type:'real',value})}
function text(){emit('change',{type:'string',value:draft.value})}
function arrayValue(){try{const value=JSON.parse(draft.value);if(!Array.isArray(value))throw new Error();emit('change',{type:'array',value});error.value=''}catch{error.value='Enter a JSON array of typed values. The model engine checks its shape and values.'}}
</script>
<template>
 <AceField class="control-parameter" :for="id" :label="parameterLabel" :error="error">
  <template v-if="array"><textarea :id="id" v-model="draft" :disabled="disabled" spellcheck="false" /><AceButton variant="secondary" :disabled="disabled" @click="arrayValue">Apply {{ parameter.name }}</AceButton></template>
  <select v-else-if="declaration.dataType==='enumeration'" :id="id" :disabled="disabled" :value="parameter.effective?.type==='enumeration'?parameter.effective.value:''" @change="emit('change',{type:'enumeration',value:($event.target as HTMLSelectElement).value})"><option value="" disabled>Choose a declared member</option><option v-for="member in declaration.enumerationMembers" :key="member" :value="member">{{ member }}</option></select>
  <select v-else-if="declaration.dataType==='boolean'" :id="id" :disabled="disabled" :value="parameter.effective?.type==='boolean'?String(parameter.effective.value):''" @change="emit('change',{type:'boolean',value:($event.target as HTMLSelectElement).value==='true'})"><option value="" disabled>Choose a value</option><option value="true">True</option><option value="false">False</option></select>
  <AceNumberInput v-else-if="declaration.dataType==='real'||declaration.dataType==='integer'" :id="id" :model-value="parameter.effective?.type==='real'||parameter.effective?.type==='integer'?parameter.effective.value:null" :disabled="disabled" @update:model-value="number" />
  <AceTextInput v-else :id="id" v-model="draft" :disabled="disabled" @change="text" />
  <small v-if="!parameter.effective">Required: the library declares no default. Enter a value before generating executable source.</small>
  <small v-if="parameter.effective?.type==='expression'">Library expression: <code>{{ parameter.effective.value }}</code>. It is preserved until you choose an override.</small>
  <AceButton variant="link" :disabled="disabled||parameter.value===null" @click="emit('change',null)">Use library default</AceButton>
 </AceField>
</template>
<style scoped>
.control-parameter{min-width:0;margin:14px 0}.control-parameter textarea{min-height:130px;font-family:monospace}.control-parameter small{font-size:14px;overflow-wrap:anywhere}
</style>
