#!/usr/bin/env node
// Complete current artifact parity. Independent conformance is a separate fresh gate;
// this deliberately does not promote or reuse a historical external receipt.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync,readdirSync,writeFileSync,mkdirSync,mkdtempSync,rmSync,existsSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {tmpdir} from 'node:os';
import init,{generate_artifacts} from '../web/pkg/s223_wasm.js';
const root=fileURLToPath(new URL('..',import.meta.url));
const output=resolve(root,process.env.ARTIFACT_REPLAY_OUTPUT??'target/current-runtime-artifacts');
const cli=resolve(root,process.env.S223_NATIVE_CLI??'target/release/s223-cli');
const python=process.env.S223_ORACLE_PYTHON??(existsSync(resolve(root,'.venv/bin/python'))?resolve(root,'.venv/bin/python'):'python3');
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const module=readFileSync(resolve(root,'web/pkg/s223_wasm_bg.wasm'));
const identity=JSON.parse(readFileSync(resolve(root,'web/pkg/engine-build.json'),'utf8'));
assert.equal(sha(module),identity.wasmSha256);assert.equal(module.length,identity.bytes);
const nativeCliSha256=sha(readFileSync(cli));
function canonical(value){
 const scratch=mkdtempSync(resolve(tmpdir(),'s223-current-parity-'));
 try{
  const input=resolve(scratch,'input.json'),output=resolve(scratch,'output.json');writeFileSync(input,JSON.stringify(value));
  const run=spawnSync(python,[resolve(root,'scripts/normalize-artifact-proof.py'),input,output],{encoding:'utf8',timeout:120000,maxBuffer:1024*1024});
  assert.equal(run.status,0,run.stderr||String(run.error??run.signal));return JSON.parse(readFileSync(output,'utf8'));
 }finally{rmSync(scratch,{recursive:true,force:true});}
}
await init({module_or_path:module});mkdirSync(output,{recursive:true});const cases=[];
for(const name of readdirSync(resolve(root,'examples')).filter(name=>name.endsWith('.json')).sort()){
 const path=resolve(root,'examples',name),text=readFileSync(path,'utf8');if(JSON.parse(text).schema!=='pid-project-v1')continue;
 const run=spawnSync(cli,['generate-project',path],{encoding:'utf8',maxBuffer:64*1024*1024});assert.equal(run.status,0,run.stderr);
 const native=JSON.parse(run.stdout),wasm=JSON.parse(generate_artifacts(text));
 assert.deepEqual(canonical(wasm),canonical(native),`${name}: complete native/WASM artifact mismatch`);
 cases.push({project:`examples/${name}`,projectSha256:sha(text),fullNativeWasmArtifactEqual:true});console.log(`${name}: complete native/WASM artifacts match`);
}
assert.ok(cases.length>0);assert.equal(sha(readFileSync(cli)),nativeCliSha256);assert.equal(sha(readFileSync(resolve(root,'web/pkg/s223_wasm_bg.wasm'))),identity.wasmSha256);
writeFileSync(resolve(output,'result.json'),JSON.stringify({scope:'Complete current native/WASM artifact parity; exact RDF1.1 canonicalization, opaque context values and complete field/array comparisons. No independent external execution or historical receipt reuse claimed.',nativeCliSha256,wasmSha256:identity.wasmSha256,checkerSha256:sha(readFileSync(fileURLToPath(import.meta.url))),cases},null,2)+'\n');
