// Exercise the actual branched Rust model and compare every physical trace to native.
import fs from 'node:fs';
import { dirname } from 'node:path';
import { createHash, webcrypto } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import init, { compile_project, simulate_project, generate_artifacts } from '../web/pkg/s223_wasm.js';

globalThis.crypto ??= webcrypto;
const read = path => fs.readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');
const projectPath = new URL('../examples/branched-air-water.json', import.meta.url).pathname;
const requestPath = new URL('../examples/branched-simulation-request.json', import.meta.url).pathname;
const projectText = read('examples/branched-air-water.json');
const requestText = read('examples/branched-simulation-request.json');
const project = JSON.parse(projectText);
const request = JSON.parse(requestText);
// Public RDF APIs preserve source IRIs rather than internal editor short IDs.
const entity = id => `urn:pid:${project.project.id}:entity:${id}`;
const airNode = id => `air:${entity(id)}`;
const bytes = fs.readFileSync(new URL('../web/pkg/s223_wasm_bg.wasm', import.meta.url));
await init({ module_or_path: bytes });
const compiled = JSON.parse(compile_project(projectText));
if (!compiled.semantic?.conforms || !compiled.semantic.complete || !compiled.semantic.applicable || compiled.semantic.issues.length) throw new Error(JSON.stringify(compiled.diagnostics));
const inferred = compiled.semantic.inferredTurtle.trim().split('\n').filter(Boolean).length;
if (inferred === 0) throw new Error(`Unexpected branched closure: ${inferred}`);
fs.writeFileSync(new URL('../verification/a9-branched-asserted.ttl', import.meta.url), compiled.semantic.assertedTurtle);
fs.writeFileSync(new URL('../verification/a9-branched-inferred.ttl', import.meta.url), compiled.semantic.inferredTurtle);
fs.writeFileSync(new URL('../verification/a9-branched-report.ttl', import.meta.url), compiled.semantic.reportTurtle);
const envelope = JSON.parse(simulate_project(projectText, requestText));
if (!envelope.result || envelope.diagnostics.some(item => item.severity === 'error')) throw new Error(JSON.stringify(envelope.diagnostics));
const result = envelope.result;
if (result.samples.length !== request.durationSeconds / request.timestepSeconds + 1 || result.samples[0].timeSeconds !== 0 || result.samples.at(-1).timeSeconds !== request.durationSeconds) throw new Error('Physical trace timing is incomplete');

function near(actual, expected, label, tolerance = 1e-7) {
  if (!Number.isFinite(actual) || !Number.isFinite(expected) || Math.abs(actual - expected) > tolerance) throw new Error(`${label}: ${actual} != ${expected}`);
}
function ledgers(value) {
  for (const key of ['energyBalanceResidualJ', 'waterEnergyBalanceResidualJ', 'combinedEnergyBalanceResidualJ']) near(value[key], 0, key, 1e-4);
  for (const node of value.nodeBalances) {
    near(node.massResidualKg, 0, `${node.nodeId} mass`);
    near(node.energyResidualJ, 0, `${node.nodeId} energy`, 1e-4);
    near(node.storageChangeJ - node.netAdvectionJ - node.couplingHeatJ - node.boundaryEnergyJ, node.energyResidualJ, `${node.nodeId} independent ledger`, 1e-4);
  }
}
ledgers(result);
// One1kg/s aggregate supply divides equally across the two actual fan/coil paths.
for (const sample of result.samples) {
  near(sample.edgeMassFlowsKgS[entity('air-to-coil-a')], 0.5, 'branchA rated throughflow');
  near(sample.edgeMassFlowsKgS[entity('air-to-coil-b')], 0.5, 'branchB rated throughflow');
  near(sample.edgeMassFlowsKgS[entity('fan-a-to-merge')] + sample.edgeMassFlowsKgS[entity('fan-b-to-merge')], 1, 'aggregate merged supply');
}
const functions = project.functionBlocks;
if (functions.length !== 2) throw new Error('The demo must run two actual controller instances');
for (const fn of functions) {
  const measured = fn.bindings.find(binding => binding.port === 'u_m').property;
  const output = fn.bindings.find(binding => binding.port === 'y').property;
  const owner = project.properties.find(property => property.id === measured).owner;
  const thermalNode = { 'supply-temp': 'fan', 'branch-2-temp': 'fan-2' }[measured];
  if (!thermalNode || owner !== `${thermalNode}:air-out`) throw new Error(`Expected actual distinct fan outlet measurement CP: ${measured} -> ${owner}`);
  const series = envelope.series.find(series => series.propertyId === entity(measured));
  if (!series || series.samples.length !== result.samples.length) throw new Error(`Missing actual property series: ${measured}`);
  result.samples.forEach((sample, index) => {
    near(sample.propertyValues[entity(measured)], sample.nodeTemperaturesC[airNode(thermalNode)], `${fn.id} physical measurement`);
    near(sample.propertyValues[entity(output)], sample.controllerCommands[entity(fn.id)], `${fn.id} output binding`);
    near(series.samples[index].value, sample.propertyValues[entity(measured)], `${fn.id} plotted data`);
    near(sample.nodeTemperaturesC[airNode('zone-air-space')], request.returnAirC, 'prescribed zone');
  });
}
if (!result.samples.some(sample => Math.abs(sample.controllerCommands[entity(functions[0].id)] - sample.controllerCommands[entity(functions[1].id)]) > 1e-5)) throw new Error('Independent controllers did not produce distinct commands');
const pump = result.boundaryExchanges.find(boundary => boundary.boundaryId === entity('chw-pump'));
if (!pump || pump.massInKg <= 0) throw new Error('Missing actual pump circulation boundary');
near(pump.massInKg, pump.massOutKg, 'pump circulation balance');
near(pump.massOutKg, result.totalWaterMassCirculatedKg, 'integrated pump flow');
const changedRequest = JSON.parse(requestText);
changedRequest.network.nodeVolumesM3['air:coil-2'] *= 2;
const changed = JSON.parse(simulate_project(projectText, JSON.stringify(changedRequest)));
if (!changed.result) throw new Error(JSON.stringify(changed.diagnostics));
ledgers(changed.result);
if (!changed.result.samples.some((sample, index) => Math.abs(sample.nodeTemperaturesC[airNode('coil-2')] - result.samples[index].nodeTemperaturesC[airNode('coil-2')]) > 1e-5)) throw new Error('Local volume edit did not change branch dynamics');

const rustc = execFileSync('rustup', ['which', '--toolchain', '1.85.0', 'rustc'], { encoding: 'utf8' }).trim();
const rustdoc = execFileSync('rustup', ['which', '--toolchain', '1.85.0', 'rustdoc'], { encoding: 'utf8' }).trim();
const native = JSON.parse(process.env.S223_NATIVE_CLI
  ? execFileSync(process.env.S223_NATIVE_CLI,['simulate-project',projectPath,requestPath],{encoding:'utf8',maxBuffer:64*1024*1024})
  : execFileSync('cargo', ['run', '--release', '--locked', '-q', '-p', 's223-cli', '--', 'simulate-project', projectPath, requestPath], { encoding: 'utf8',maxBuffer:64*1024*1024, env: { ...process.env, RUSTC: rustc, RUSTDOC: rustdoc, PATH: `${dirname(rustc)}:${process.env.PATH}` } }));
if (!native.result || native.result.samples.length !== result.samples.length) throw new Error('Native branched run failed');
for (let i = 0; i < result.samples.length; i++) {
  for (const field of ['propertyValues', 'nodeTemperaturesC', 'edgeMassFlowsKgS', 'controllerCommands']) {
    const actual = result.samples[i][field];
    const expected = native.result.samples[i][field];
    if (Object.keys(actual).sort().join('|') !== Object.keys(expected).sort().join('|')) throw new Error(`Native/WASM ${field} identities differ`);
    for (const [id, value] of Object.entries(actual)) near(value, expected[id], `native/WASM ${field}.${id}`);
  }
}
const artifacts = JSON.parse(generate_artifacts(projectText));
if (!artifacts.cdl?.modelica || !artifacts.cdl?.cxfJson || new Set(artifacts.cdl.bindings.map(binding => binding.functionId)).size !== 2) throw new Error('Branched control artifacts are incomplete');
console.log(JSON.stringify({ runtime: 'Actual Rust1.85 native + WASM branched network', wasmSha256: createHash('sha256').update(bytes).digest('hex'), projectSha256: createHash('sha256').update(projectText).digest('hex'), requestSha256: createHash('sha256').update(requestText).digest('hex'), inferredTriples: inferred, findings: compiled.semantic.issues.length, controllerCount: functions.length, propertySeries: envelope.series.length, samples: result.samples.length, nodeBalances: result.nodeBalances.length, boundaryExchanges: result.boundaryExchanges.length, nativeParity: true, volumeMutation: true, combinedEnergyResidualJ: result.combinedEnergyBalanceResidualJ }, null, 2));
