// Peak WASM linear memory is a deterministic allocation measure, not process RSS.
import fs from 'node:fs';
import {createHash} from 'node:crypto';
const root=new URL('../../',import.meta.url),read=p=>fs.readFileSync(new URL(p,root));
const previous=fs.readdirSync(new URL('web/dist/assets/',root)).find(p=>p.startsWith('s223_wasm_bg-')&&p.endsWith('.wasm'));
const old=read(`web/dist/assets/${previous}`),next=read('web/pkg/s223_wasm_bg.wasm');
const sha=b=>createHash('sha256').update(b).digest('hex');
if(sha(old)!==JSON.parse(read('verification/performance-review/baseline-engine.json')).wasmSha256)throw Error('Baseline server assets have changed');
const oldImports=WebAssembly.Module.imports(await WebAssembly.compile(old));
const newImports=WebAssembly.Module.imports(await WebAssembly.compile(next));
if(JSON.stringify(oldImports)!==JSON.stringify(newImports))throw Error('Different import ABI; use matching glue');
const source=read('examples/guideline36-two-zone.json').toString();const rows=[];
for(const [label,bytes] of [['baseline',old],['candidate',next]]){
 const api=await import(new URL(`../../web/pkg/s223_wasm.js?memory-${label}`,import.meta.url));
 const exports=await api.default({module_or_path:bytes});const initial=exports.memory.buffer.byteLength;
 const start=performance.now();const result=JSON.parse(api.compile_project(source));const compileMs=performance.now()-start;
 if(!result.semantic?.conforms||result.semantic.issues.length)throw Error(`${label} semantic failure`);
 const afterCompile=exports.memory.buffer.byteLength;
 const output=JSON.parse(api.generate_workspace_layers(result.dataset,''));
 if(output.scene.diagnostics.length)throw Error(`${label} scene failure`);
 rows.push({label,wasmSha256:sha(bytes),initialLinearBytes:initial,afterCompileLinearBytes:afterCompile,afterGenerationLinearBytes:exports.memory.buffer.byteLength,compileMs,symbols:output.scene.symbols.length,connections:output.scene.lines.length,semanticConforms:true});
}
fs.writeFileSync(new URL('linear-memory.json',import.meta.url),JSON.stringify({scope:'Same source and import ABI, separate fresh WASM instances. Linear memory high-water marks; excludes JavaScript heap and does not claim process RSS.',rows},null,2)+'\n');console.log(JSON.stringify(rows,null,2));
