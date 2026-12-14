<script setup lang="ts">
import { computed, ref, useId } from 'vue';
import NativeRecipeChoice from './NativeRecipeChoice.vue';
import NativeBrickWrap from './NativeBrickWrap.vue';
import type {BrickPreset} from '../../../../contracts/generated';
import {AceButton,AceField,AceTextInput} from '../../vendor/ace';
import type { CreateOptions, EditorCatalog, EditorKind, EditorOperation, EditorTarget } from '../../../../contracts/editor-generated';
const props = defineProps<{ catalog: EditorCatalog | null; owner: string | null; controlAvailable?: boolean; disabled?: boolean;selection?:EditorTarget[] }>();
const emit = defineEmits<{ operation: [operation: EditorOperation] }>();
const familyId=useId();
const search = ref('');
const tab = ref('equipment'),category=ref(''),equipmentCategory=ref('');
const services=ref<Record<string,string|null>>({});
const modes=(template:string|null)=>props.catalog?.equipmentRecipes?.find(recipe=>recipe.template===template)?.modes??[];
const serviceReady=(template:string|null)=>!modes(template).length||!!template&&modes(template).some(choice=>choice.value===services.value[template]);
function thermalOptions(template:string|null):Pick<CreateOptions,'thermalMode'>{const mode=template&&services.value[template];return mode&&modes(template).some(choice=>choice.value===mode)?{thermalMode:mode}:{}}
function equipmentOperation(template:string){return operation('equipment',{template,...thermalOptions(template)})}
function presetOperation(item:BrickPreset):EditorOperation{return{op:'preset',class:item.classIri,point:null,...thermalOptions(item.template)}}
function matches(value: string) { return value.toLocaleLowerCase().includes(search.value.toLocaleLowerCase()); }
const equipment = computed(() => props.catalog?.equipment.filter(item => matches(`${item.s223_class} ${item.id}`)) ?? []);
const equipmentGroups=computed(()=>{
 const seen=new Set<string>();
 return (props.catalog?.equipmentCategories??[]).filter(group=>!equipmentCategory.value||group.id===equipmentCategory.value).map(group=>({...group,items:equipment.value.filter(item=>{
  if(!group.templateIds.includes(item.id)||seen.has(item.id))return false;seen.add(item.id);return true
 })})).filter(group=>group.items.length).sort((a,b)=>Number(a.items.every(item=>!item.authoringAvailable))-Number(b.items.every(item=>!item.authoringAvailable)))
});
const controls = computed(() => props.catalog?.controls.filter(item => matches(`${item.label} ${item.classIri}`) && (!category.value || props.catalog?.controlCategories?.find(group=>group.id===category.value)?.classIris.includes(item.classIri))) ?? []);
const presets = computed(() => props.catalog?.brickPresets.filter(item => matches(`${item.label} ${item.semanticClassIri}`)) ?? []);
function operation(kind: EditorKind, values: Partial<CreateOptions> = {}):EditorOperation {
 const options: CreateOptions = { id:null,template:null,owner:props.owner,name:null,point:null,from:null,to:null,location:null,reference:null,observes:null,implementation:null,members:[],boundaries:[],assembly:null,...values };
 return{op:'create',kind,options};
}
function create(kind:EditorKind,values:Partial<CreateOptions>={}){emit('operation',operation(kind,values))}
function drag(event:DragEvent,value:EditorOperation){if(props.disabled||!event.dataTransfer){event.preventDefault();return}event.dataTransfer.effectAllowed='copy';event.dataTransfer.setData('application/x-ace-s223-operation',JSON.stringify(value))}
</script>
<template>
 <aside class="native-palette panel" aria-label="Model palette"><span class="eyebrow">MODEL PALETTE</span><h1>Build your model</h1>
  <div class="palette-tabs" role="tablist" aria-label="Palette"><AceButton :variant="tab===item?'secondary':'ghost'" v-for="item in ['equipment','controls','Brick']" :key="item" role="tab" :aria-selected="tab===item" :class="{active:tab===item}" @click="tab=item">{{ item }}</AceButton></div>
  <AceField label="Search palette"><AceTextInput v-model="search" type="search" placeholder="Search names and classes" /></AceField>
  <AceField v-if="tab==='controls' && catalog?.controlCategories?.length" :for="familyId" label="Control family"><select :id="familyId" v-model="category"><option value="">All families</option><option v-for="group in catalog.controlCategories" :key="group.id" :value="group.id">{{group.label}}</option></select></AceField>
  <AceField v-if="tab==='equipment'" :for="familyId" label="Equipment domain"><select :id="familyId" v-model="equipmentCategory"><option value="">All domains</option><option v-for="group in catalog?.equipmentCategories??[]" :key="group.id" :value="group.id">{{group.label}}</option></select></AceField>
  <div class="native-palette-list" v-if="tab==='equipment'"><section v-for="group in equipmentGroups" :key="group.id" class="equipment-domain"><h2>{{group.label}}</h2>
   <div v-for="item in group.items" :key="item.id" class="recipe-entry"><NativeRecipeChoice v-if="modes(item.id).length" :label="`${item.s223_class} service`" :choices="modes(item.id)" :model-value="services[item.id]??null" :disabled="disabled" @update:model-value="services[item.id]=$event"/><AceButton variant="ghost" class="palette-item" :disabled="disabled || !item.authoringAvailable || !serviceReady(item.id)" :title="item.availabilityReason ?? undefined" :draggable="!disabled && item.authoringAvailable && serviceReady(item.id)" @dragstart="drag($event,equipmentOperation(item.id))" @click="emit('operation',equipmentOperation(item.id))"><svg viewBox="0 0 154 94" aria-hidden="true"><component :is="'style'">{{ catalog?.styles }}</component><g v-html="catalog?.symbols[item.id]" /></svg><span><strong>{{ item.s223_class }}</strong><small>{{ item.ports.length }} ports</small><small v-if="!item.authoringAvailable">{{ item.availabilityReason ?? 'Awaiting verified authoring template' }}</small></span></AceButton></div>
  </section></div>
  <div class="native-palette-list" v-else-if="tab==='controls'"><p>Choose an executable block. If no host is selected, choose its execution host in the next step.</p><div v-for="item in controls" :key="item.classIri" class="recipe-entry"><AceButton variant="ghost" class="palette-item" :title="item.classIri" :disabled="disabled || !controlAvailable || !item.executable" :draggable="!disabled && controlAvailable && item.executable" @dragstart="drag($event,operation('control',{implementation:item.classIri}))" @click="create('control',{implementation:item.classIri})"><span class="control-glyph" aria-hidden="true">ƒ</span><span><strong>{{ item.label }}</strong><small>{{ [...new Set(item.ports.map(port=>port.dataType))].join(', ') }}</small><small>{{ item.executable ? 'Executable block' : 'Unavailable for execution' }}</small></span></AceButton></div></div>
  <div class="native-palette-list" v-else><NativeBrickWrap :choices="catalog?.brickContainerClasses??[]" :members="selection??[]" :disabled="disabled" @operation="emit('operation',$event)"/><div v-for="item in presets" :key="item.id" class="recipe-entry"><NativeRecipeChoice v-if="item.template && modes(item.template).length" :label="`${item.label} service`" :choices="modes(item.template)" :model-value="services[item.template]??null" :disabled="disabled" @update:model-value="services[item.template!]=$event"/><AceButton variant="ghost" class="palette-item" :disabled="disabled || !serviceReady(item.template)" :draggable="!disabled && serviceReady(item.template)" @dragstart="drag($event,presetOperation(item))" @click="emit('operation',presetOperation(item))"><span class="control-glyph" aria-hidden="true">▦</span><span><strong>{{ item.label }}</strong><small>{{ item.kind }} · {{ item.memberKind }}</small></span></AceButton></div></div>
  <div class="palette-create"><AceButton variant="ghost" class="quiet" :disabled="disabled" @click="create('system')">Add System</AceButton><AceButton variant="ghost" class="quiet" :disabled="disabled" @click="create('space')">Add PhysicalSpace</AceButton><AceButton variant="ghost" class="quiet" :disabled="disabled" @click="create('semanticZone')">Add Zone</AceButton></div>
 </aside>
</template>
<style scoped>
.native-palette{display:flex;flex-direction:column;min-width:0;overflow:hidden;padding:16px;font-size:14px}.native-palette h1{font-size:19px;margin:8px 0 16px}.palette-tabs{display:flex;gap:3px;flex-wrap:wrap}.palette-tabs button{text-transform:capitalize}label{display:grid;gap:6px;margin:14px 0}.native-palette-list{overflow:auto;flex:1;min-height:180px}.equipment-domain h2{font-size:16px;padding:14px 0 8px;color:var(--ace-text)}.recipe-entry{border-bottom:1px solid var(--ace-border)}.palette-item{display:flex;width:100%;align-items:center;gap:8px;text-align:left;cursor:pointer}.palette-item :deep(>span){display:flex;align-items:center;gap:8px;min-width:0;width:100%}.palette-item :deep(>span>span){min-width:0}.palette-item strong,.palette-item small{display:block;overflow-wrap:anywhere}.palette-item strong{font-size:14px}.palette-item small{font-weight:400;font-size:14px;color:var(--ace-text-subtle);margin-top:4px}.palette-item svg{width:56px;height:42px;flex-shrink:0}.control-glyph{display:grid;place-items:center;flex:0 0 36px;height:36px;border:1px solid var(--ace-secondary);border-radius:8px;color:var(--ace-secondary);font-size:24px}.palette-create{display:flex;flex-direction:column;gap:8px;border-top:1px solid var(--ace-border);padding-top:12px;margin-top:12px}.palette-create button{white-space:normal}
</style>
