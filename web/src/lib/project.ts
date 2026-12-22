import {whenEditorIdle} from './editor-activity';
import {pendingModelCommands,modelEditing} from './model-session';
import { computed, nextTick, ref } from 'vue';
import reference from '../../../examples/single-duct-vav.json';
import defaultProject from '../../../examples/guideline36-two-zone.json';
import defaultRequest from '../../../examples/guideline36-two-zone-plant-request.json';
import branched from '../../../examples/branched-air-water.json';
import referenceRequest from '../../../examples/simulation-request.json';
import branchedRequest from '../../../examples/branched-air-water-plant-request.json';
import type { CompileResult, Diagnostic, EngineCapabilities, ProjectDocument, EquipmentTemplate, ControlImplementation } from '../types/project';
import type { GeneratedArtifacts, SimulationEnvelope, SimulationRequest, Evaluation, PointSeries } from '../types/artifacts';
import { operateEditorDocument, compileProject, migrateProject, evaluateApar,evaluateAparFromGraph, readCapabilities, readEquipmentCatalog, readControlCatalog, generateGraphArtifacts,generateGraphLayerArtifacts, simulateGraph, evaluateFaults, simulateProject, stopSimulationWorker, importTurtle, validateTurtle } from './wasm';

const STORAGE_KEY = 'ace-s223-project-v1';
const SIMULATION_PRESET_KEY = 'ace-s223-simulation-preset-v1';
const READONLY_STORAGE_KEY = 'ace-s223-readonly-graph-v1';
const DATASET_STORAGE_KEY = 'ace-s223-readonly-dataset-v1';
const clone = <T>(value: T): T => JSON.parse(JSON.stringify(value));
export const project = ref<ProjectDocument>(JSON.parse(JSON.stringify(defaultProject)));
export const diagnostics = ref<Diagnostic[]>([]);
export const compileResult = ref<CompileResult | null>(null);
export const capabilities = ref<EngineCapabilities | null>(null);
export const engineState = ref('Loading model compiler');
export const saveStatus = ref('Source-generated two-zone example loaded');
export const focusTarget = ref<string | null>(null);
export const equipmentCatalog = ref<EquipmentTemplate[]>([]);
export const controlCatalog = ref<ControlImplementation[]>([]);
export const artifacts = ref<GeneratedArtifacts | null>(null);
export const artifactState = ref('No generated views');
export const artifactsStale=ref(false),simulationStale=ref(false);
export const simulation = ref<SimulationEnvelope | null>(null);
/** Latest actual solver sample; no partial sample is presented as a completed physical result. */
export const simulationProgress=ref<import('../../../contracts/simulation-generated').Sample|null>(null);
export const simulationPreset = ref<SimulationRequest>(clone(defaultRequest));
/** UI request selection is persisted; the native simulator validates its contents. */
export function setSimulationPreset(request: SimulationRequest, supersedeRunning=false) {
  if(supersedeRunning){stopSimulation();simulationStale.value=!!simulation.value;}
  simulationPreset.value = clone(request);
  try { localStorage.setItem(SIMULATION_PRESET_KEY, JSON.stringify({projectId:project.value.project.id,request})); } catch { /* Storage is optional. */ }
}
function restoreSimulationPreset() {
  try {
    const saved=JSON.parse(localStorage.getItem(SIMULATION_PRESET_KEY)??'null');
    if(saved?.projectId===project.value.project.id && saved.request && typeof saved.request==='object' && !Array.isArray(saved.request)) simulationPreset.value=clone(saved.request);
  } catch { /* Invalid UI preferences do not replace the model. */ }
}

export const simulationState = ref('No simulation run');
export const fddEvaluation = ref<Evaluation | null>(null);
export const fddState = ref('No evaluation');
export const aparEvaluation=ref<import('../../../contracts/fdd-generated').AparEvaluation|null>(null);
export const aparState=ref('No APAR evaluation');
export const readOnlyGraph = ref<string | null>(null);
export const readOnlyDataset = ref<string | null>(null);
export const readOnlyMode = computed(() => readOnlyGraph.value !== null);
export const graphValidation = ref<CompileResult | null>(null);
export const graphValidationState = ref('Not validated');
export const importDiagnostics = ref<Diagnostic[]>([]);
export const modelRevision = ref(0);
export const projectNeedsPreserving=ref(false);
/** Advances only when Rust has not established geometry-only equivalence. */
export const executionRevision = ref(0);
type HistoryEntry={document:ProjectDocument;presentationOnly:boolean};
const past = ref<HistoryEntry[]>([]);
const future = ref<HistoryEntry[]>([]);
export const canUndo = computed(() => past.value.length > 0);
export const canRedo = computed(() => future.value.length > 0);
let generation = 0;
let compiledRevision=-1;
let compileInFlight:{revision:number;promise:Promise<CompileResult|null>}|null=null;
let artifactGeneration = 0;
let simulationGeneration = 0;
let fddGeneration = 0;

function invalidateArtifacts(clear=false,presentationOnly=false) {
  modelRevision.value += 1;
  artifactGeneration += 1;
  artifactsStale.value=!!artifacts.value;
  artifactState.value = 'Generated views need updating';
  if(!presentationOnly){executionRevision.value+=1;fddGeneration+=1;simulationStale.value=!!simulation.value;simulationGeneration+=1;simulationProgress.value=null;stopSimulationWorker();}
  if(clear){artifacts.value=null;artifactsStale.value=false;resetSimulation()}else if(!presentationOnly&&simulation.value)simulationState.value='Previous run shown · model updating';
}

function persist() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(project.value));
    saveStatus.value = 'Saved in this browser';
  } catch {
    saveStatus.value = 'Browser storage unavailable — export your project';
  }
}

export function updateProject(next: ProjectDocument,presentationOnly=false) {
  if (JSON.stringify(next) === JSON.stringify(project.value)) { if (readOnlyMode.value) exitReadOnlyGraph(); return; }
  const replacing=next.project.id!==project.value.project.id;
  if(replacing)simulationPreset.value=clone(next.project.id===defaultProject.project.id?defaultRequest:{...defaultRequest,network:undefined});
  // Only the accepted native response supplies this classification. Imports,
  // authoring and every unclassified update retain conservative invalidation.
  presentationOnly=presentationOnly&&!replacing&&!readOnlyMode.value;
  past.value = [...past.value.slice(-49), {document:clone(project.value),presentationOnly}];
  future.value = [];
  projectNeedsPreserving.value=true;
  project.value = clone(next);
  compileResult.value = null;
  exitReadOnlyGraph();
  invalidateArtifacts(replacing,presentationOnly);
  persist();
  void runCompile();
}
export function undo() {
  const previous = past.value.pop();
  if (!previous) return;
  future.value.push({document:clone(project.value),presentationOnly:previous.presentationOnly});
  project.value = previous.document;
  compileResult.value = null;
  invalidateArtifacts(false,previous.presentationOnly);
  persist();
  void runCompile();
}
export function redo() {
  const next = future.value.pop();
  if (!next) return;
  past.value.push({document:clone(project.value),presentationOnly:next.presentationOnly});
  project.value = next.document;
  compileResult.value = null;
  invalidateArtifacts(false,next.presentationOnly);
  persist();
  void runCompile();
}
function acceptRefreshedDocument(result:CompileResult){if(result.document&&!pendingModelCommands.value&&!modelEditing.value&&JSON.stringify(result.document)!==JSON.stringify(project.value)){project.value=clone(result.document);persist()}}
export function runCompile():Promise<CompileResult|null>{
 const revision=modelRevision.value;if(compileResult.value&&compiledRevision===revision){acceptRefreshedDocument(compileResult.value);return Promise.resolve(compileResult.value)}
 if(compileInFlight?.revision===revision)return compileInFlight.promise;
 const promise=compileSnapshot();compileInFlight={revision,promise};void promise.finally(()=>{if(compileInFlight?.promise===promise)compileInFlight=null});return promise;
}
async function compileSnapshot():Promise<CompileResult|null> {
  const currentGeneration = ++generation;
  const revision=modelRevision.value;
  try {
    await whenEditorIdle();
    if(currentGeneration!==generation||revision!==modelRevision.value)return null;
    engineState.value = 'Compiling model';
    const result = await compileProject(JSON.stringify(project.value));
    await whenEditorIdle();
    if(revision!==modelRevision.value)return result;
    // A view generator still needs its own snapshot when a manual check takes over the report.
    if (currentGeneration !== generation) return result;
    acceptRefreshedDocument(result);
    compileResult.value = result;
    compiledRevision=modelRevision.value;
    diagnostics.value = result.diagnostics;
    engineState.value = 'Compiler ready';
    return result;
  } catch (error) {
    if (currentGeneration !== generation) return null;
    compileResult.value = null;
    diagnostics.value = [{ code: 'EngineUnavailable', severity: 'error', message: String(error), targets: [] }];
    engineState.value = 'Compiler unavailable';
    return null;
  }
}
let replacementIntent=0;
export function beginProjectReplacement(){return ++replacementIntent}
export function isProjectReplacementCurrent(intent:number){return intent===replacementIntent}
export async function importProject(text: string,intent=beginProjectReplacement()): Promise<boolean> {
  try {
    const migrated = await migrateProject(text);
    if(!isProjectReplacementCurrent(intent))return false;
    if (!migrated.document) { diagnostics.value = migrated.diagnostics; return false; }
    updateProject(migrated.document);
    past.value=[];future.value=[];projectNeedsPreserving.value=false;
    return true;
  } catch (error) {
    if(!isProjectReplacementCurrent(intent))return false;
    diagnostics.value = [{ code: 'ImportFailed', severity: 'error', message: String(error), targets: [] }];
    return false;
  }
}
export async function importTurtleProject(text: string,intent=beginProjectReplacement()): Promise<'editable' | 'readonly' | 'error'> {
  try {
    const result = await importTurtle(text);
    if(!isProjectReplacementCurrent(intent))return 'error';
    importDiagnostics.value = result.diagnostics;
    if (result.project) { updateProject(result.project);past.value=[];future.value=[]; return 'editable'; }
    if (result.turtle !== null) {
      generation += 1;
      past.value=[];future.value=[];
      invalidateArtifacts();
      graphValidation.value = null;
      graphValidationState.value = 'Not validated';
      readOnlyGraph.value = result.turtle;
      readOnlyDataset.value = result.dataset ?? text;
      try { localStorage.setItem(READONLY_STORAGE_KEY, result.turtle); localStorage.setItem(DATASET_STORAGE_KEY, readOnlyDataset.value); }
      catch { importDiagnostics.value.push({ code: 'GraphStorageUnavailable', severity: 'warning', message: 'This graph is preserved for this visit. Download it before leaving; browser storage is unavailable.', targets: [] }); }
      return 'readonly';
    }
    return 'error';
  } catch (error) {
    if(!isProjectReplacementCurrent(intent))return 'error';
    importDiagnostics.value = [{ code: 'ImportFailed', severity: 'error', message: String(error), targets: [] }];
    return 'error';
  }
}
export function exitReadOnlyGraph() {
  const wasReadOnly = readOnlyGraph.value !== null;
  readOnlyGraph.value = null;
  readOnlyDataset.value = null;
  graphValidation.value = null;
  graphValidationState.value = 'Not validated';
  try { localStorage.removeItem(READONLY_STORAGE_KEY); localStorage.removeItem(DATASET_STORAGE_KEY); } catch { /* An exported graph is still available for backup. */ }
  if (wasReadOnly) invalidateArtifacts();
}

export async function validateReadOnlyGraph() {
  const source = readOnlyGraph.value;
  if (source === null) return;
  graphValidationState.value = 'Validating RDF';
  try {
    const result = await validateTurtle(source);
    if (source !== readOnlyGraph.value) return;
    graphValidation.value = result;
    graphValidationState.value = 'Validation finished';
  } catch (error) {
    if (source !== readOnlyGraph.value) return;
    graphValidation.value = { diagnostics: [{ code: 'EngineUnavailable', severity: 'error', message: String(error), targets: [] }], turtle: null, semanticConformance: 'incomplete', semantic: null };
    graphValidationState.value = 'Validation failed';
  }
}

let artifactInFlight:{revision:number;source:string|null;layer:string;promise:Promise<void>}|null=null,lastArtifactRevision=-1;
function layerAvailable(layer:string){const layers=artifacts.value?.layers??[];return layer==='all'?layers.length>0&&layers.every(l=>!l.pending):layers.some(l=>l.id===layer&&!l.pending)}
export async function generateArtifacts(layer='all') {
 await initializeProject();
 const revision=modelRevision.value,source=readOnlyDataset.value??readOnlyGraph.value;
 if(artifacts.value&&!artifactsStale.value&&lastArtifactRevision===revision&&layerAvailable(layer))return;
 if(artifactInFlight?.revision===revision&&artifactInFlight.source===source&&(artifactInFlight.layer===layer||artifactInFlight.layer==='all'))return artifactInFlight.promise;
 const promise=generateArtifactSnapshot(layer);artifactInFlight={revision,source,layer,promise};
 try{await promise;const later=artifactInFlight;if(later?.promise!==promise&&later?.revision===revision&&later.source===source)await later.promise}finally{if(artifactInFlight?.promise===promise)artifactInFlight=null}
}
async function generateArtifactSnapshot(layer:string) {
  await initializeProject();
  const token = ++artifactGeneration;
  const revision = modelRevision.value;
  artifactState.value = 'Generating model views';
  try {
    let source = readOnlyDataset.value ?? readOnlyGraph.value;
    if (source === null) {
      const compiled=await runCompile();
      if (token !== artifactGeneration || revision !== modelRevision.value) return;
      source = compiled?.dataset ?? compiled?.turtle ?? null;
    }
    if (source === null) { artifactState.value = 'Model checks prevented generated views'; return; }
    // The independent generator receives RDF, never editor coordinates or layout hints.
    const result = await (layer==='all'?generateGraphArtifacts(source):generateGraphLayerArtifacts(source,layer));
    await whenEditorIdle();
    if (token !== artifactGeneration || revision !== modelRevision.value) return;
    artifacts.value = result;
    lastArtifactRevision=revision;
    artifactsStale.value=false;
    artifactState.value = result.diagnostics.some(diagnostic => diagnostic.severity === 'error') ? 'Generated views contain errors' : result.layers.some(layer=>layer.pending) ? 'Current view generated · other layers prepare when opened' : 'All model views generated';
  } catch (error) {
    if (token !== artifactGeneration) return;
    artifactsStale.value=!!artifacts.value;
    artifactState.value = `Generation failed: ${String(error)}`;
  }
}
let simulationAttempt:{revision:number;request:string;promise:Promise<void>}|null=null;
/** Automatic updates reuse an attempted run for the same native execution revision.
 * A preview/geometry edit must not restart a stopped, failed or in-flight run. */
export function ensureSimulation(request:SimulationRequest):Promise<void>{
  const key=JSON.stringify(request);
  if(simulationAttempt?.revision===executionRevision.value&&simulationAttempt.request===key)return simulationAttempt.promise;
  return runSimulation(request);
}
/** Explicit Run always starts a fresh state, even when its inputs match. */
export function runSimulation(request:SimulationRequest):Promise<void>{
  const submitted=clone(request),revision=executionRevision.value;
  const promise=runSimulationSnapshot(submitted);
  simulationAttempt={revision,request:JSON.stringify(submitted),promise};
  return promise;
}
async function runSimulationSnapshot(request: SimulationRequest) {
  stopSimulationWorker();
  const token = ++simulationGeneration;
  const revision = executionRevision.value;
  simulationStale.value=!!simulation.value;
  fddGeneration += 1;
  fddEvaluation.value = null;
  aparEvaluation.value=null;aparState.value='No APAR evaluation';
  fddState.value = 'No evaluation';
  simulationProgress.value=null;
  simulationState.value = 'Running simulation';
  try {
    const source = readOnlyDataset.value ?? readOnlyGraph.value ?? compileResult.value?.dataset ?? null;
    const result = source !== null ? await simulateGraph(source, request,sample=>{if(token===simulationGeneration&&revision===executionRevision.value)simulationProgress.value=sample}) : await simulateProject(JSON.stringify(project.value), request);
    await whenEditorIdle();
    if (token !== simulationGeneration || revision !== executionRevision.value) return;
    simulation.value = result;
    simulationProgress.value=null;
    simulationStale.value=false;
    if(result.result&&!readOnlyMode.value) setSimulationPreset(request);
    simulationState.value = result.result ? 'Simulation complete' : 'Simulation needs attention';
  } catch (error) {
    if (token !== simulationGeneration) return;
    simulationProgress.value=null;
    simulationState.value = `Simulation failed: ${String(error)}`;
  }
}
export function stopSimulation() {
  simulationGeneration += 1;
  stopSimulationWorker();
  simulationProgress.value=null;
  simulationState.value = 'Simulation stopped';
}
export function resetSimulation() {
  simulationGeneration += 1;
  stopSimulationWorker();
  simulation.value = null;simulationProgress.value=null;simulationStale.value=false;
  fddGeneration += 1;
  simulationState.value = 'No simulation run';
  fddEvaluation.value = null;
  aparEvaluation.value=null;aparState.value='No APAR evaluation';
  fddState.value = 'No evaluation';
}
export async function runFdd(series: PointSeries[]) {
  const rules = artifacts.value?.fdd?.rules;
  const token = ++fddGeneration;
  const revision = executionRevision.value;
  if (!rules) { fddEvaluation.value = { results: [], diagnostics: [{ code: 'NoRules', severity: 'error', message: 'Generate model rules before evaluating data.', targets: [] }] }; fddState.value = 'Evaluation needs attention'; return; }
  fddState.value = 'Evaluating rules';
  try {
    const result = await evaluateFaults(clone(rules), clone(series));
    if (token === fddGeneration && revision === executionRevision.value) { fddEvaluation.value = result; fddState.value = 'Evaluation complete'; }
  } catch (error) {
    if (token === fddGeneration) { fddEvaluation.value = { results: [], diagnostics: [{ code: 'EvaluationFailed', severity: 'error', message: String(error), targets: [] }] }; fddState.value = 'Evaluation failed'; }
  }
}
export async function runApar(series:PointSeries[],parameters:unknown={}) {
 const instances=artifacts.value?.fdd?.aparInstances;
 const token=++fddGeneration,revision=executionRevision.value;
 if(!instances){aparState.value='Generate the model APAR instances first';return}
 aparState.value='Evaluating APAR';
 try{const dataset=readOnlyDataset.value??readOnlyGraph.value??compileResult.value?.dataset;const result=dataset?await evaluateAparFromGraph(dataset,clone(instances),clone(series),parameters):await evaluateApar(clone(instances),clone(series),parameters);if(token!==fddGeneration||revision!==executionRevision.value)return;aparEvaluation.value=result;aparState.value=result.diagnostics.some(item=>item.severity==='error')?'APAR evaluation needs attention':'APAR evaluation complete'}catch(error){if(token===fddGeneration)aparState.value=`APAR evaluation failed: ${String(error)}`}
}
export async function loadReference(intent=beginProjectReplacement()) { if(await importProject(JSON.stringify(reference),intent)) setSimulationPreset(referenceRequest,true); }
export async function loadBranched(intent=beginProjectReplacement()) { if(await importProject(JSON.stringify(branched),intent)) setSimulationPreset(branchedRequest,true); }
export async function resetProject() {
  const intent=beginProjectReplacement(),result=await operateEditorDocument(project.value,{op:'new'});
  if(!isProjectReplacementCurrent(intent))return;
  if(result.applied){updateProject(result.document);past.value=[];future.value=[]}else diagnostics.value=result.diagnostics;
}

let initialization: Promise<void> | null = null;
export function initializeProject(): Promise<void> {
  if (!initialization) initialization = bootstrapProject();
  return initialization;
}
async function bootstrapProject() {
  const revision = modelRevision.value;
  try {
    const [available, equipment, controls] = await Promise.all([readCapabilities(), readEquipmentCatalog(), readControlCatalog()]);
    capabilities.value = available;
    equipmentCatalog.value = equipment;
    controlCatalog.value = controls;
    let saved: string | null = null;
    try { saved = localStorage.getItem(STORAGE_KEY); readOnlyGraph.value = localStorage.getItem(READONLY_STORAGE_KEY); readOnlyDataset.value = localStorage.getItem(DATASET_STORAGE_KEY) ?? readOnlyGraph.value; } catch { /* Storage is optional. */ }
    projectNeedsPreserving.value=!!saved;
    const migrated=await migrateProject(saved ?? JSON.stringify(project.value));
    if(migrated.document){
      if(revision===modelRevision.value){project.value=migrated.document;generation+=1;compileResult.value=null;invalidateArtifacts();if(saved){persist();saveStatus.value='Restored from this browser'}}
    }else{diagnostics.value=migrated.diagnostics;saveStatus.value=saved?'Saved project could not be restored':'Reference project could not be loaded'}
    restoreSimulationPreset();
    // Let the editor watcher enqueue the real authored snapshot before synchronous model checks.
    // A visible canvas does not imply that checks or queued edits have completed.
    await nextTick();
    await runCompile();
  } catch (error) {
    initialization = null;
    engineState.value = 'Compiler unavailable';
    diagnostics.value = [{ code: 'EngineUnavailable', severity: 'error', message: String(error), targets: [] }];
  }
}
