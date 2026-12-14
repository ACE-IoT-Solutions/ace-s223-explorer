<script setup lang="ts">
import {AceButton,AceField,AceModal,AceTextInput} from '../../vendor/ace';
import {computed,ref,watch,onMounted,onUnmounted,nextTick} from 'vue';
import type {EditorControlPort,EditorOperation} from '../../../../contracts/editor-generated';
const props=defineProps<{port:EditorControlPort;owner:string|null;disabled?:boolean}>();
const emit=defineEmits<{operation:[operation:EditorOperation];close:[]}>();
const search=ref(''),panel=ref<HTMLElement|null>(null);let trigger:HTMLElement|null=null;
function keyboard(event:KeyboardEvent){if(event.key==='Escape'){event.preventDefault();event.stopPropagation();emit('close')}if(event.key==='Tab'&&panel.value){const controls=[...panel.value.querySelectorAll<HTMLElement>('button:not([disabled]),input:not([disabled]),select:not([disabled]),[tabindex="0"]')];const first=controls[0],last=controls.at(-1);if(event.shiftKey&&document.activeElement===first){event.preventDefault();last?.focus()}else if(!event.shiftKey&&document.activeElement===last){event.preventDefault();first?.focus()}}}
onMounted(()=>{trigger=document.activeElement as HTMLElement;window.addEventListener('keydown',keyboard,true);void nextTick(()=>panel.value?.querySelector<HTMLInputElement>('input')?.focus())});onUnmounted(()=>{window.removeEventListener('keydown',keyboard,true);if(trigger?.isConnected)trigger.focus({preventScroll:true})});
watch(()=>props.port,()=>search.value='');
const candidates=computed(()=>props.port.bindingCandidates.filter(candidate=>(props.owner===null||candidate.ownerCanvasId===props.owner)&&candidate.label.toLowerCase().includes(search.value.toLowerCase())));
</script>
<template>
 <AceModal :open="true" title="Bind control connector" @close="emit('close')"><section ref="panel" class="binding-picker" aria-label="Bind control connector"><div class="heading"><h2>Bind {{ port.endpoint.functionId }} · {{ port.label }}</h2><AceButton variant="secondary"  @click="emit('close')">Close binding picker</AceButton></div><p>{{ port.typeLabel }} · {{ port.direction }}. Choose an existing compatible property{{ owner ? ' on the selected equipment' : '' }}.</p>
 <AceField label="Search compatible properties"><AceTextInput v-model="search" type="search" :disabled="disabled" /></AceField>
 <div class="binding-choices"><AceButton variant="secondary" v-for="candidate in candidates" :key="candidate.id"  :disabled="disabled" @click="emit('operation',{op:'bind',endpoint:port.endpoint,property:candidate.id})"><strong>{{ candidate.label }}</strong><small>{{ candidate.id }}</small></AceButton></div><p v-if="!candidates.length">No compatible existing property is available here. Create a property with the required type and quantity before binding it.</p><AceButton variant="primary" :disabled="disabled" @click="emit('operation',{op:'createBoundProperty',endpoint:port.endpoint})">Create and bind a property</AceButton><AceButton variant="secondary" v-if="port.boundProperty"  :disabled="disabled" @click="emit('operation',{op:'bind',endpoint:port.endpoint,property:null})">Remove external binding</AceButton>
 </section></AceModal>
</template>
<style scoped>
.binding-picker{padding:0;margin:0;font-size:16px;line-height:1.5}.heading{display:flex;align-items:start;justify-content:space-between;gap:16px}.heading h2{font-size:20px;margin:0;overflow-wrap:anywhere}label{display:grid;gap:6px;max-width:500px;font-size:14px}.binding-choices{max-height:34dvh;overflow:auto;display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:10px;margin:16px 0}.binding-choices button{display:grid;gap:5px;text-align:left;white-space:normal;min-width:0}.binding-choices small{font-size:14px;color:var(--ace-text-subtle);overflow-wrap:anywhere}
</style>
