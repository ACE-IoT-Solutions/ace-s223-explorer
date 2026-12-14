<script setup lang="ts">
import {displayName} from '../../lib/presentation-labels';
import {AceButton,AceField} from '../../vendor/ace';
import {computed,ref,watch,useId} from 'vue';
import type {CreateOptions,EditorOperation,EditorSensorRecipe} from '../../../../contracts/editor-generated';
const props=defineProps<{recipes:EditorSensorRecipe[];disabled?:boolean;initialLocation?:string|null}>();
const emit=defineEmits<{operation:[operation:EditorOperation];close:[]}>();
const prefix=useId();
const template=ref(''),observes=ref(''),location=ref(''),reference=ref('');
const recipe=computed(()=>props.recipes.find(item=>item.template===template.value));
const ready=computed(()=>!!recipe.value&&!!observes.value&&!!location.value&&(!recipe.value.requiresReference||!!reference.value&&reference.value!==location.value));
watch(template,()=>{observes.value='';location.value=recipe.value?.locations.find(item=>item.sourceId===props.initialLocation||item.value===props.initialLocation)?.value??'';reference.value=''});
function submit(){if(!recipe.value||!ready.value)return;const options:CreateOptions={id:null,template:template.value,owner:null,name:null,point:null,from:null,to:null,location:location.value,reference:reference.value||null,observes:observes.value,implementation:null,members:[],boundaries:[],assembly:null};emit('operation',{op:'create',kind:'sensor',options})}
</script>
<template>
 <section class="native-sensor-form panel" aria-label="Add sensor observation"><h2>Add sensor observation</h2><p>Choose what is observed and its exact existing measurement location. Physical containment is edited separately.</p>
 <form @submit.prevent="submit"><AceField :for="`${prefix}-class`" label="Sensor class"><select :id="`${prefix}-class`" v-model="template" required :disabled="disabled"><option value="">Choose class</option><option v-for="item in recipes" :key="item.template" :value="item.template">{{displayName(item.label)}}</option></select></AceField>
 <template v-if="recipe"><AceField :for="`${prefix}-observes`" label="Observed property"><select :id="`${prefix}-observes`" v-model="observes" required :disabled="disabled"><option value="">Choose existing property</option><option v-for="item in recipe.properties" :key="item.value" :value="item.value">{{ item.label }}</option></select></AceField><p v-if="!recipe.properties.length">Choose the measurement location below, create a Property there, and configure its quantity kind and unit in the inspector. Then reopen this form to select that Property.</p>
 <AceField :for="`${prefix}-location`" label="Measurement location"><select :id="`${prefix}-location`" v-model="location" required :disabled="disabled"><option value="">Choose exact location</option><option v-for="item in recipe.locations" :key="item.value" :value="item.value">{{ item.label }}</option></select></AceField>
 <AceButton v-if="!recipe.properties.length" variant="secondary" type="button" :disabled="disabled||!location" @click="emit('operation',{op:'create',kind:'property',options:{id:null,template:null,owner:location,name:null,point:null,from:null,to:null,location:null,reference:null,observes:null,implementation:null,members:[],boundaries:[],assembly:null}})">Create a property to configure</AceButton>
 <AceField v-if="recipe.requiresReference" :for="`${prefix}-reference`" label="Reference location"><select :id="`${prefix}-reference`" v-model="reference" required :disabled="disabled"><option value="">Choose distinct reference</option><option v-for="item in recipe.locations" :key="item.value" :value="item.value">{{ item.label }}</option></select></AceField></template>
 <div class="actions"><AceButton variant="secondary"  type="button" @click="emit('close')">Cancel</AceButton><AceButton variant="secondary"  type="submit" :disabled="disabled || !ready">Create sensor observation</AceButton></div></form>
 </section>
</template>
<style scoped>
.native-sensor-form{padding:18px;margin-top:12px;font-size:16px;line-height:1.5}.native-sensor-form h2{font-size:20px;margin:0 0 12px}.native-sensor-form form{display:flex;flex-wrap:wrap;align-items:end;gap:14px}.native-sensor-form label{display:grid;gap:6px;min-width:190px;max-width:100%;font-size:14px;flex:1}.actions{display:flex;gap:10px}
</style>
