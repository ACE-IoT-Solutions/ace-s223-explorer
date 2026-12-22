import {RetainedDatasets,usesRetainedDataset} from './retained-datasets';
import {afterEditorIdle,whenEditorIdle} from './editor-activity';
import type { CompileResult, Diagnostic, EngineCapabilities, MigrationResult, EquipmentTemplate, ControlImplementation, ImportResult } from '../types/project';
import type { GeneratedArtifacts, SimulationEnvelope, SimulationRequest, Evaluation, PointSeries, Rule } from '../types/artifacts';

import type { EditorSensorRecipe, EditorCatalog, EditorOperation, EditorResponse, EditorState, EditorTarget } from '../../../contracts/editor-generated';
import type { ProjectDocument } from '../types/project';
import type { Sample } from '../../../contracts/simulation-generated';
import type { Operation } from './wasm-protocol';
import { assertWorkerIdentity, expectedEngineIdentity } from './engine-identity';
type Pending = { resolve(value: unknown): void; reject(reason: Error): void; timer: ReturnType<typeof setTimeout>; progress?: (value:unknown)=>void };

function createChannel(timeoutMs: number) {
  let worker: Worker | null = null;
  let sequence = 0;
  const pending = new Map<number, Pending>();
  const datasets=new RetainedDatasets(rawInvoke);
  function stop(message: string) {
    worker?.terminate(); worker = null;
    for (const request of pending.values()) { clearTimeout(request.timer); request.reject(new Error(message)); }
    pending.clear();
    datasets.reset();
  }
  function engine() {
    if (worker) return worker;
    worker = new Worker(new URL('../workers/engine.worker.ts', import.meta.url), { type: 'module' });
    worker.onmessage = (event: MessageEvent<{ id: number; value?: unknown; error?: string; identity?: unknown; progress?:unknown }>) => {
      const request = pending.get(event.data.id);
      if (!request) return;
      try { assertWorkerIdentity(event.data.identity); }
      catch (error) { stop(error instanceof Error ? error.message : String(error)); return; }
      if('progress' in event.data){request.progress?.(event.data.progress);clearTimeout(request.timer);request.timer=setTimeout(()=>stop('Model operation timed out'),timeoutMs);return}
      clearTimeout(request.timer); pending.delete(event.data.id);
      if (event.data.error) request.reject(new Error(event.data.error)); else request.resolve(event.data.value);
    };
    worker.onerror = (event) => stop(event.message || 'Model compiler failed to load');
    return worker;
  }
  function rawInvoke<T>(operation: Operation, args: string[] = [],progress?:(value:unknown)=>void,retainedDataset=false): Promise<T> {
    return new Promise((resolve, reject) => {
      const active = engine(); const id = ++sequence;
      const timer = setTimeout(() => stop('Model operation timed out'), timeoutMs);
      pending.set(id, { resolve: value => resolve(value as T), reject, timer, progress });
      active.postMessage({ id, operation, args, identity: expectedEngineIdentity, ...(retainedDataset?{retainedDataset:true}:{}) });
    });
  }
  function invoke<T>(operation:Operation,args:string[]=[],progress?:(value:unknown)=>void):Promise<T>{
    return usesRetainedDataset(operation)?datasets.invoke<T>(operation,args,progress):rawInvoke<T>(operation,args,progress);
  }
  // A completed solver keeps its immutable module/model caches. Active work
  // still needs termination because a synchronous WASM call cannot be aborted.
  function cancel(message: string) { if (pending.size||datasets.busy) stop(message); }
  return { invoke, stop, cancel };
}

// Editor and projections share one module instance; cancellation only terminates physics.
const editor = createChannel(60000);
// Admit one derived job at a time. When an interaction starts, the remaining
// jobs stay in the browser rather than filling the editor worker's message queue.
let projectionTail:Promise<unknown>=Promise.resolve();
const model = {invoke<T>(operation:Operation,args:string[]=[]):Promise<T>{return afterEditorIdle(()=>{
 const result=projectionTail.catch(()=>{}).then(async()=>{await whenEditorIdle();return editor.invoke<T>(operation,args)});
 projectionTail=result;return result;
},['compile_project','render_operator'].includes(operation)?operation:undefined)}};
const simulation = createChannel(60000);
export const readCapabilities = () => model.invoke<EngineCapabilities>('capabilities');
export const readEquipmentCatalog = () => model.invoke<EquipmentTemplate[]>('equipment_catalog');
export const readControlCatalog = () => model.invoke<ControlImplementation[]>('control_catalog');
export const compileProject = (json: string) => model.invoke<CompileResult>('compile_project', [json]);
export const validateProject = (json: string) => model.invoke<Diagnostic[]>('validate_project', [json]);
export const validateTurtle = (turtle: string) => model.invoke<CompileResult>('validate_turtle', [turtle]);
export const migrateProject = (json: string) => model.invoke<MigrationResult>('migrate_project', [json]);
export const importTurtle = (turtle: string) => model.invoke<ImportResult>('import_turtle', [turtle]);
export const generateProjectArtifacts = (json: string) => model.invoke<GeneratedArtifacts>('generate_artifacts', [json]);
export const evaluateFaults = (rules: Rule[], series: PointSeries[]) => model.invoke<Evaluation>('evaluate_fdd', [JSON.stringify(rules), JSON.stringify(series)]);
export const simulateProject = (json: string, request: SimulationRequest) => simulation.invoke<SimulationEnvelope>('simulate_project', [json, JSON.stringify(request)]);
export const stopSimulationWorker = () => simulation.cancel('Simulation stopped');

export const readWorkspaceManifests=(dataset:string)=>model.invoke<Pick<GeneratedArtifacts,'layers'|'lineage'|'diagnostics'>&{fingerprints:Record<string,string>}>('workspace_manifests',[dataset]);
export const generateGraphArtifacts = (dataset: string) => model.invoke<GeneratedArtifacts>('generate_workspace_layers', [dataset, '']);
export const generateGraphLayerArtifacts = (dataset:string,layer:string) => model.invoke<GeneratedArtifacts>('generate_workspace_layer',[dataset,layer,'']);
export const simulateGraph = (dataset: string, request: SimulationRequest,progress?:(sample:Sample)=>void) => simulation.invoke<SimulationEnvelope>('simulate_from_graph', [dataset, JSON.stringify(request)],value=>progress?.(value as Sample));

export const readEditorCatalog = () => editor.invoke<EditorCatalog>('editor_catalog');
export const inspectEditorDocument = (document: ProjectDocument, selection: EditorTarget | null = null,includeControlGeometry=false) => editor.invoke<EditorState>('editor_state', [JSON.stringify(document), JSON.stringify(selection),JSON.stringify(includeControlGeometry)]);
export const operateEditorDocument = (document: ProjectDocument, operation: EditorOperation, selection: EditorTarget | null = null,includeControlGeometry=false) => editor.invoke<EditorResponse>('editor_operation', [JSON.stringify({ document, operation }), JSON.stringify(selection),JSON.stringify(includeControlGeometry)]);

export const exportBrick = (dataset: string) => model.invoke<string>('export_brick',[dataset]);

let engineOperations:Promise<string[]>|null=null;
export const readEngineOperations=()=>engineOperations??=editor.invoke<string[]>('engine_entrypoints').catch(error=>{engineOperations=null;throw error});
export const readSensorRecipes = (document:ProjectDocument) => editor.invoke<EditorSensorRecipe[]>('editor_sensor_recipes',[JSON.stringify(document)]);

export const readAparCatalog = () => model.invoke<import('../../../contracts/fdd-generated').AparDefinition[]>('apar_catalog');
export const evaluateApar = (instances:import('../../../contracts/fdd-generated').AparInstance[],series:PointSeries[],parameters:unknown) => model.invoke<import('../../../contracts/fdd-generated').AparEvaluation>('evaluate_apar',[JSON.stringify(instances),JSON.stringify(series),JSON.stringify(parameters)]);

export const simulateGraphControls = (dataset:string,request:import('../../../contracts/control-runtime-generated').ControlRunRequest) => simulation.invoke<import('../../../contracts/control-runtime-generated').ControlSimulationEnvelope>('simulate_controls_from_graph',[dataset,JSON.stringify(request)]);

export const renderOperator = (scene:import('../../../contracts/scene-generated').Scene,series:PointSeries[],options:import('../../../contracts/operator-generated').WasmOperatorOptions) => model.invoke<import('../../../contracts/operator-generated').OperatorOutput>('render_operator',[JSON.stringify(scene),JSON.stringify(series),JSON.stringify(options)]);

export const readBrickDiagram = (artifact:import('../../../contracts/brick-generated').BrickArtifact,expanded:string[]) => model.invoke<import('../../../contracts/brick-diagram-generated').BrickDiagram>('brick_diagram',[JSON.stringify(artifact),JSON.stringify(expanded)]);

export const copyEditorTargets = (document:ProjectDocument,targets:EditorTarget[]) => editor.invoke<{clipboard:import('../../../contracts/editor-generated').EditorClipboard|null;diagnostics:Diagnostic[]}>('editor_copy',[JSON.stringify(document),JSON.stringify(targets)]);

export const formatRdf = (text:string,format:'turtle'|'trig'='turtle') => model.invoke<string>('format_rdf',[text,format]);
export const readSimulationInputs = (document:ProjectDocument) => model.invoke<import('../../../contracts/simulation-generated').SimulationInputs>('simulation_inputs',[JSON.stringify(document)]);

export const readDefaultLayerContext=(dataset:string,series?:PointSeries[])=>model.invoke<{controlRequest:import('../../../contracts/control-runtime-generated').ControlRunRequest;simulationRequest:SimulationRequest;aparParameters:import('../../../contracts/fdd-generated').AparParameters;addedContext:unknown[];modelValues:Record<string,import('./layer-context').ModelContextValue>}>('default_layer_context',[dataset,series?JSON.stringify(series):'']);
let inspectionCache:{dataset:string;promise:Promise<import('../types/guideline36').G36Inspection>}|null=null;
export const inspectGuideline36=(dataset:string)=>{if(inspectionCache?.dataset===dataset)return inspectionCache.promise;const promise=model.invoke<import('../types/guideline36').G36Inspection>('inspect_guideline36',[dataset]);inspectionCache={dataset,promise};void promise.catch(()=>{if(inspectionCache?.promise===promise)inspectionCache=null});return promise};
export const generateGuideline36=(document:ProjectDocument,ownerIri:string,values:Record<string,number>)=>model.invoke<import('../types/guideline36').G36Edit>('generate_guideline36',[JSON.stringify(document),ownerIri,JSON.stringify(values)]);
export const detachGuideline36=(document:ProjectDocument,ownerIri:string)=>model.invoke<import('../types/guideline36').G36Edit>('detach_guideline36',[JSON.stringify(document),ownerIri]);
export const evaluateAparFromGraph=(dataset:string,instances:import('../../../contracts/fdd-generated').AparInstance[],series:PointSeries[],parameters:unknown)=>model.invoke<import('../../../contracts/fdd-generated').AparEvaluation>('evaluate_apar_from_graph',[dataset,JSON.stringify(instances),JSON.stringify(series),JSON.stringify(parameters)]);
export const readLayerModelValues=(dataset:string,ownerIri:string)=>model.invoke<{modelValues:Record<string,import('./layer-context').ModelContextValue>;parameterValues:Record<string,number>;diagnostics:Diagnostic[]}>('layer_model_values',[dataset,ownerIri]);

export const evaluateGuideline36=(dataset:string,series:PointSeries[],parameters:Partial<import('../../../contracts/guideline36-generated').Parameters>)=>model.invoke<import('../../../contracts/guideline36-generated').Evaluation>('guideline36_from_graph',[dataset,JSON.stringify(series),JSON.stringify(parameters)]);

export const readGuidelineSourceDiagram=(sequenceId:string,classIri:string,document?:ProjectDocument,ownerIri?:string,sourcePath?:string)=>model.invoke<import('../../../contracts/g36-generated').G36SourceCanvas>('guideline36_source_diagram',[sequenceId,classIri,...(document&&ownerIri?[JSON.stringify(document),ownerIri,...(sourcePath?[sourcePath]:[])]:[])]);

export const readWorkspaceStages=(dataset:string)=>model.invoke<{stages:import('../../../contracts/artifacts-generated').GenerationStage[];diagnostics:Diagnostic[]}>('generate_workspace_stages',[dataset]);

/** Native lineage joins generated uses with actual sampled series; called only for a selected source. */
export const readLineage=(artifacts:GeneratedArtifacts,iri:string,physical:SimulationEnvelope|null)=>model.invoke<import('../../../contracts/artifacts-generated').LineageEntry|null>('lineage',[JSON.stringify({artifacts:{lineage:artifacts.lineage},simulation:physical?{series:physical.series.map(item=>({propertyId:item.propertyId}))}:null}),iri]);
