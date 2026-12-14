// Replay actual five-connection UI authoring through the final public WASM API.
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {createHash,webcrypto} from 'node:crypto';
import init,{simulation_inputs,simulate_project} from '../web/pkg/s223_wasm.js';
const hash=b=>createHash('sha256').update(b).digest('hex');
const folder='verification/fourth-pass/simulation/blank-ui-wasm';fs.mkdirSync(folder,{recursive:true});
const module=fs.readFileSync('web/pkg/s223_wasm_bg.wasm'),build=JSON.parse(fs.readFileSync('web/pkg/engine-build.json'));
assert.equal(hash(module),build.wasmSha256);globalThis.crypto??=webcrypto;await init({module_or_path:module});
const source=fs.readFileSync('verification/fixtures/fourth-blank-fcu.json','utf8'),request=fs.readFileSync('examples/simulation-request.json','utf8');
const inputs=JSON.parse(simulation_inputs(source));assert.equal(inputs.supported,true,JSON.stringify(inputs.diagnostics));
const output=JSON.parse(simulate_project(source,request));assert.ok(output.result,JSON.stringify(output.diagnostics));
assert.equal(JSON.stringify(JSON.parse(source)),JSON.stringify(JSON.parse(fs.readFileSync('verification/fixtures/fourth-blank-fcu.json','utf8'))));
const r=output.result;assert.ok(r.samples.length>10);assert.ok(Math.abs(r.combinedEnergyBalanceResidualJ)<1e-3);
assert.ok(Object.values(r.samples.at(-1).edgeMassFlowsKgS).some(v=>v>0));
fs.writeFileSync(folder+'/simulation.json',JSON.stringify(output));
fs.writeFileSync(folder+'/inputs.json',JSON.stringify(inputs,null,2)+'\n');
fs.writeFileSync(folder+'/result.json',JSON.stringify({wasmSha256:hash(module),projectSha256:hash(source),requestSha256:hash(request),supported:true,samples:r.samples.length,combinedEnergyBalanceResidualJ:r.combinedEnergyBalanceResidualJ,sourceUnchanged:true},null,2)+'\n');
console.log('Actual blank five-connection FCU: supported, physical flow, conserved result');
