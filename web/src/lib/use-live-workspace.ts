import {editorIdle,whenEditorIdle} from './editor-activity';
import {computed,onUnmounted,ref,watch} from 'vue';
import {artifacts,generateArtifacts,initializeProject,modelRevision,executionRevision,readOnlyDataset,readOnlyGraph,project,simulationPreset,ensureSimulation,runSimulation,simulation,runApar,artifactState,compileResult,simulationStale,artifactsStale,simulationState,aparState} from './project';
import {readSimulationInputs,readDefaultLayerContext,readWorkspaceManifests} from './wasm';
import {aparParameters,controlRequest,modelContextValues} from './layer-context';
import {activeLayer,recordLayerChanges,establishLayerBaseline,manifestSummary,tourStage,modelEditing,layerLabels} from './layers';
import type {SimulationInputs} from '../../../contracts/simulation-generated';
/** The model and first graphic do not wait for unused layers' execution context. */
export function useLiveWorkspace(){
 const contextBusy=ref(false),settled=ref(false);
 const inputs=ref<SimulationInputs|null>(null),message=ref('Preparing the model and its layers');let timer:ReturnType<typeof setTimeout>|undefined,epoch=0,disposed=false,contextEpoch=0;
 const dataset=computed(()=>readOnlyDataset.value??readOnlyGraph.value??compileResult.value?.dataset??null);
 let inputsRevision=-1;
 let contextDataset:string|null=null,contextSamples:unknown=null,contextPending:{source:string;samples:unknown;epoch:number;promise:Promise<void>}|null=null;
 async function context(){
  if(!editorIdle.value||!['control','simulation'].includes(activeLayer.value)||!dataset.value||artifactsStale.value)return;
  const source=dataset.value,samples=simulationStale.value?null:simulation.value?.series??null;
  if(contextDataset===source&&contextSamples===samples)return;
  if(contextPending?.source===source&&contextPending.samples===samples&&contextPending.epoch===contextEpoch)return contextPending.promise;
  const token=++contextEpoch;contextBusy.value=true;
  const promise=Promise.resolve().then(async()=>{
   try{const defaults=await readDefaultLayerContext(source,samples??undefined);await whenEditorIdle();if(token!==contextEpoch||disposed||source!==dataset.value)return;controlRequest.value=defaults.controlRequest??null;aparParameters.value=defaults.aparParameters??{};modelContextValues.value=defaults.modelValues??{};contextDataset=source;contextSamples=samples}catch{/* The native layer reports its own prerequisite. */}finally{if(contextPending?.epoch===token){contextPending=null;contextBusy.value=false}}
  });
  contextPending={source,samples,epoch:token,promise};
  return promise;
 }
 watch(()=>project.value.project.id,()=>{inputs.value=null;controlRequest.value=null;modelContextValues.value={};contextDataset=null;contextSamples=null});
 watch([activeLayer,dataset,simulation,simulationStale,artifactsStale,editorIdle],()=>void context());
 let summaryTimer:ReturnType<typeof setTimeout>|undefined,summaryEpoch=0,lastSummaryRevision=-1;
 let baselineSource:string|null=null,baselineRevision=-1,hasBaseline=false;
 watch(()=>project.value.project.id,()=>{baselineSource=null;baselineRevision=-1;hasBaseline=false;lastSummaryRevision=-1});
 watch([dataset,executionRevision,editorIdle,artifacts,artifactsStale],()=>{
  const token=++summaryEpoch;clearTimeout(summaryTimer);
  if(lastSummaryRevision===executionRevision.value&&manifestSummary.value)return;
  manifestSummary.value=null;
  const source=dataset.value,projectId=project.value.project.id;
  if(source&&!baselineSource){baselineSource=source;baselineRevision=executionRevision.value}
  // Let the requested view reach its first render before admitting background work.
  if(!editorIdle.value||!source||!artifacts.value||artifactsStale.value)return;
  summaryTimer=setTimeout(async()=>{
   await whenEditorIdle();if(disposed||token!==summaryEpoch||source!==dataset.value)return;
   try{
    if(!hasBaseline&&baselineSource!==source){
     const baseline=await readWorkspaceManifests(baselineSource!);
     if(disposed||projectId!==project.value.project.id)return;
     establishLayerBaseline(baseline,baselineRevision);hasBaseline=true;
    }
    const value=await readWorkspaceManifests(source);await whenEditorIdle();if(disposed||token!==summaryEpoch||source!==dataset.value)return;manifestSummary.value=value;lastSummaryRevision=executionRevision.value;hasBaseline=true;baselineSource=source;baselineRevision=executionRevision.value;recordLayerChanges()}catch{/* Active views retain their native diagnostics. */}
  },1500);
 },{immediate:true});
 async function update(forceRun=false){
  settled.value=false;
  if(!editorIdle.value){message.value='Waiting for editor interaction to finish';return}
  const token=++epoch;message.value=artifacts.value?'Updating layers · previous results remain visible':'Preparing the model and its generated layers';
  await initializeProject();if(disposed||token!==epoch)return;
  await generateArtifacts(activeLayer.value);if(disposed||token!==epoch)return;
  if(!dataset.value){message.value='The model needs the listed RDF corrections';return}
  message.value='Preparing operating inputs';
  await context();if(disposed||token!==epoch)return;
  // Static views do not request physical values. A previously started run may
  // finish; navigation alone does not cancel an explicit user's run.
  if(!['hmi','analytics','simulation','control'].includes(activeLayer.value)){message.value=artifactState.value;return}
  if(readOnlyGraph.value)inputs.value=null;else if(inputsRevision!==executionRevision.value){const revision=executionRevision.value;let next:SimulationInputs|null=null;try{next=await readSimulationInputs(project.value)}catch{/* Native admission reports unavailable inputs. */}if(disposed||token!==epoch||revision!==executionRevision.value)return;inputs.value=next;inputsRevision=revision}
  if(disposed||token!==epoch)return;
  if(inputs.value?.supported===false){message.value='Available layers updated · simulation prerequisites remain';return}
  if(tourStage.value!==null&&tourStage.value<4){message.value='Current view generated · review inputs in the tour';return}
  message.value='Preparing physical simulation';
  await (forceRun?runSimulation:ensureSimulation)(simulationPreset.value);if(disposed||token!==epoch)return;
  if(['control','simulation'].includes(activeLayer.value))message.value='Updating operating inputs';
  await context();if(disposed||token!==epoch)return;
  if(!simulationStale.value&&simulation.value?.series.length&&artifacts.value?.fdd?.aparInstances.length)await runApar(simulation.value.series,aparParameters.value);
  if(!disposed&&token===epoch){settled.value=true;message.value=aparState.value.includes('needs attention')||aparState.value.startsWith('APAR evaluation failed')?aparState.value:simulationState.value==='Simulation complete'?`${layerLabels[activeLayer.value]} updated · simulation complete`:simulationState.value;}
 }
 watch([activeLayer,modelRevision,readOnlyDataset,readOnlyGraph,modelEditing,editorIdle],()=>{epoch++;contextEpoch++;clearTimeout(timer);if(modelEditing.value||!editorIdle.value){message.value='Previewing an edit · results describe the committed model';return}timer=setTimeout(()=>void update(),0)},{immediate:true});
 onUnmounted(()=>{disposed=true;epoch++;contextEpoch++;summaryEpoch++;clearTimeout(summaryTimer);clearTimeout(timer)});
 const status=computed(()=>{
  if(!editorIdle.value||modelEditing.value)return message.value;
  if(artifactsStale.value)return `Updating ${layerLabels[activeLayer.value]} · previous results remain visible`;
  if(artifacts.value?.layers.find(layer=>layer.id===activeLayer.value)?.pending)return `Preparing ${layerLabels[activeLayer.value]} from the current model`;
  if(contextBusy.value)return 'Preparing operating inputs';
  if(simulationState.value==='Running simulation')return 'Running physical simulation';
  if(aparState.value==='Evaluating APAR')return 'Evaluating analytics';
  if(settled.value){
   if(aparState.value.includes('needs attention')||aparState.value.startsWith('APAR evaluation failed'))return aparState.value;
   return simulationState.value==='Simulation complete'?`${layerLabels[activeLayer.value]} updated · simulation complete`:simulationState.value;
  }
  return message.value;
 });
 return{inputs,status,refresh:()=>update(true)};
}
