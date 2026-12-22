import type {Operation} from './wasm-protocol';

const retainedOperations = new Set<Operation>([
 'generate_workspace_layer','workspace_manifests','inspect_guideline36','simulate_from_graph',
]);
export const usesRetainedDataset=(operation:Operation)=>retainedOperations.has(operation);
export type NativeInvocation=<T>(operation:Operation,args:string[],progress?:((value:unknown)=>void),retainedDataset?:boolean)=>Promise<T>;

/** Mechanical source/handle lifetime management; model interpretation stays native. */
export class RetainedDatasets {
 private handles=new Map<string,string>();
 private tail:Promise<unknown>=Promise.resolve();
 private generation=0;
 private queued=0;
 private session:string;
 constructor(private native:NativeInvocation,private newSession:()=>string=()=>crypto.randomUUID(),private capacity=3){
  if(!Number.isInteger(capacity)||capacity<1||capacity>3)throw new Error('Dataset capacity must be between one and three');
  this.session=newSession();
 }
 get busy(){return this.queued>0}
 reset(){this.generation++;this.handles.clear();this.session=this.newSession()}
 invoke<T>(operation:Operation,args:string[],progress?:((value:unknown)=>void)):Promise<T>{
  if(!usesRetainedDataset(operation)||typeof args[0]!=='string')return Promise.reject(new Error('Invalid retained dataset operation'));
  const source=args[0],generation=this.generation;
  const current=()=>{if(generation!==this.generation)throw new Error('Dataset request cancelled after worker restart')};
  this.queued++;
  const result=this.tail.catch(()=>{}).then(async()=>{
   current();
   let handle=this.handles.get(source);
   if(handle){this.handles.delete(source);this.handles.set(source,handle)}
   else{
    if(this.handles.size>=this.capacity){
     const oldest=this.handles.entries().next().value;
     if(oldest){await this.native('release_dataset',[oldest[1]]);current();this.handles.delete(oldest[0])}
    }
    const value=await this.native<{handle:string}>('retain_dataset',[source,this.session]);current();
    if(typeof value?.handle!=='string'||!value.handle.startsWith(this.session+':')||!(/^[1-9][0-9]{0,19}$/).test(value.handle.slice(this.session.length+1)))throw new Error('Invalid retained dataset response');
    handle=value.handle;this.handles.set(source,handle);
   }
   const value=await this.native<T>(operation,[handle,...args.slice(1)],progress,true);current();return value;
  }).finally(()=>{this.queued--});
  this.tail=result;return result;
 }
}
