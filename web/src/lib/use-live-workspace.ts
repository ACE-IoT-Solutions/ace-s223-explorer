import {editorIdle,whenEditorIdle} from './editor-activity';
import {computed,onUnmounted,ref,watch} from 'vue';
import {artifacts,generateArtifacts,initializeProject,modelRevision,executionRevision,readOnlyDataset,readOnlyGraph,project,simulationPreset,ensureSimulation,runSimulation,simulation,runApar,artifactState,compileResult,simulationStale,artifactsStale} from './project';
import {readSimulationInputs,readDefaultLayerContext} from './wasm';
import {aparParameters,controlRequest,modelContextValues} from './layer-context';
import {activeLayer,recordLayerChanges,tourStage,modelEditing} from './layers';
import type {SimulationInputs} from '../../../contracts/simulation-generated';
/** The model and first graphic do not wait for unused layers' execution context. */
export function useLiveWorkspace(){
 const inputs=ref<SimulationInputs|null>(null),status=ref('Preparing the model and its layers');let timer:ReturnType<typeof setTimeout>|undefined,epoch=0,disposed=false,contextEpoch=0;
 const dataset=computed(()=>readOnlyDataset.value??readOnlyGraph.value??compileResult.value?.dataset??null);
 let inputsRevision=-1;
 let contextDataset:string|null=null,contextSamples:unknown=null,contextPending:{source:string;samples:unknown;epoch:number}|null=null;
 async function context(){
  if(!editorIdle.value||!['control','simulation'].includes(activeLayer.value)||!dataset.value||artifactsStale.value)return;
  const source=dataset.value,samples=simulationStale.value?null:simulation.value?.series??null;
  if(contextDataset===source&&contextSamples===samples||contextPending?.source===source&&contextPending.samples===samples&&contextPending.epoch===contextEpoch)return;
  const token=++contextEpoch;contextPending={source,samples,epoch:token};
  try{const defaults=await readDefaultLayerContext(source,samples??undefined);await whenEditorIdle();if(token!==contextEpoch||disposed||source!==dataset.value)return;controlRequest.value=defaults.controlRequest??null;aparParameters.value=defaults.aparParameters??{};modelContextValues.value=defaults.modelValues??{};contextDataset=source;contextSamples=samples}catch{/* The native layer reports its own prerequisite. */}finally{if(contextPending?.epoch===token)contextPending=null}
 }
 watch(()=>project.value.project.id,()=>{inputs.value=null;controlRequest.value=null;modelContextValues.value={};contextDataset=null;contextSamples=null});
 watch([activeLayer,dataset,simulation,simulationStale,artifactsStale,editorIdle],()=>void context());
 async function update(forceRun=false){
  if(!editorIdle.value){status.value='Waiting for editor interaction to finish';return}
  const token=++epoch;status.value=artifacts.value?'Updating layers · previous results remain visible':'Preparing the model and its generated layers';
  await initializeProject();if(disposed||token!==epoch)return;
  await generateArtifacts(activeLayer.value);if(disposed||token!==epoch)return;recordLayerChanges();
  if(!dataset.value){status.value='The model needs the listed RDF corrections';return}
  status.value='Model-derived layers ready · preparing the physical run';
  void context();
  // Static views do not request physical values. A previously started run may
  // finish; navigation alone does not cancel an explicit user's run.
  if(!['hmi','analytics','simulation','control'].includes(activeLayer.value)){status.value=artifactState.value;return}
  if(readOnlyGraph.value)inputs.value=null;else if(inputsRevision!==executionRevision.value){const revision=executionRevision.value;let next:SimulationInputs|null=null;try{next=await readSimulationInputs(project.value)}catch{/* Native admission reports unavailable inputs. */}if(disposed||token!==epoch||revision!==executionRevision.value)return;inputs.value=next;inputsRevision=revision}
  if(disposed||token!==epoch)return;
  if(inputs.value?.supported===false){status.value='Available layers updated · simulation prerequisites remain';return}
  if(tourStage.value!==null&&tourStage.value<4){status.value='Model-derived layers ready · review inputs in the tour';return}
  await (forceRun?runSimulation:ensureSimulation)(simulationPreset.value);if(disposed||token!==epoch)return;
  if(!simulationStale.value&&simulation.value?.series.length&&artifacts.value?.fdd?.aparInstances.length)await runApar(simulation.value.series,aparParameters.value);
  if(!disposed&&token===epoch)status.value=artifactState.value;
 }
 watch([activeLayer,modelRevision,readOnlyDataset,readOnlyGraph,modelEditing,editorIdle],()=>{epoch++;contextEpoch++;clearTimeout(timer);if(modelEditing.value||!editorIdle.value){status.value='Previewing an edit · results describe the committed model';return}timer=setTimeout(()=>void update(),0)},{immediate:true});
 onUnmounted(()=>{disposed=true;epoch++;contextEpoch++;clearTimeout(timer)});
 return{inputs,status,refresh:()=>update(true)};
}
