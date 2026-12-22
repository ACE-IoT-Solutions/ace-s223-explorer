#!/usr/bin/env node
// Real protocol-9 WASM checks; runtime equivalence is separate from physical reference accuracy.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdirSync,mkdtempSync,rmSync} from 'node:fs';
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {tmpdir} from 'node:os';
import {fileURLToPath} from 'node:url';
import init,* as engine from '../web/pkg/s223_wasm.js';
import {physicsComparator} from './physics-parity.mjs';
const root=fileURLToPath(new URL('..',import.meta.url));
const cli=resolve(root,process.env.S223_NATIVE_CLI??'target/release/s223-cli');
const output=resolve(root,process.env.S223_RETAINED_EVIDENCE??'target/retained-datasets');
const module=readFileSync(resolve(root,'web/pkg/s223_wasm_bg.wasm'));
const sha=value=>createHash('sha256').update(value).digest('hex');
await init({module_or_path:module});assert.equal(JSON.parse(engine.capabilities()).workerProtocolRevision,9);
const sourceProject='examples/single-duct-vav.json';
const dataset=execFileSync(cli,['compile-dataset',resolve(root,sourceProject)],{encoding:'utf8',maxBuffer:32*1024*1024});
const request=JSON.stringify({...JSON.parse(readFileSync(resolve(root,'examples/simulation-request.json'),'utf8')),durationSeconds:300});
const session='actual-wasm-parity';
const retained=JSON.parse(engine.retain_dataset(dataset,session));assert.equal(retained.prepared,true);
const handle=retained.handle,checks=[];let progress=[];
globalThis.__s223NativeProgress=payload=>progress.push(JSON.parse(payload));
for(const [operation,args,stateless] of [
 ['generate_workspace_layer',['hmi',''],()=>engine.generate_workspace_layer(dataset,'hmi','')],
 ['workspace_manifests',[],()=>engine.workspace_manifests(dataset)],
 ['inspect_guideline36',[],()=>engine.inspect_guideline36(dataset)],
 ['simulate_from_graph',[request],()=>engine.simulate_from_graph(dataset,request)],
]){
 const expected=JSON.parse(stateless());progress=[];
 const actual=JSON.parse(engine.invoke_retained_dataset(handle,operation,JSON.stringify(args)));
 assert.deepEqual(actual,expected,operation);checks.push({operation,completeStatelessResultEqual:true});
 if(operation==='simulate_from_graph'){
  assert.ok(actual.result.samples.length>1);assert.ok(progress.length>0);
  const scratch=mkdtempSync(resolve(tmpdir(),'s223-retained-parity-'));
  try{
   writeFileSync(resolve(scratch,'source.trig'),dataset);writeFileSync(resolve(scratch,'request.json'),request);
   const native=JSON.parse(execFileSync(cli,['simulate-graph',resolve(scratch,'source.trig'),resolve(scratch,'request.json')],{encoding:'utf8',maxBuffer:64*1024*1024}));
   const comparator=physicsComparator();comparator.same(actual.result,native.result,'physicalResult');comparator.same(actual.series,native.series,'observationSeries');
   checks.push({operation:'native-physical-and-series',completePhysicalAndSeriesEqual:true,residualComparison:comparator.stats,progressEvents:progress.length});
  }finally{rmSync(scratch,{recursive:true,force:true})}
 }
}
const b=JSON.parse(engine.retain_dataset('<urn:b> <urn:p> <urn:o> .',session)).handle;
const c=JSON.parse(engine.retain_dataset('<urn:c> <urn:p> <urn:o> .',session)).handle;
assert.throws(()=>engine.retain_dataset('',session),/DatasetRegistryFull/);
engine.release_dataset(b);
const d=JSON.parse(engine.retain_dataset('<urn:d> <urn:p> <urn:o> .',session)).handle;assert.notEqual(d,b);
assert.throws(()=>engine.invoke_retained_dataset(b,'inspect_guideline36','[]'),/UnknownDatasetHandle/);
assert.throws(()=>engine.invoke_retained_dataset('other-worker:1','inspect_guideline36','[]'),/UnknownDatasetHandle/);
assert.throws(()=>engine.invoke_retained_dataset(handle,'inspect_guideline36','[1]'),/InvalidDatasetArguments/);
assert.throws(()=>engine.invoke_retained_dataset(handle,'compile_project','[]'),/UnsupportedDatasetOperation/);
assert.throws(()=>engine.retain_dataset('', 'another-worker'),/DatasetSessionMismatch/);
for(const id of [handle,c,d])engine.release_dataset(id);
const badExpected=JSON.parse(engine.generate_workspace_layer('not RDF','hmi',''));
const bad=JSON.parse(engine.retain_dataset('not RDF',session));assert.equal(bad.prepared,false);
assert.deepEqual(JSON.parse(engine.invoke_retained_dataset(bad.handle,'generate_workspace_layer','["hmi",""]')),badExpected);
engine.release_dataset(bad.handle);
assert.equal(sha(module),JSON.parse(readFileSync(resolve(root,'web/pkg/engine-build.json'),'utf8')).wasmSha256);
mkdirSync(output,{recursive:true});
writeFileSync(resolve(output,'input.trig'),dataset);writeFileSync(resolve(output,'request.json'),request);
writeFileSync(resolve(output,'result.json'),JSON.stringify({status:'pass',independentPhysicalValidation:false,publishedVerification:false,scope:'Actual retained/stateless WASM parity and current native physical/observation runtime comparison; not independent physical validation.',capturedAt:new Date().toISOString(),wasmSha256:sha(module),nativeCliSha256:sha(readFileSync(cli)),project:sourceProject,projectSha256:sha(readFileSync(resolve(root,sourceProject))),datasetSha256:sha(dataset),requestSha256:sha(request),checkerSha256:sha(readFileSync(fileURLToPath(import.meta.url))),checks,lifecycle:{boundedCapacity:true,explicitRelease:true,staleHandleRejected:true,foreignSessionRejected:true,malformedCallRejected:true,invalidRdfDiagnosticContractPreserved:true}},null,2)+'\n');
console.log('Actual retained/stateless WASM results, physical/series parity, progress and lifecycle guards pass');
