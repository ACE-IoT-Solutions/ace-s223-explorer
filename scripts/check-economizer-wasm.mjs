#!/usr/bin/env node
// Replay the shipped dual-path model with its explicit physical teaching inputs.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { resolve, dirname } from 'node:path';
import { gzipSync } from 'node:zlib';
import { physicsComparator } from './physics-parity.mjs';
import init, { capabilities, simulate_project } from '../web/pkg/s223_wasm.js';
const root=resolve(dirname(fileURLToPath(import.meta.url)),'..');
const digest=bytes=>createHash('sha256').update(bytes).digest('hex');
const projectPath=resolve(root,'examples/economizer-dual-path.json');
const requestPath=resolve(root,'examples/economizer-simulation-request.json');
const cli=resolve(root,process.env.S223_NATIVE_CLI??'target/release/s223-cli');
const project=fs.readFileSync(projectPath,'utf8'),request=fs.readFileSync(requestPath,'utf8');
const bytes=fs.readFileSync(resolve(root,'web/pkg/s223_wasm_bg.wasm'));
const build=JSON.parse(fs.readFileSync(resolve(root,'web/pkg/engine-build.json'),'utf8'));
assert.equal(digest(bytes),build.wasmSha256);assert.equal(bytes.length,build.bytes);
await init({module_or_path:bytes});
const nativeRun=spawnSync(cli,['simulate-project',projectPath,requestPath],{encoding:'utf8',maxBuffer:32*1024*1024});
assert.equal(nativeRun.status,0,nativeRun.stderr);
const native=JSON.parse(nativeRun.stdout),actual=JSON.parse(simulate_project(project,request));
const {same: compare, stats: residualComparison} = physicsComparator();
assert.ok(actual.result,JSON.stringify(actual.diagnostics));assert.deepEqual(actual.diagnostics,[]);
assert.equal(actual.semanticConformance,'official-shacl-conforms');
compare(native.result,actual.result);compare(native.series,actual.series,'series');
console.log(JSON.stringify({residualComparison}));
const result=actual.result;
const entity=id=>`urn:pid:${JSON.parse(project).project.id}:entity:${id}`;
const physicalRequest=JSON.parse(request);
assert.equal(result.samples.length,Math.ceil(physicalRequest.durationSeconds/physicalRequest.timestepSeconds)+1);
for(const sample of result.samples){
 for(const [edge,expected] of [['c1',.2],['c2',1],['c9',.8],['return-recirculation',.8],['return-relief',.2]])assert.ok(Math.abs(sample.edgeMassFlowsKgS[entity(edge)]-expected)<1e-10,`${edge}: wrong physical flow`);
}
assert.ok(Math.abs(result.combinedEnergyBalanceResidualJ)<1e-3);
assert.ok(result.nodeBalances.every(node=>Math.abs(node.massResidualKg)<1e-8));
const exchange=id=>result.boundaryExchanges.find(item=>item.boundaryId===entity(id));
assert.ok(Math.abs(exchange('outdoor-air-damper').massInKg-.2*physicalRequest.durationSeconds)<1e-7);
assert.ok(Math.abs(exchange('relief-damper').massOutKg-.2*physicalRequest.durationSeconds)<1e-7);
const unsupported=[];
for(const [name,equipmentClass] of [['hot-water-plant','Boiler'],['chilled-water-plant','Chiller']]){
 const input=fs.readFileSync(resolve(root,`examples/${name}.json`),'utf8');
 const outcome=JSON.parse(simulate_project(input,fs.readFileSync(resolve(root,'examples/simulation-request.json'),'utf8')));
 assert.equal(outcome.result,null,`${name}: unsupported equipment must not be silently simulated`);
 const named=outcome.diagnostics.filter(item=>item.code==='UnsupportedPhysicalEquipment'&&item.targets.includes(`urn:pid:${JSON.parse(input).project.id}:entity:source`)&&item.message.includes(equipmentClass));
 assert.ok(named.length,JSON.stringify(outcome.diagnostics));
 unsupported.push({project:name,diagnostics:named});
}
const output=resolve(root,process.env.ECONOMIZER_PROOF_OUTPUT??'verification/followups/economizer-simulation');fs.mkdirSync(output,{recursive:true});
fs.writeFileSync(resolve(output,'project-input.json'),project);fs.writeFileSync(resolve(output,'request-input.json'),request);
const trace=gzipSync(JSON.stringify({result:actual.result,series:actual.series}));fs.writeFileSync(resolve(output,'actual-wasm-trace.json.gz'),trace);
const proof={wasmSha256:digest(bytes),nativeCliSha256:digest(fs.readFileSync(cli)),scriptSha256:digest(fs.readFileSync(fileURLToPath(import.meta.url))),projectSha256:digest(project),requestSha256:digest(request),traceSha256:digest(trace),capabilities:JSON.parse(capabilities()),fullNativeTraceParity:true,samples:result.samples.length,explicitOutdoorFlowKgS:.2,explicitReliefFlowKgS:.2,recirculationFlowKgS:.8,supplyFlowKgS:1,combinedEnergyResidualJ:result.combinedEnergyBalanceResidualJ,unsupported};
fs.writeFileSync(resolve(output,'result.json'),JSON.stringify(proof,null,2)+'\n');console.log(JSON.stringify(proof,null,2));
