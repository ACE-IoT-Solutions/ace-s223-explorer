#!/usr/bin/env node
// Exercise clipboard copy/paste through the immutable browser WASM module.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import init, { capabilities, editor_copy, editor_operation } from '../web/pkg/s223_wasm.js';

const root = resolve(new URL('..', import.meta.url).pathname);
const wasmPath = resolve(root, 'web/pkg/s223_wasm_bg.wasm');
const wasm = readFileSync(wasmPath);
const wasmSha256 = createHash('sha256').update(wasm).digest('hex');
const scriptSha256 = createHash('sha256').update(readFileSync(new URL(import.meta.url))).digest('hex');
const engineBuild = JSON.parse(readFileSync(resolve(root, 'web/pkg/engine-build.json'), 'utf8'));
const engineProtocol = JSON.parse(readFileSync(resolve(root, 'contracts/engine-protocol.json'), 'utf8'));
assert.equal(wasmSha256, engineBuild.wasmSha256, 'actual module does not match engine-build.json');
assert.equal(wasm.byteLength, engineBuild.bytes, 'actual module size does not match engine-build.json');
await init({ module_or_path: wasm });
const moduleCapabilities = JSON.parse(capabilities());
for (const key of ['schema', 'workerProtocolRevision', 'projectContractFingerprint']) {
  assert.equal(moduleCapabilities[key], engineProtocol[key], `WASM capability ${key} does not match engine protocol`);
}
assert.equal(typeof editor_copy, 'function');
assert.equal(typeof editor_operation, 'function');

const readProject = (name) => JSON.parse(readFileSync(resolve(root, `examples/${name}.json`), 'utf8'));
const target = (kind, id) => ({ kind, id, owner: null });
const copy = (document, targets) => JSON.parse(editor_copy(JSON.stringify(document), JSON.stringify(targets)));
const paste = (document, clipboard, projectId = document.project.id) => {
  const destination = structuredClone(document);
  destination.project.id = projectId;
  const result = JSON.parse(editor_operation(JSON.stringify({
    document: destination,
    operation: { op: 'paste', clipboard, point: { x: 1800, y: 1100 }, snap: false },
  }), 'null'));
  const first = destination.equipment[0];
  const canonicalDestination = JSON.parse(editor_operation(JSON.stringify({
    document: destination,
    operation: { op: 'set', target: target('equipment', first.id), field: 'name', value: first.name },
  }), 'null')).document;
  return { destination: canonicalDestination, result };
};
const requireClipboard = (response) => {
  assert.ok(response.clipboard, JSON.stringify(response.diagnostics));
  assert.deepEqual(response.diagnostics, []);
  return response.clipboard;
};

const cases = [];
const source = readProject('branched-air-water');
source.equipment.find((entry) => entry.id === 'ahu').name = 'AHU text: fan:air-out supply-temp';
const ahuClipboard = requireClipboard(copy(source, [target('equipment', 'ahu')]));
const ahuCopy = paste(source, ahuClipboard);
assert.equal(ahuCopy.result.applied, true, JSON.stringify(ahuCopy.result.diagnostics));
assert.equal(ahuCopy.result.createdTargets.length, ahuClipboard.roots.length);
assert.deepEqual(ahuCopy.result.createdTargets.map((entry) => entry.kind), ahuClipboard.roots.map((entry) => entry.kind));
assert.ok(ahuCopy.result.createdTargets.every((entry) => entry.id !== 'ahu'));
const copiedAhuId = ahuCopy.result.createdTargets.find((entry) => entry.kind === 'equipment')?.id;
assert.ok(copiedAhuId, 'paste did not return the remapped equipment root');
const sourceEquipmentIds = new Set(source.equipment.map((entry) => entry.id));
const copiedEquipment = ahuCopy.result.document.equipment.filter((entry) => !sourceEquipmentIds.has(entry.id));
assert.equal(copiedEquipment.length, ahuClipboard.document.equipment.length);
assert.equal(ahuCopy.result.document.equipment.find((entry) => entry.id === copiedAhuId).name,
  'AHU text: fan:air-out supply-temp', 'copy rewrote an arbitrary authored label');
const sourceConnectionIds = new Set(source.connections.map((entry) => entry.id));
const copiedConnections = ahuCopy.result.document.connections.filter((entry) => !sourceConnectionIds.has(entry.id));
assert.equal(copiedConnections.length, ahuClipboard.document.connections.length);
const copiedEquipmentIds = new Set(copiedEquipment.map((entry) => entry.id));
const copiedSensor = ahuCopy.result.document.sensors.find((entry) => copiedEquipmentIds.has(entry.equipment));
assert.ok(copiedSensor, 'compound copy lost the contextual Sensor descriptor');
assert.notEqual(copiedSensor.property, 'supply-temp');
assert.equal(copiedSensor.observes, copiedSensor.property, 'Sensor observation alias was not remapped together');
assert.ok(copiedSensor.observationLocation?.includes(':'), 'exact observation location was lost');
assert.ok(copiedEquipmentIds.has(copiedSensor.equipment));
assert.ok(copiedEquipmentIds.has(copiedSensor.observationLocation.split(':')[0]),
  'observation CP did not follow its copied equipment owner');
const copiedMeasurement = ahuCopy.result.document.properties.find((entry) => entry.id === copiedSensor.property);
assert.ok(copiedMeasurement, 'Sensor output Property was not copied');
assert.ok(copiedEquipmentIds.has(copiedMeasurement.owner.split(':')[0]),
  'Sensor Property owner did not follow its copied connection point');
const sourcePropertyIds = new Set(source.properties.map((entry) => entry.id));
assert.equal(ahuCopy.result.document.properties.filter((entry) => !sourcePropertyIds.has(entry.id)).length,
  ahuClipboard.document.properties.length);
const repeatedAhuPaste = paste(ahuCopy.result.document, ahuClipboard);
assert.equal(repeatedAhuPaste.result.applied, true, JSON.stringify(repeatedAhuPaste.result.diagnostics));
for (const collection of ['equipment', 'connections', 'properties', 'sensors']) {
  const ids = repeatedAhuPaste.result.document[collection].map((entry) => entry.id);
  assert.equal(new Set(ids).size, ids.length, `repeat paste produced colliding ${collection} IDs`);
}
assert.ok(repeatedAhuPaste.result.createdTargets.every((entry) =>
  !ahuCopy.result.createdTargets.some((prior) => prior.kind === entry.kind && prior.id === entry.id)));
cases.push('compound equipment/Sensor/Property aliases, exact observation location, returned roots, repeat ID collision');

const distinctAliasSource = readProject('branched-air-water');
const observed = distinctAliasSource.properties.find((entry) => entry.id === 'supply-temp');
const reading = structuredClone(observed);
reading.id = 'sat-reading';
reading.owner = 'sensor';
reading.unit = 'http://qudt.org/vocab/unit/K';
reading.value = null;
delete reading.setpoint;
delete reading.deadband;
distinctAliasSource.properties.push(reading);
distinctAliasSource.sensors[0].property = reading.id;
const distinctAliasClipboard = requireClipboard(copy(distinctAliasSource, [target('equipment', 'ahu')]));
const distinctAliasPaste = paste(distinctAliasSource, distinctAliasClipboard);
assert.equal(distinctAliasPaste.result.applied, true, JSON.stringify(distinctAliasPaste.result.diagnostics));
const distinctEquipmentIds = new Set(distinctAliasPaste.result.document.equipment
  .filter((entry) => !distinctAliasSource.equipment.some((original) => original.id === entry.id))
  .map((entry) => entry.id));
const distinctSensor = distinctAliasPaste.result.document.sensors.find((entry) => distinctEquipmentIds.has(entry.equipment));
assert.ok(distinctSensor);
assert.notEqual(distinctSensor.observes, distinctSensor.property, 'distinct reading and observed IDs were collapsed');
assert.notEqual(distinctSensor.observes, 'supply-temp');
assert.notEqual(distinctSensor.property, 'sat-reading');
assert.ok(distinctAliasPaste.result.document.properties.some((entry) => entry.id === distinctSensor.observes));
assert.ok(distinctAliasPaste.result.document.properties.some((entry) => entry.id === distinctSensor.property));
cases.push('distinct observed/readout Property identities remap independently and remain linked');

const crossSensorClipboard = requireClipboard(copy(source, [target('equipment', 'sensor')]));
const crossSensor = paste(source, crossSensorClipboard, `${source.project.id}-other`);
assert.equal(crossSensor.result.applied, false, 'cross-project Sensor references were silently accepted');
assert.deepEqual(crossSensor.result.document, crossSensor.destination, 'rejected paste mutated destination');
assert.deepEqual(crossSensor.result.createdTargets, [], 'rejected paste returned created targets');
assert.ok(crossSensor.result.diagnostics.some((entry) => /CrossProject|ExternalReference/.test(entry.code)),
  JSON.stringify(crossSensor.result.diagnostics));
assert.ok(crossSensor.result.diagnostics.some((entry) => entry.severity === 'error'));
cases.push('cross-project unresolved Sensor references reject atomically');

const sequence = readProject('sequence-heating-cooling');
const sequenceTargets = sequence.functionBlocks.map((block) => target('control', block.id));
const controlsClipboard = requireClipboard(copy(sequence, sequenceTargets));
const fanoutSourceWires = controlsClipboard.document.functionWires.filter((wire) =>
  wire.from.functionId === 'half-deadband' && wire.from.port === 'y');
assert.equal(fanoutSourceWires.length, 2, 'copy did not preserve the shared-output fanout');
const controlDestination = structuredClone(sequence);
// Remove the existing producer graph so copied external output bindings do not
// collide with the graph being pasted. The equipment and bound Properties remain.
controlDestination.functionBlocks = [];
controlDestination.functionWires = [];
const controlsCopy = paste(controlDestination, controlsClipboard);
assert.equal(controlsCopy.result.applied, true, JSON.stringify(controlsCopy.result.diagnostics));
assert.equal(controlsCopy.result.createdTargets.length, sequence.functionBlocks.length);
const newControlIds = new Set(controlsCopy.result.createdTargets.map((entry) => entry.id));
assert.equal(newControlIds.size, sequence.functionBlocks.length);
assert.deepEqual([...newControlIds].sort(), controlsCopy.result.document.functionBlocks
  .filter((block) => !sequence.functionBlocks.some((original) => original.id === block.id))
  .map((block) => block.id).sort());
const pastedInternalFanout = controlsCopy.result.document.functionWires.filter((wire) =>
  newControlIds.has(wire.from.functionId) && wire.from.port === 'y' && newControlIds.has(wire.to.functionId));
assert.equal(pastedInternalFanout.length, controlsClipboard.document.functionWires.length,
  'paste lost or duplicated an internal FunctionWire');
const sharedSources = [...newControlIds].filter((id) => pastedInternalFanout.filter((wire) =>
  wire.from.functionId === id).length === 2);
assert.equal(sharedSources.length, 1, 'pasted shared output no longer fans out to both branches');
cases.push('control graph paste preserves shared FunctionWire fanout and every internal wire');

const proof = {
  wasmSha256,
  wasmBytes: wasm.byteLength,
  scriptSha256,
  moduleCapabilities: {
    schema: moduleCapabilities.schema,
    workerProtocolRevision: moduleCapabilities.workerProtocolRevision,
    projectContractFingerprint: moduleCapabilities.projectContractFingerprint,
  },
  modulePath: 'web/pkg/s223_wasm_bg.wasm',
  api: 'actual editor_copy + editor_operation(op=paste)',
  cases,
  outcomes: {
    compoundCopiedEquipment: ahuClipboard.document.equipment.length,
    compoundCopiedConnections: ahuClipboard.document.connections.length,
    compoundCopiedSensors: ahuClipboard.document.sensors.length,
    compoundCopiedProperties: ahuClipboard.document.properties.length,
    pastedControlRoots: controlsCopy.result.createdTargets.length,
    pastedInternalFunctionWires: pastedInternalFanout.length,
    rejectedCrossProjectDiagnostics: crossSensor.result.diagnostics.map((entry) => entry.code),
  },
};
const output = resolve(root, 'verification/followups/editor-clipboard-wasm-proof.json');
writeFileSync(output, `${JSON.stringify(proof, null, 2)}\n`);
console.log(JSON.stringify({ proof: output, ...proof }, null, 2));
