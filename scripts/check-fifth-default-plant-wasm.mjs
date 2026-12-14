// Compare the production WASM's full four-hour plant run to the native source-control witness.
import fs from 'node:fs';
import assert from 'node:assert/strict';
import {createHash,webcrypto} from 'node:crypto';
import {performance} from 'node:perf_hooks';
import init,{compile_project,simulate_from_graph,generate_workspace_layers,default_layer_context,evaluate_apar_from_graph} from '../web/pkg/s223_wasm.js';
if(!globalThis.crypto)globalThis.crypto=webcrypto;
const read=path=>fs.readFileSync(new URL(path,import.meta.url));
const output=process.argv[2]??'verification/fifth-pass/default-plant-wasm';fs.mkdirSync(output,{recursive:true});
const bytes=read('../web/pkg/s223_wasm_bg.wasm');await init({module_or_path:bytes});
const input=read('../examples/guideline36-two-zone.json').toString();
const request=read('../examples/guideline36-two-zone-plant-request.json').toString();
const referenceBytes=read('../verification/fifth-pass/learning/canonical-enriched-physical/healthy.json');
const reference=JSON.parse(referenceBytes).last;
const compiled=JSON.parse(compile_project(input));assert.equal(compiled.semantic.conforms,true);assert.ok(compiled.dataset);
const started=performance.now();const simulation=JSON.parse(simulate_from_graph(compiled.dataset,request));const simulationMs=performance.now()-started;
assert.ok(simulation.result,JSON.stringify(simulation.diagnostics));
assert.equal(simulation.diagnostics.filter(d=>d.severity==='error').length,0);
const last=simulation.result.samples.at(-1),iri=id=>`urn:pid:guideline36-two-zone:entity:${id}`;
const compared=[],tolerance=1e-5;
for(const [field,ids,qualifier] of [
 ['nodeTemperaturesC',['zone-1','zone-2','fan','vav-1-pump','vav-2-pump'],id=>`${id.includes('pump')?'water':'air'}:${id}`],
 ['propertyValues',['supply-temp','supply-temp-setpoint','duct-static-pressure','g36.ahu.supply-fan.ductStaticPressureSetpoint'],id=>id],
 ['actualDamperPositions',['vav-1-damper','vav-2-damper'],id=>id],
]){
 for(const id of ids){
  const sourceKey=field==='nodeTemperaturesC'?`${id.includes('pump')?'water':'air'}:${iri(id)}`:iri(id);
  const actual=last[field][sourceKey],expected=reference[field][qualifier(id)];
  assert.ok(Number.isFinite(actual),`${field} ${sourceKey} is absent/nonfinite`);
  assert.ok(Math.abs(actual-expected)<=tolerance,`${field} ${id}: ${actual} vs ${expected}`);
  compared.push({field,iri:sourceKey,actual,expected,absoluteError:Math.abs(actual-expected)});
 }
}
const pair=simulation.result.pairedTrends.find(p=>p.measuredProperty===iri('supply-temp'));
assert.ok(pair,'native hasSetpoint trend for the actual supply measurement');
assert.equal(pair.setpointProperty,iri('supply-temp-setpoint'));
assert.equal(pair.samples.length,simulation.result.samples.length);
assert.equal(pair.samples.at(-1).measured,last.propertyValues[iri('supply-temp')]);
assert.equal(pair.samples.at(-1).setpoint,last.propertyValues[iri('supply-temp-setpoint')]);
assert.equal(last.timeSeconds,JSON.parse(request).durationSeconds);
assert.ok(simulation.series.some(s=>s.propertyId===iri('supply-temp')&&s.samples.length>900));
assert.ok(simulation.result.propertyMetadata.every(p=>p.propertyId.startsWith('urn:pid:guideline36-two-zone:')));
const artifacts=JSON.parse(generate_workspace_layers(compiled.dataset,''));
const context=JSON.parse(default_layer_context(compiled.dataset,JSON.stringify(simulation.series)));
const apar=JSON.parse(evaluate_apar_from_graph(compiled.dataset,JSON.stringify(artifacts.fdd.aparInstances),JSON.stringify(simulation.series),JSON.stringify(context.aparParameters)));
const applicable=apar.results.filter(row=>row.applicability==='applicable');
assert.equal(applicable.length,9,'canonical default has real applicable APAR rules');
assert.ok(applicable.every(row=>row.state==='healthy'&&row.mode===4));
assert.ok(artifacts.fdd.aparInstances.every(instance=>instance.diagnostics.length===0));
const sha=value=>createHash('sha256').update(value).digest('hex');
const receipt={status:'pass',runtime:'actual production WebAssembly',wasmSha256:sha(bytes),modelSha256:sha(input),requestSha256:sha(request),referenceSha256:sha(referenceBytes),scriptSha256:sha(read('./check-fifth-default-plant-wasm.mjs')),durationSeconds:last.timeSeconds,sampleCount:simulation.result.samples.length,simulationMs,tolerance,compared,allMetadataUsesOriginalIRIs:true,canonicalApar:{applicableRules:applicable.map(row=>row.ruleNumber),allApplicableHealthy:true,mode:4},nativePairedTrend:{measuredProperty:pair.measuredProperty,setpointProperty:pair.setpointProperty,unit:pair.unit,sampleCount:pair.samples.length}};
fs.writeFileSync(`${output}/result.json`,JSON.stringify(receipt,null,2)+'\n');console.log(JSON.stringify(receipt,null,2));
