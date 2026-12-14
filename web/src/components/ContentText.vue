<script setup lang="ts">
import { computed, nextTick, ref, shallowRef, useId } from 'vue';
import { glossary } from '../data/content';
const previewId=useId();
const trigger=shallowRef<HTMLElement|null>(null);let restoringFocus=false;
const active=ref<string|null>(null),pinned=ref(false),position=ref({left:'0px',top:'0px'});
const definition=computed(()=>glossary.find(term=>term.id===active.value));
function show(id:string,event:Event,pin=false){
 if(event.type==='focus'&&restoringFocus){restoringFocus=false;return}
 const target=event.currentTarget as HTMLElement,rect=target.getBoundingClientRect();trigger.value=target;
 position.value={left:`${Math.max(12,Math.min(rect.left,innerWidth-332))}px`,top:`${Math.max(12,Math.min(rect.bottom+8,innerHeight-230))}px`};
 active.value=id;pinned.value=pin;
}
function leave(){if(!pinned.value)active.value=null}
function close(){const restore=pinned.value;active.value=null;pinned.value=false;if(restore&&trigger.value&&document.activeElement!==trigger.value){restoringFocus=true;trigger.value.focus({preventScroll:true})}}
function activate(id:string,event:MouseEvent){if(event.ctrlKey||event.metaKey||event.shiftKey||event.altKey)return;event.preventDefault();show(id,event,true);void nextTick(()=>document.getElementById(previewId)?.querySelector<HTMLAnchorElement>('a')?.focus())}
const props = defineProps<{ text: string; termIds?: string[] }>();
const escape = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const terms = computed(() => (props.termIds ?? []).flatMap(id => {
  const term = glossary.find(item => item.id === id);
  if (!term) return [];
  return [...new Set([term.term, term.term.replace(/([a-z])([A-Z])/g, '$1 $2')])].map(label => ({ id, label }));
}).sort((a, b) => b.label.length - a.label.length));
function links(text: string) {
  if (!terms.value.length) return [{ text, id: null as string | null }];
  const pattern = new RegExp(`\\b(${terms.value.map(term => escape(term.label)).join('|')})\\b`, 'gi');
  const result: { text: string; id: string | null }[] = [];
  let cursor = 0;
  for (const match of text.matchAll(pattern)) {
    const index = match.index ?? 0;
    if (index > cursor) result.push({ text: text.slice(cursor, index), id: null });
    result.push({ text: match[0], id: terms.value.find(term => term.label.toLowerCase() === match[0].toLowerCase())!.id });
    cursor = index + match[0].length;
  }
  if (cursor < text.length) result.push({ text: text.slice(cursor), id: null });
  return result;
}
const parts = computed(() => props.text.split(/(`[^`]+`|\*\*[^*]+\*\*)/g).map(text => {
  const code = text.startsWith('`') && text.endsWith('`') && text.length > 2;
  const strong = text.startsWith('**') && text.endsWith('**') && text.length > 4;
  return { tag: code ? 'code' : strong ? 'strong' : 'span', tokens: links(code ? text.slice(1, -1) : strong ? text.slice(2, -2) : text) };
}));
</script>
<template><component :is="part.tag" v-for="(part, index) in parts" :key="index"><template v-for="(token, i) in part.tokens" :key="i"><a v-if="token.id" class="inline-glossary" :href="`#glossary/${token.id}`" aria-haspopup="dialog" :aria-expanded="active===token.id" :aria-controls="active===token.id?previewId:undefined" @mouseenter="show(token.id,$event)" @mouseleave="leave" @focus="show(token.id,$event)" @blur="leave" @click="activate(token.id,$event)" @keydown.esc.prevent="close">{{ token.text }}</a><template v-else>{{ token.text }}</template></template></component><Teleport to="body"><aside v-if="definition" :id="previewId" class="glossary-preview" :style="position" role="dialog" :aria-label="`${definition.term} definition`" @mouseenter="pinned=true" @mouseleave="close" @keydown.esc.prevent="close"><strong>{{definition.term}}</strong><p>{{definition.definition}}</p><a :href="`#glossary/${definition.id}`">Open full glossary entry</a><button type="button" @click="close" aria-label="Close glossary preview">×</button></aside></Teleport></template>
<style scoped>
code { overflow-wrap:anywhere;white-space:normal; }
.inline-glossary { text-decoration:underline;text-decoration-style:dotted;text-underline-offset:3px; }
.glossary-preview{position:fixed;z-index:1000;box-sizing:border-box;width:min(320px,calc(100vw - 24px));max-height:220px;overflow:auto;padding:16px 36px 16px 16px;border:1px solid var(--ace-border-strong);border-radius:var(--ace-radius-md);background:var(--ace-card-bg);color:var(--ace-text);box-shadow:var(--ace-shadow);font:14px/1.5 var(--ace-font-body)}.glossary-preview p{margin:.5rem 0}.glossary-preview button{position:absolute;right:6px;top:6px;border:0;background:none;color:var(--ace-text);cursor:pointer;font-size:20px;min-width:28px;min-height:28px}.glossary-preview a{color:var(--ace-link)}
.inline-glossary:hover,.inline-glossary:focus { text-decoration-style:solid; }
</style>
