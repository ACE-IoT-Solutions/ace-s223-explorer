import type {DiagramScene} from '@ace-iot/cdl-diagram';
import type {InspectionDiagnostic,InspectedInstance} from '@ace-iot/cdl-inspector';
export type CxfDiagramResult={scene:DiagramScene|null;instances:InspectedInstance[];diagnostics:InspectionDiagnostic[]};
/** A separate inspection worker keeps CDL parsing/routing off the editor's command queue. */
export function createCdlDiagramClient(){
 const worker=new Worker(new URL('../workers/cdl-diagram.worker.ts',import.meta.url),{type:'module'});
 let sequence=0,lastSource:string|null=null;
 const pending=new Map<number,{resolve:(result:CxfDiagramResult)=>void;reject:(error:Error)=>void}>();
 worker.onmessage=(event:MessageEvent<{id:number;result?:CxfDiagramResult;error?:string}>)=>{
  const request=pending.get(event.data.id);if(!request)return;pending.delete(event.data.id);
  if(event.data.result)request.resolve(event.data.result);else request.reject(new Error(event.data.error??'CDL inspection failed'));
 };
 function fail(message:string){for(const request of pending.values())request.reject(new Error(message));pending.clear()}
 worker.onerror=event=>fail(event.message||'CDL inspection worker failed');
 return{
  render(source:string,scopePath:string[]):Promise<CxfDiagramResult>{return new Promise((resolve,reject)=>{const id=++sequence;pending.set(id,{resolve,reject});worker.postMessage({id,...(source!==lastSource?{source}:{}),scopePath:[...scopePath]});lastSource=source})},
  dispose(){worker.terminate();fail('CDL viewer closed')},
 };
}
