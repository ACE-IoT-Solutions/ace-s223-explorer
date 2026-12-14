<script setup lang="ts">
import {computed,ref} from 'vue';
import {AceButton,AceField,AceTextInput} from '../../vendor/ace';
import type {EditorChoice,EditorOperation,EditorTarget} from '../../../../contracts/editor-generated';
const props=defineProps<{choices:EditorChoice[];members:EditorTarget[];disabled?:boolean}>();
const emit=defineEmits<{operation:[operation:EditorOperation]}>();
const search=ref(''),selected=ref(''),name=ref('');
const options=computed(()=>props.choices.filter(choice=>`${choice.label} ${choice.value}`.toLowerCase().includes(search.value.toLowerCase())));
function wrap(){emit('operation',{op:'wrapBrick',class:selected.value,members:props.members,name:name.value||null})}
</script>
<template><section class="brick-wrap" aria-label="Flexible Brick container"><h2>Wrap selected content</h2><p>{{members.length}} selected model elements. This groups their presentation without changing physical containment or System membership.</p><AceField label="Find Brick container class"><AceTextInput v-model="search" type="search"/></AceField><AceField for="brick-wrap-class" label="Brick container class"><select id="brick-wrap-class" v-model="selected"><option value="">Choose class</option><option v-for="choice in options" :key="choice.value" :value="choice.value">{{choice.label}}</option></select></AceField><AceField label="Container name"><AceTextInput v-model="name"/></AceField><AceButton :disabled="disabled||!members.length||!selected" @click="wrap">Wrap selection</AceButton><h3>Optional starting presets</h3></section></template>
<style scoped>.brick-wrap{display:grid;gap:12px;padding:16px 0;border-bottom:1px solid var(--ace-border)}h2{font-size:18px}h3{font-size:16px}p{font-size:14px}</style>
