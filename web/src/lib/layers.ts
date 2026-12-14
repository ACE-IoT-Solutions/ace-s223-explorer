import {computed,ref,watch} from 'vue';
import {artifacts,project,simulation,simulationStale} from './project';
import type {EditorEntity} from '../../../contracts/editor-generated';
import type {LayerManifest as NativeLayerManifest,LineageEntry as NativeLineageEntry} from '../../../contracts/artifacts-generated';
export const layerOrder=['hmi','brick','analytics','simulation','control','rdf'] as const;
export type LayerId=typeof layerOrder[number];
export type ManifestLayerId=LayerId|'guideline36';
export type LayerManifest=Omit<NativeLayerManifest,'id'>&{id:ManifestLayerId};
export type LineageEntry=Omit<NativeLineageEntry,'uses'>&{uses:(Omit<NativeLineageEntry['uses'][number],'layer'>&{layer:LayerId})[]};
export const layerLabels:Record<LayerId,string>={hmi:'HMI',brick:'Brick',analytics:'Analytics',simulation:'Simulation',control:'Control',rdf:'RDF'};
export const activeLayer=ref<LayerId>('hmi');
export const selectedSource=ref<string|null>(null);
export function selectSource(iri:string|null){selectedSource.value=iri?sourceIdentity(iri.trim().replace(/^<|>$/g,'')):null}
export function selectLayer(id:LayerId){activeLayer.value=id}
export const layerManifests=computed(()=>(artifacts.value?.layers??[]).map(layer=>{const actual=layer.id==='simulation'&&!simulationStale.value?simulation.value?.manifest:null;return {...(actual??layer),id:layer.id as ManifestLayerId}}));
export const sourceLineage=computed(()=>(artifacts.value?.lineage??[]).map(entry=>({...entry,uses:entry.uses.map(use=>({...use,layer:(use.layer==='guideline36'?'control':use.layer) as LayerId}))})));
export const selectedLineage=computed(()=>{
 const selected=selectedSource.value,own=sourceLineage.value.find(item=>item.iri===selected);
 const equipment=project.value.equipment.find(item=>sourceIdentity(item.id)===selected);
 const sensor=project.value.sensors.find(item=>item.equipment===equipment?.id||sourceIdentity(item.id)===selected);
 if(!sensor)return own;
 const observed=sourceLineage.value.find(item=>item.iri===sourceIdentity(sensor.observes));
 if(!observed)return own;
 const uses=[...new Map([...(own?.uses??[]),...observed.uses].map(use=>[JSON.stringify(use),use])).values()];
 return {...observed,iri:selected??observed.iri,label:own?.label??equipment?.name??observed.label,uses};
});
const authoredNames=ref<Record<string,{iri:string;label:string}>>({});
export function registerModelNames(entities:EditorEntity[]){authoredNames.value=Object.fromEntries(entities.flatMap(entity=>{const name={iri:entity.sourceId,label:entity.label};return[[entity.target.owner?`${entity.target.owner}:${entity.target.id}`:entity.target.id,name],[entity.sourceId,name]]}))}
export function sourceIdentity(id:string){return authoredNames.value[id]?.iri??id}
export function sourceLabel(iri:string){return sourceLineage.value.find(item=>item.iri===iri)?.label??layerManifests.value.flatMap(layer=>layer.consumed).find(item=>item.iri===iri)?.label??authoredNames.value[iri]?.label??'Model item'}
export const layerChanges=ref<Partial<Record<LayerId,string>>>({});
let previous=new Map<LayerId,{supported:number;missing:number;iris:Set<string>;signature:string}>();
export function recordLayerChanges(){
 const next=new Map<LayerId,{supported:number;missing:number;iris:Set<string>;signature:string}>();
 for(const layer of layerManifests.value){
  if(layer.pending)continue;
  if(layer.id==='guideline36')continue;
  const value={supported:layer.coverage.supported,missing:new Set(layer.coverage.missing.map(item=>item.iri)).size,iris:new Set(layer.consumed.map(item=>item.iri)),signature:JSON.stringify(layer)};next.set(layer.id,value);
  const old=previous.get(layer.id);if(!old)continue;
  const added=[...value.iris].filter(iri=>!old.iris.has(iri)).length,removed=[...old.iris].filter(iri=>!value.iris.has(iri)).length;
  const missing=value.missing;
  layerChanges.value[layer.id]=missing!==old.missing?(missing?`${missing} required ${missing===1?'point':'points'} missing`:'Required points restored'):added||removed?`${added?`${added} model ${added===1?'item':'items'} added`:''}${added&&removed?' · ':''}${removed?`${removed} model ${removed===1?'item':'items'} removed`:''}`:old.signature!==value.signature?'Model facts or layer context changed':undefined;

 }
 previous=next;
}
watch(()=>project.value.project.id,()=>{selectedSource.value=null;layerChanges.value={};previous=new Map();authoredNames.value={}});
/** Guided progression controls visibility/evaluation, never changes model facts. */
export const tourStage=ref<number|null>(null);
export {modelEditing} from './model-session';
