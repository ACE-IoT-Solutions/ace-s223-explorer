import {computed,ref,watch,toRaw} from 'vue';
import {LayerChangeTracker} from './layer-change-tracker';
import {artifacts,project,executionRevision,simulation,simulationStale,compileResult,graphValidation,readOnlyMode} from './project';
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
export const manifestSummary=ref<{layers:NativeLayerManifest[];lineage:NativeLineageEntry[];fingerprints:Record<string,string>}|null>(null);
export const layerManifests=computed(()=>(artifacts.value?.layers??[]).map(layer=>{const actual=layer.id==='simulation'&&!simulationStale.value?simulation.value?.manifest:null;return {...(actual??(layer.pending?manifestSummary.value?.layers.find(item=>item.id===layer.id):null)??layer),id:layer.id as ManifestLayerId}}));
export const sourceLineage=computed(()=>(manifestSummary.value?.lineage??artifacts.value?.lineage??[]).map(entry=>({...entry,uses:entry.uses.map(use=>({...use,layer:(use.layer==='guideline36'?'control':use.layer) as LayerId}))})));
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
export function modelSourceExists(iri:string){return !!authoredNames.value[iri]||sourceLineage.value.some(item=>item.iri===iri)}
export function sourceIdentity(id:string){return authoredNames.value[id]?.iri??id}
const semanticNames=computed(()=>Object.fromEntries(((readOnlyMode.value?graphValidation.value:compileResult.value)?.semantic?.issues??[]).filter(issue=>issue.focusExists&&issue.focusLabel).map(issue=>[issue.focus.replace(/^<|>$/g,''),issue.focusLabel!])));
export function sourceLabel(iri:string){return semanticNames.value[iri]??sourceLineage.value.find(item=>item.iri===iri)?.label??layerManifests.value.flatMap(layer=>layer.consumed).find(item=>item.iri===iri)?.label??authoredNames.value[iri]?.label??'Model item'}
export const layerChanges=ref<Partial<Record<LayerId,string>>>({});
const changeTracker=new LayerChangeTracker();
export const affectedLayerCount=computed(()=>Object.values(layerChanges.value).filter(Boolean).length);
export function dismissLayerChanges(){changeTracker.dismiss();layerChanges.value={}}
export function establishLayerBaseline(summary:NonNullable<typeof manifestSummary.value>,revision:number){changeTracker.record(JSON.parse(JSON.stringify(summary.layers)),summary.fingerprints,revision)}
export function recordLayerChanges(){
 const layers=manifestSummary.value?.layers??artifacts.value?.layers??[];
 // Vue proxies are presentation state, not a serializable snapshot.
 layerChanges.value=changeTracker.record(JSON.parse(JSON.stringify(toRaw(layers))),manifestSummary.value?.fingerprints??{},executionRevision.value);
}
watch(()=>project.value.project.id,()=>{selectedSource.value=null;manifestSummary.value=null;layerChanges.value={};changeTracker.reset();authoredNames.value={}});
/** Guided progression controls visibility/evaluation, never changes model facts. */
export const tourStage=ref<number|null>(null);
export {modelEditing} from './model-session';
