import { computed, ref } from 'vue';
import reference from '../../../examples/single-duct-vav.json';
import branched from '../../../examples/branched-air-water.json';
import referenceRequest from '../../../examples/simulation-request.json';
import branchedRequest from '../../../examples/branched-simulation-request.json';
import type { CompileResult, Diagnostic, EngineCapabilities, ProjectDocument, EquipmentTemplate, ControlImplementation } from '../types/project';
import type { GeneratedArtifacts, SimulationEnvelope, SimulationRequest, Evaluation, PointSeries } from '../types/artifacts';
import { compileProject, migrateProject, readCapabilities, readEquipmentCatalog, readControlCatalog, generateProjectArtifacts, evaluateFaults, simulateProject, stopSimulationWorker, importTurtle, validateTurtle } from './wasm';

const STORAGE_KEY = 'ace-s223-project-v1';
const READONLY_STORAGE_KEY = 'ace-s223-readonly-graph-v1';
const clone = <T>(value: T): T => JSON.parse(JSON.stringify(value));
export const project = ref<ProjectDocument>(clone(reference));
export const diagnostics = ref<Diagnostic[]>([]);
export const compileResult = ref<CompileResult | null>(null);
export const capabilities = ref<EngineCapabilities | null>(null);
export const engineState = ref('Loading model compiler');
export const saveStatus = ref('Reference project loaded');
export const focusTarget = ref<string | null>(null);
export const equipmentCatalog = ref<EquipmentTemplate[]>([]);
export const controlCatalog = ref<ControlImplementation[]>([]);
export const artifacts = ref<GeneratedArtifacts | null>(null);
export const artifactState = ref('No generated views');
export const simulation = ref<SimulationEnvelope | null>(null);
export const simulationPreset = ref<SimulationRequest>(clone(referenceRequest));
export const simulationState = ref('No simulation run');
export const fddEvaluation = ref<Evaluation | null>(null);
export const fddState = ref('No evaluation');
export const readOnlyGraph = ref<string | null>(null);
export const graphValidation = ref<CompileResult | null>(null);
export const graphValidationState = ref('Not validated');
export const importDiagnostics = ref<Diagnostic[]>([]);
export const modelRevision = ref(0);
const past = ref<ProjectDocument[]>([]);
const future = ref<ProjectDocument[]>([]);
export const canUndo = computed(() => past.value.length > 0);
export const canRedo = computed(() => future.value.length > 0);
let generation = 0;
let artifactGeneration = 0;
let simulationGeneration = 0;
let fddGeneration = 0;

function invalidateArtifacts() {
  modelRevision.value += 1;
  artifactGeneration += 1;
  fddGeneration += 1;
  artifacts.value = null;
  artifactState.value = 'Generated views need updating';
  fddEvaluation.value = null;
  fddState.value = 'No evaluation';
  resetSimulation();
}

function persist() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(project.value));
    saveStatus.value = 'Saved in this browser';
  } catch {
    saveStatus.value = 'Browser storage unavailable — export your project';
  }
}

export function updateProject(next: ProjectDocument) {
  if (JSON.stringify(next) === JSON.stringify(project.value)) return;
  if (next.project.id !== project.value.project.id) simulationPreset.value = clone(referenceRequest);
  past.value = [...past.value.slice(-49), clone(project.value)];
  future.value = [];
  project.value = clone(next);
  compileResult.value = null;
  exitReadOnlyGraph();
  invalidateArtifacts();
  persist();
  void runCompile();
}
export function undo() {
  const previous = past.value.pop();
  if (!previous) return;
  future.value.push(clone(project.value));
  project.value = previous;
  compileResult.value = null;
  invalidateArtifacts();
  persist();
  void runCompile();
}
export function redo() {
  const next = future.value.pop();
  if (!next) return;
  past.value.push(clone(project.value));
  project.value = next;
  compileResult.value = null;
  invalidateArtifacts();
  persist();
  void runCompile();
}
export async function runCompile() {
  const currentGeneration = ++generation;
  engineState.value = 'Compiling model';
  try {
    const result = await compileProject(JSON.stringify(project.value));
    if (currentGeneration !== generation) return;
    compileResult.value = result;
    diagnostics.value = result.diagnostics;
    engineState.value = 'Compiler ready';
  } catch (error) {
    if (currentGeneration !== generation) return;
    compileResult.value = null;
    diagnostics.value = [{ code: 'EngineUnavailable', severity: 'error', message: String(error), targets: [] }];
    engineState.value = 'Compiler unavailable';
  }
}
export async function importProject(text: string): Promise<boolean> {
  try {
    const migrated = await migrateProject(text);
    if (!migrated.document) { diagnostics.value = migrated.diagnostics; return false; }
    updateProject(migrated.document);
    return true;
  } catch (error) {
    diagnostics.value = [{ code: 'ImportFailed', severity: 'error', message: String(error), targets: [] }];
    return false;
  }
}
export async function importTurtleProject(text: string): Promise<'editable' | 'readonly' | 'error'> {
  try {
    const result = await importTurtle(text);
    importDiagnostics.value = result.diagnostics;
    if (result.project) { updateProject(result.project); return 'editable'; }
    if (result.turtle !== null) {
      graphValidation.value = null;
      graphValidationState.value = 'Not validated';
      readOnlyGraph.value = result.turtle;
      try { localStorage.setItem(READONLY_STORAGE_KEY, result.turtle); }
      catch { importDiagnostics.value.push({ code: 'GraphStorageUnavailable', severity: 'warning', message: 'This graph is preserved for this visit. Download it before leaving; browser storage is unavailable.', targets: [] }); }
      return 'readonly';
    }
    return 'error';
  } catch (error) {
    importDiagnostics.value = [{ code: 'ImportFailed', severity: 'error', message: String(error), targets: [] }];
    return 'error';
  }
}
export function exitReadOnlyGraph() {
  readOnlyGraph.value = null;
  graphValidation.value = null;
  graphValidationState.value = 'Not validated';
  try { localStorage.removeItem(READONLY_STORAGE_KEY); } catch { /* An exported graph is still available for backup. */ }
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

export async function generateArtifacts() {
  await initializeProject();
  if (readOnlyGraph.value !== null) { artifactState.value = 'Imported graph is read-only'; return; }
  const token = ++artifactGeneration;
  const revision = modelRevision.value;
  artifactState.value = 'Generating model views';
  try {
    const result = await generateProjectArtifacts(JSON.stringify(project.value));
    if (token !== artifactGeneration || revision !== modelRevision.value) return;
    artifacts.value = result;
    artifactState.value = 'Generated views ready';
  } catch (error) {
    if (token !== artifactGeneration) return;
    artifacts.value = null;
    artifactState.value = `Generation failed: ${String(error)}`;
  }
}
export async function runSimulation(request: SimulationRequest) {
  stopSimulationWorker();
  const token = ++simulationGeneration;
  const revision = modelRevision.value;
  simulation.value = null;
  fddGeneration += 1;
  fddEvaluation.value = null;
  fddState.value = 'No evaluation';
  simulationState.value = 'Running simulation';
  try {
    const result = await simulateProject(JSON.stringify(project.value), request);
    if (token !== simulationGeneration || revision !== modelRevision.value) return;
    simulation.value = result;
    simulationState.value = result.result ? 'Simulation complete' : 'Simulation needs attention';
  } catch (error) {
    if (token !== simulationGeneration) return;
    simulationState.value = `Simulation failed: ${String(error)}`;
  }
}
export function stopSimulation() {
  simulationGeneration += 1;
  stopSimulationWorker();
  simulationState.value = 'Simulation stopped';
}
export function resetSimulation() {
  simulationGeneration += 1;
  stopSimulationWorker();
  simulation.value = null;
  fddGeneration += 1;
  simulationState.value = 'No simulation run';
  fddEvaluation.value = null;
  fddState.value = 'No evaluation';
}
export async function runFdd(series: PointSeries[]) {
  const rules = artifacts.value?.fdd?.rules;
  const token = ++fddGeneration;
  const revision = modelRevision.value;
  if (!rules) { fddEvaluation.value = { results: [], diagnostics: [{ code: 'NoRules', severity: 'error', message: 'Generate model rules before evaluating data.', targets: [] }] }; fddState.value = 'Evaluation needs attention'; return; }
  fddState.value = 'Evaluating rules';
  try {
    const result = await evaluateFaults(clone(rules), clone(series));
    if (token === fddGeneration && revision === modelRevision.value) { fddEvaluation.value = result; fddState.value = 'Evaluation complete'; }
  } catch (error) {
    if (token === fddGeneration) { fddEvaluation.value = { results: [], diagnostics: [{ code: 'EvaluationFailed', severity: 'error', message: String(error), targets: [] }] }; fddState.value = 'Evaluation failed'; }
  }
}
export function loadReference() { updateProject(clone(reference)); simulationPreset.value = clone(referenceRequest); }
export function loadBranched() { updateProject(clone(branched)); simulationPreset.value = clone(branchedRequest); }
export function resetProject() {
  updateProject({ schema: 'pid-project-v1', project: { id: 'untitled', name: 'Untitled project' }, equipment: [], connections: [], zones: [], properties: [], sensors: [], functionBlocks: [], brickContainers: [] });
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
    try { saved = localStorage.getItem(STORAGE_KEY); readOnlyGraph.value = localStorage.getItem(READONLY_STORAGE_KEY); } catch { /* Storage is optional. */ }
    if (saved) {
      const migrated = await migrateProject(saved);
      if (migrated.document) {
        if (revision === modelRevision.value) {
          project.value = migrated.document;
          generation += 1;
          compileResult.value = null;
          invalidateArtifacts();
          saveStatus.value = 'Restored from this browser';
        }
      } else { diagnostics.value = migrated.diagnostics; saveStatus.value = 'Saved project could not be restored'; }
    }
    await runCompile();
  } catch (error) {
    initialization = null;
    engineState.value = 'Compiler unavailable';
    diagnostics.value = [{ code: 'EngineUnavailable', severity: 'error', message: String(error), targets: [] }];
  }
}
