import type { CompileResult, Diagnostic, EngineCapabilities, MigrationResult, EquipmentTemplate, ControlImplementation, ImportResult } from '../types/project';
import type { GeneratedArtifacts, SimulationEnvelope, SimulationRequest, Evaluation, PointSeries, Rule } from '../types/artifacts';

type Operation = 'capabilities' | 'compile_project' | 'migrate_project' | 'validate_project' | 'validate_turtle' | 'equipment_catalog' | 'control_catalog' | 'import_turtle' | 'generate_artifacts' | 'evaluate_fdd' | 'simulate_project';
type Pending = { resolve(value: unknown): void; reject(reason: Error): void; timer: ReturnType<typeof setTimeout> };

function createChannel(timeoutMs: number) {
  let worker: Worker | null = null;
  let sequence = 0;
  const pending = new Map<number, Pending>();
  function stop(message: string) {
    worker?.terminate(); worker = null;
    for (const request of pending.values()) { clearTimeout(request.timer); request.reject(new Error(message)); }
    pending.clear();
  }
  function engine() {
    if (worker) return worker;
    worker = new Worker(new URL('../workers/engine.worker.ts', import.meta.url), { type: 'module' });
    worker.onmessage = (event: MessageEvent<{ id: number; value?: unknown; error?: string }>) => {
      const request = pending.get(event.data.id);
      if (!request) return;
      clearTimeout(request.timer); pending.delete(event.data.id);
      if (event.data.error) request.reject(new Error(event.data.error)); else request.resolve(event.data.value);
    };
    worker.onerror = (event) => stop(event.message || 'Model compiler failed to load');
    return worker;
  }
  function invoke<T>(operation: Operation, args: string[] = []): Promise<T> {
    return new Promise((resolve, reject) => {
      const active = engine(); const id = ++sequence;
      const timer = setTimeout(() => { pending.delete(id); reject(new Error('Model operation timed out')); }, timeoutMs);
      pending.set(id, { resolve: value => resolve(value as T), reject, timer });
      active.postMessage({ id, operation, args });
    });
  }
  return { invoke, stop };
}

const model = createChannel(60000);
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
export const stopSimulationWorker = () => simulation.stop('Simulation stopped');
