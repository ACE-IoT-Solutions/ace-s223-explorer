import {createInspector,type InspectionResult} from '@ace-iot/cdl-inspector';
import inspectorWasmUrl from '@ace-iot/cdl-inspector/wasm/cdl_inspect_bg.wasm?url';
import {buildDiagram} from '@ace-iot/cdl-diagram';
let inspector:ReturnType<typeof createInspector>|null=null,lastSource:string|null=null,lastResult:InspectionResult|null=null;
// Serialize initialization and inspection so even concurrent first requests use
// one independent inspector instance. The last exact source is the only cache.
let tail=Promise.resolve();
self.onmessage=(event:MessageEvent<{id:number;source?:string;scopePath:string[]}>)=>{
 const {id,source,scopePath}=event.data;
 tail=tail.then(async()=>{
  try{
   inspector??=createInspector(inspectorWasmUrl);
   const engine=await inspector;
   if(source!==undefined&&source!==lastSource){lastResult=engine.inspectCxf(source);lastSource=source}
   if(!lastResult)throw new Error('A CXF source is required before opening a scope');
   const result=lastResult!;
   const scene=result.ok?buildDiagram(result.model,{scopePath}):null;
   const visible=new Set(scene?.nodes.map(node=>node.id)??[]);
   if(result.ok)visible.add(JSON.stringify([result.model.name,...scopePath]));
   self.postMessage({id,result:{scene,instances:result.ok?result.instances.filter(item=>visible.has(item.id)):[],diagnostics:result.diagnostics}});
  }catch(error){self.postMessage({id,error:String(error)})}
 });
};
