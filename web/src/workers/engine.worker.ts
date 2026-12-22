/// <reference lib="webworker" />
import init, * as module from '../../pkg/s223_wasm.js';
import { assertEngineCompatibility } from '../lib/engine-compatibility';
import { assertWorkerIdentity, expectedEngineIdentity } from '../lib/engine-identity';
import { operations, type Operation } from '../lib/wasm-protocol';

let activeProgressId:number|null=null;
(globalThis as unknown as {__s223NativeProgress:(payload:string)=>void}).__s223NativeProgress=payload=>{if(activeProgressId!==null)self.postMessage({id:activeProgressId,identity:expectedEngineIdentity,progress:JSON.parse(payload)})};
const ready = (async () => {
  const response = await fetch(new URL('../../pkg/s223_wasm_bg.wasm', import.meta.url));
  if (!response.ok) throw new Error('Model engine binary could not be loaded');
  const bytes = await response.arrayBuffer();
  const hash = await crypto.subtle.digest('SHA-256', bytes);
  const wasmSha256 = Array.from(new Uint8Array(hash), value => value.toString(16).padStart(2, '0')).join('');
  assertWorkerIdentity({ ...expectedEngineIdentity, wasmSha256 });
  await init({ module_or_path: bytes });
  assertEngineCompatibility(JSON.parse(module.capabilities()));
})();
const allowed = new Set<string>(operations);
const entryPoints = module as unknown as Record<string, unknown>;
self.onmessage = async (event: MessageEvent<{ id: number; operation: Operation; args: string[]; identity?: unknown; retainedDataset?: boolean }>) => {
  const { id, operation, args, identity, retainedDataset } = event.data;
  try {
    assertWorkerIdentity(identity);
    await ready;
    if(operation === 'engine_entrypoints') { self.postMessage({id,identity:expectedEngineIdentity,value:operations.filter(name=>typeof entryPoints[name] === 'function')}); return; }
    const entryPoint = entryPoints[operation];
    if (!allowed.has(operation) || typeof entryPoint !== 'function') throw new Error(`Engine operation unavailable: ${operation}`);
    activeProgressId=operation==='simulate_from_graph'?id:null;
    const retained=entryPoints.invoke_retained_dataset;
    if(retainedDataset&&typeof retained!=='function')throw new Error('Retained dataset protocol is unavailable');
    const value = retainedDataset
      ? (retained as (...args:string[])=>string)(args[0]!,operation,JSON.stringify(args.slice(1)))
      : (entryPoint as (...args: string[]) => string)(...args);
    activeProgressId=null;
    self.postMessage({ id, identity: expectedEngineIdentity, value: operation === 'export_brick' ? value : JSON.parse(value) });
  } catch (error) {
    activeProgressId=null;
    self.postMessage({ id, identity: expectedEngineIdentity, error: error instanceof Error ? error.message : String(error) });
  }
};
