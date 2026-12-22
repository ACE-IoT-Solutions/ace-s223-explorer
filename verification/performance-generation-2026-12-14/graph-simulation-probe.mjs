import fs from 'node:fs';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {createHash} from 'node:crypto';
const root=process.env.S223_PERF_OUTPUT??'target/performance-2026-12-14';
fs.mkdirSync(root,{recursive:true});
const source=fs.readFileSync('examples/guideline36-two-zone.json','utf8');
const request=fs.readFileSync('examples/guideline36-two-zone-plant-request.json','utf8');
let dataset;
for(const [name,pkg]of [['before','target/publish/bulk-pkg'],['after','web/pkg']]){
 const api=await import(pathToFileURL(resolve(pkg,'s223_wasm.js')));
 const bytes=fs.readFileSync(resolve(pkg,'s223_wasm_bg.wasm'));await api.default({module_or_path:bytes});
 dataset??=JSON.parse(api.compile_project(source)).dataset;
 const start=performance.now(),result=api.simulate_from_graph(dataset,request);
 fs.writeFileSync(`${root}/graph-simulation-${name}.json`,result);
 console.log(JSON.stringify({name,wasmSha256:createHash('sha256').update(bytes).digest('hex'),milliseconds:performance.now()-start,bytes:result.length,samples:JSON.parse(result).result.samples.length}));
}
