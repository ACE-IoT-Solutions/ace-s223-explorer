// Replay all archived real physical scenarios in actual WASM and compare full native traces.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createHash, webcrypto } from 'node:crypto';
import { gunzipSync } from 'node:zlib';
import init, { capabilities, generate_artifacts, simulate_project, evaluate_apar } from '../web/pkg/s223_wasm.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const selection=JSON.parse(fs.readFileSync(path.join(root,'verification/followups/physical-apar-evidence.json'),'utf8'));
const evidence = path.resolve(root,process.env.APAR_PHYSICAL_EVIDENCE ?? selection.directory);
const output = path.resolve(process.env.APAR_WASM_OUTPUT ?? path.join(root,'verification/followups/apar-physical-wasm'));
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
const reportBytes=fs.readFileSync(path.join(evidence,'report.json'));
if(!process.env.APAR_PHYSICAL_EVIDENCE&&digest(reportBytes)!==selection.reportSha256)throw new Error('Selected native physical report checksum mismatch');
const report=JSON.parse(reportBytes);
const expected=new Set(Array.from({length:28},(_,i)=>['healthy','fault'].map(state=>`${i+1}:${state}`)).flat());
const actual=new Set(report.cases.map(item=>`${item.rule}:${item.case}`));
if(report.cases.length!==56||actual.size!==expected.size||[...expected].some(key=>!actual.has(key)))throw new Error('Missing physical rule/state coverage');
const bytes=fs.readFileSync(path.join(root,'web/pkg/s223_wasm_bg.wasm'));
globalThis.crypto ??= webcrypto;
await init({module_or_path:bytes});
fs.mkdirSync(output,{recursive:true});
const identity={runtime:'Actual Node WebAssembly',wasmSha256:digest(bytes),nativeReportSha256:digest(reportBytes),capabilities:JSON.parse(capabilities())};
fs.writeFileSync(path.join(output,'provenance.json'),JSON.stringify(identity,null,2)+'\n');

function equivalent(expected,actual,location='trace') {
  if(typeof expected==='number'&&typeof actual==='number') {
    if(!Number.isFinite(expected)||!Number.isFinite(actual)||Math.abs(expected-actual)>1e-9+1e-10*Math.max(Math.abs(expected),Math.abs(actual)))throw new Error(`Numeric mismatch ${location}: ${expected} != ${actual}`);
  } else if(Array.isArray(expected)&&Array.isArray(actual)) {
    if(expected.length!==actual.length)throw new Error(`Array length mismatch ${location}`);
    expected.forEach((item,index)=>equivalent(item,actual[index],`${location}[${index}]`));
  } else if(expected&&actual&&typeof expected==='object'&&typeof actual==='object') {
    if(JSON.stringify(Object.keys(expected).sort())!==JSON.stringify(Object.keys(actual).sort()))throw new Error(`Key mismatch ${location}`);
    for(const key of Object.keys(expected))equivalent(expected[key],actual[key],`${location}.${key}`);
  } else if(expected!==actual)throw new Error(`Value mismatch ${location}: ${expected} != ${actual}`);
}
const artifacts=new Map();
const matrix=[];
for(const entry of report.cases) {
  const name=`rule-${String(entry.rule).padStart(2,'0')}-${entry.case}`;
  const projectBytes=fs.readFileSync(path.join(evidence,'projects',`${name}.json`));
  const archivedBytes=fs.readFileSync(path.join(evidence,entry.tracePath));
  if(digest(projectBytes)!==entry.sourceProjectSha256||digest(archivedBytes)!==entry.traceSha256)throw new Error(`Archived evidence changed: ${name}`);
  const native=JSON.parse(gunzipSync(archivedBytes));
  let generated=artifacts.get(entry.sourceProjectSha256);
  if(!generated) {
    generated=JSON.parse(generate_artifacts(projectBytes.toString()));
    if(generated.semanticConformance!=='official-shacl-conforms'||generated.semantic.issues.length)throw new Error(`WASM graph is nonconforming: ${name}`);
    artifacts.set(entry.sourceProjectSha256,generated);
  }
  const instances=generated.fdd?.aparInstances;
  equivalent(native.instances,instances,'instances');
  const simulated=JSON.parse(simulate_project(projectBytes.toString(),JSON.stringify(native.request)));
  if(!simulated.result||simulated.diagnostics.some(item=>item.severity==='error')) {
    fs.writeFileSync(path.join(output,`${name}-failure.json`),JSON.stringify(simulated));
    throw new Error(`WASM physical simulation failed: ${name}`);
  }
  try { equivalent(native.trace,simulated.result); }
  catch(error) { fs.writeFileSync(path.join(output,`${name}-failure.json`),JSON.stringify(simulated));throw error; }
  if(Math.abs(simulated.result.combinedEnergyBalanceResidualJ)>=1e-3)throw new Error(`Conservation failed: ${name}`);
  for(const property of Object.values(instances[0].bindings)) {
    const series=simulated.series.find(series=>series.propertyId===property);
    if(!series||series.samples.length!==simulated.result.samples.length)throw new Error(`Missing exact RDF-bound trace ${name}: ${property}`);
  }
  const evaluation=JSON.parse(evaluate_apar(JSON.stringify(instances),JSON.stringify(simulated.series),JSON.stringify(native.parameters)));
  equivalent(native.evaluation,evaluation,'APAR');
  const selected=evaluation.results.find(result=>result.ruleNumber===entry.rule);
  if(selected?.state!==entry.case||selected.applicability!=='applicable')throw new Error(`Wrong physical rule outcome: ${name}`);
  matrix.push({rule:entry.rule,case:entry.case,sourceProjectSha256:entry.sourceProjectSha256,nativeTraceSha256:entry.traceSha256,wasmTraceSha256:digest(JSON.stringify(simulated.result)),samples:simulated.result.samples.length,fullTraceParity:true,all28OutcomesEquivalent:true,combinedEnergyBalanceResidualJ:simulated.result.combinedEnergyBalanceResidualJ});
  fs.writeFileSync(path.join(output,'matrix.json'),JSON.stringify({complete:matrix.length===56,...identity,cases:matrix},null,2)+'\n');
  console.log(`${name}: actual WASM/native full trace and all28 outcomes match`);
}
console.log(JSON.stringify({physicalCases:matrix.length,uniqueProjects:artifacts.size,all28HealthyAndFault:true,fullNativeTraceParity:true,wasmSha256:identity.wasmSha256}));
