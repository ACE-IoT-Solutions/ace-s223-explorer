<script setup lang="ts">
import {computed,onUnmounted,ref,watch} from 'vue';
import {AceButton} from '../vendor/ace';
import {sourceLineage,selectSource} from '../lib/layers';
import {formatRdf} from '../lib/wasm';
const props=withDefaults(defineProps<{text:string;label:string;format?:'turtle'|'trig'}>(),{format:'turtle'});
const formatted=ref(props.text),message=ref('');let revision=0,disposed=false;
watch(()=>[props.text,props.format],async()=>{
 const token=++revision;formatted.value=props.text;message.value='';
 try{const value=await formatRdf(props.text,props.format);if(!disposed&&token===revision)formatted.value=value}
 catch(error){if(!disposed&&token===revision)message.value=`Showing original RDF. ${String(error)}`}
},{immediate:true});
onUnmounted(()=>{disposed=true;revision++});
const tokens=computed(()=>{
 const prefixes=new Map([...formatted.value.matchAll(/@prefix\s+([\w-]*):\s*<([^>]+)>/g)].map(match=>[match[1]!,match[2]!])),known=new Set(sourceLineage.value.map(item=>item.iri)),parts:{text:string;iri?:string}[]=[];
 let start=0;for(const match of formatted.value.matchAll(/<([^>]+)>|([A-Za-z][\w-]*):([A-Za-z_][\w.-]*)/g)){const iri=match[1]??(prefixes.has(match[2]!)?prefixes.get(match[2]!)!+match[3]:undefined);if(!iri||!known.has(iri))continue;if(match.index!>start)parts.push({text:formatted.value.slice(start,match.index)});parts.push({text:match[0],iri});start=match.index!+match[0].length}parts.push({text:formatted.value.slice(start)});return parts;
});
function copy(){void navigator.clipboard?.writeText(formatted.value)}
</script>
<template><div class="rdf-view"><AceButton variant="ghost" size="sm" @click="copy">Copy {{label}}</AceButton><p v-if="message" role="status">{{message}}</p><pre tabindex="0" :aria-label="label"><code><template v-for="(token,index) in tokens" :key="index"><button v-if="token.iri" type="button" class="rdf-reference" :data-source-id="token.iri" @click="selectSource(token.iri)">{{token.text}}</button><template v-else>{{token.text}}</template></template></code></pre></div></template>
<style scoped>.rdf-view{min-width:0}.rdf-view pre{max-height:460px;overflow:auto;padding:16px;border:1px solid var(--ace-border);background:var(--ace-bg);border-radius:var(--ace-radius-md);font:14px/1.6 var(--ace-font-mono);white-space:pre}.rdf-view p{font-size:14px}.rdf-reference{font:inherit;border:0;padding:0;background:transparent;color:var(--ace-secondary);text-decoration:underline;cursor:pointer}</style>
