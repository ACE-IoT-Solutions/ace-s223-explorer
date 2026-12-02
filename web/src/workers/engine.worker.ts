/// <reference lib="webworker" />
import init, { capabilities, compile_project, migrate_project, validate_project, validate_turtle, equipment_catalog, control_catalog, import_turtle, generate_artifacts, evaluate_fdd, simulate_project } from '../../pkg/s223_wasm.js';

const ready = init({ module_or_path: new URL('../../pkg/s223_wasm_bg.wasm', import.meta.url) });
const operations = { capabilities, compile_project, migrate_project, validate_project, validate_turtle, equipment_catalog, control_catalog, import_turtle, generate_artifacts, evaluate_fdd, simulate_project };
self.onmessage = async (event: MessageEvent<{ id: number; operation: keyof typeof operations; args: string[] }>) => {
  const { id, operation, args } = event.data;
  try {
    await ready;
    if (!Object.hasOwn(operations, operation)) throw new Error('Unknown engine operation');
    let value: string;
    switch (operation) {
      case 'capabilities': value = capabilities(); break;
      case 'equipment_catalog': value = equipment_catalog(); break;
      case 'control_catalog': value = control_catalog(); break;
      case 'evaluate_fdd': value = evaluate_fdd(args[0], args[1]); break;
      case 'simulate_project': value = simulate_project(args[0], args[1]); break;
      default: value = operations[operation](args[0]);
    }
    self.postMessage({ id, value: JSON.parse(value) });
  } catch (error) {
    self.postMessage({ id, error: error instanceof Error ? error.message : String(error) });
  }
};
