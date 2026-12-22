import {verificationFile} from './verification-output.mjs';
// Exercise generated Rust WASM, including diagnostics and native parity.
import fs from 'node:fs';
import { webcrypto, createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { performance } from 'node:perf_hooks';
import { gzipSync } from 'node:zlib';
import { dirname } from 'node:path';
import init, { compile_project, validate_project, validate_turtle, migrate_project, capabilities, generate_artifacts, evaluate_apar, simulate_project, import_turtle, equipment_catalog, control_catalog } from '../web/pkg/s223_wasm.js';
const rustc=execFileSync('rustup',['which','--toolchain','1.85.0','rustc'],{encoding:'utf8'}).trim();
const rustdoc=execFileSync('rustup',['which','--toolchain','1.85.0','rustdoc'],{encoding:'utf8'}).trim();
const nativeEnvironment={...process.env,RUSTC:rustc,RUSTDOC:rustdoc,PATH:`${dirname(rustc)}:${process.env.PATH}`};
const nativeCargo = (...args) => execFileSync('cargo', args, {encoding:'utf8',env:nativeEnvironment,maxBuffer:64*1024*1024});
const nativeCli = (command,...paths) => process.env.S223_NATIVE_CLI
  ? execFileSync(process.env.S223_NATIVE_CLI,[command,...paths],{encoding:'utf8',maxBuffer:64*1024*1024})
  : nativeCargo('run','--release','--locked','-q','-p','s223-cli','--',command,...paths);
if (!globalThis.crypto) globalThis.crypto = webcrypto;
const bytes = fs.readFileSync(new URL('../web/pkg/s223_wasm_bg.wasm', import.meta.url));
const start = performance.now();
await init({ module_or_path: bytes });
const initializeMs=performance.now()-start;
const fixturePath = new URL('../examples/single-duct-vav.json', import.meta.url);
const fixture = fs.readFileSync(fixturePath, 'utf8');
const compileStarted=performance.now();
const compiled = JSON.parse(compile_project(fixture));
const compileMs=performance.now()-compileStarted;
if (typeof compiled.turtle !== 'string') throw new Error(JSON.stringify(compiled));
const referenceReport=compiled.semantic;
for (const [field, name] of [['assertedTurtle', 'asserted'], ['inferredTurtle', 'inferred'], ['reportTurtle', 'report']]) {
  fs.writeFileSync(verificationFile(`release-reference-${name}.ttl`), referenceReport[field]);
}
const inferredLines=referenceReport?.inferredTurtle.trim().split('\n').filter(Boolean) ?? [];
if (!referenceReport?.complete || !referenceReport.applicable || !referenceReport.conforms || referenceReport.issues.length || inferredLines.length===0) throw new Error(`Reference semantic contract mismatch: ${JSON.stringify({conformance:compiled.semanticConformance,complete:referenceReport?.complete,applicable:referenceReport?.applicable,conforms:referenceReport?.conforms,issues:referenceReport?.issues?.length,inferred:inferredLines.length})}`);
const validateStarted=performance.now();
const validatedTurtle=JSON.parse(validate_turtle(referenceReport.assertedTurtle));
const validateMs=performance.now()-validateStarted;
if (!validatedTurtle.semantic?.conforms || !validatedTurtle.semantic.complete || !validatedTurtle.semantic.applicable || validatedTurtle.semantic.issues.length || !validatedTurtle.semantic.inferredTurtle.trim()) throw new Error('Read-only Turtle validation diverged from project validation');
// Check the unchanged latency bound after all functional parity assertions.
const native = nativeCli('compile-project', fixturePath.pathname);
// Turtle order is dataset order; compare parsed nonempty lines to avoid serialization whitespace.
const lines = text => text.trim().split('\n').map(line => line.trim()).sort().join('\n');
if (lines(native) !== lines(compiled.turtle)) throw new Error('Native/WASM RDF output differs');
const bad = JSON.parse(validate_project('{'));
if (bad[0]?.code !== 'InvalidJson') throw new Error('Invalid JSON diagnostic missing');
const project = JSON.parse(fixture);
project.connections[0].from.equipment = 'missing';
const invalid = JSON.parse(compile_project(JSON.stringify(project)));
if (invalid.turtle !== null || !invalid.diagnostics.some(item=>item.code==='MissingEndpoint')) throw new Error('Invalid project emitted a graph');
const migrated = JSON.parse(migrate_project(fixture));
if (migrated.document?.schema !== 'pid-project-v1' || migrated.diagnostics.length) throw new Error('Migration envelope invalid');
const imported=JSON.parse(import_turtle(compiled.dataset));
if (typeof compiled.dataset !== 'string' || !imported.project || !imported.semantic?.complete || imported.diagnostics.some(item=>item.severity==='error')) throw new Error('Lossless editable TriG dataset import failed');
const rawImport=JSON.parse(import_turtle('<urn:custom:node> <urn:custom:property> 1 .'));
if (rawImport.project!==null || !rawImport.turtle?.includes('urn:custom:property')) throw new Error('Arbitrary RDF was lost on import');
const typedInput='<urn:x:integer> <urn:x:p> "01"^^<http://www.w3.org/2001/XMLSchema#integer> .\n<urn:x:integer> <urn:x:p> "1"^^<http://www.w3.org/2001/XMLSchema#integer> .\n<urn:x:decimal> <urn:x:p> "001.50"^^<http://www.w3.org/2001/XMLSchema#decimal> .';
const typedImport=JSON.parse(import_turtle(typedInput));
if (typedImport.project!==null) throw new Error('Arbitrary typed RDF became editable');
const typedObjects=typedImport.turtle.trim().split('\n').filter(line=>line.includes('<urn:x:p>')).map(line=>line.slice(line.indexOf('<urn:x:p>')+'<urn:x:p>'.length).trim().replace(/\s+\.$/,'')).flatMap(objects=>objects.split(/\s*,\s*/));
const lexical=value=>value.match(/^"((?:\\.|[^"\\])*)"/)?.[1] ?? value.match(/^([+-]?[0-9]+(?:\.[0-9]+)?)/)?.[1];
if (typedObjects.length!==3 || JSON.stringify(typedObjects.map(lexical).sort())!==JSON.stringify(['001.50','01','1'])) throw new Error(`RDF import changed numeric literal lexical forms: ${JSON.stringify(typedObjects)}`);
const catalog=JSON.parse(equipment_catalog());
if (!catalog.some(entry=>entry.id==='junction') || !catalog.some(entry=>entry.id==='zone-air-space')) throw new Error('Rust catalog missing implemented Connectables');
const generationStarted=performance.now();
const artifacts=JSON.parse(generate_artifacts(fixture));
const generationMs=performance.now()-generationStarted;
if (!artifacts.scene?.lines.length || !artifacts.svg?.includes('<svg') || !artifacts.cdl?.cxfJson || !artifacts.cdl?.modelica || !artifacts.cdl?.bindings.length) throw new Error(JSON.stringify(artifacts));
if (artifacts.fdd?.rules?.length !== 0) throw new Error('Production artifacts unexpectedly contain retired instructional threshold rules');
const instances=artifacts.fdd?.aparInstances;
if (!instances?.length) throw new Error('Graph-bound APAR instances missing');
const noData=JSON.parse(evaluate_apar(JSON.stringify(instances),'[]','{}'));
if (noData.results.length!==28*instances.length || noData.results.some(result=>result.state!=='unknown')) throw new Error('APAR missing data falsely evaluated');
const request=fs.readFileSync(new URL('../examples/simulation-request.json', import.meta.url),'utf8');
const simulationStarted=performance.now();
const simulation=JSON.parse(simulate_project(fixture,request));
const simulationMs=performance.now()-simulationStarted;
if (!simulation.result?.samples.length || Math.abs(simulation.result.energyBalanceResidualJ)>1e-4) throw new Error(JSON.stringify(simulation));
for (const field of ['waterEnergyBalanceResidualJ','combinedEnergyBalanceResidualJ']) if (!Number.isFinite(simulation.result[field]) || Math.abs(simulation.result[field])>1e-4) throw new Error(`Invalid ${field}: ${simulation.result[field]}`);
for (const field of ['mixerMassResidualKg','zoneMassResidualKg','mixerEnthalpyResidualJ']) if (Math.abs(simulation.result.boundaryFlows[field])>1e-4) throw new Error(`Boundary conservation failed: ${field}`);
const catalogControl=JSON.parse(control_catalog()).find(entry=>entry.classIri===JSON.parse(fixture).functionBlocks[0].classIri);
if (!catalogControl?.ports.some(port=>port.direction==='output')) throw new Error('Authored standard control class is absent from the published native catalog');
const boundProperties=new Set(instances.flatMap(instance=>Object.values(instance.bindings)));
if (!simulation.series?.length || !simulation.series.some(series=>boundProperties.has(series.propertyId))) throw new Error('Simulation is not bound to exact APAR Property resources');
const evaluatedTrace=JSON.parse(evaluate_apar(JSON.stringify(instances),JSON.stringify(simulation.series),'{}'));
if(evaluatedTrace.results.length!==28*instances.length) throw new Error('Native APAR did not return all sourced rules');
const nativeArtifacts=JSON.parse(nativeCli('generate-project',fixturePath.pathname));
const canonicalGraph = turtle => {
  const lines=turtle.trim().split('\n').filter(Boolean);
  const labels=[...new Set(turtle.match(/_:[A-Za-z0-9_-]+/g) ?? [])];
  if (labels.length>8) throw new Error(`Graph comparison has ${labels.length} blank nodes; extend isomorphism canonicalizer`);
  let best;
  const permute=(items,index=0)=>{
    if(index===items.length){const replacements=new Map(items.map((label,i)=>[label,`_:b${i}`]));const candidate=lines.map(line=>line.replace(/_:[A-Za-z0-9_-]+/g,label=>replacements.get(label))).sort().join('\n');if(best===undefined||candidate<best)best=candidate;return;}
    for(let i=index;i<items.length;i++){[items[index],items[i]]=[items[i],items[index]];permute(items,index+1);[items[index],items[i]]=[items[i],items[index]];}
  };
  permute([...labels]);return best ?? lines.sort().join('\n');
};
for (const graph of ['assertedTurtle','inferredTurtle','modelTurtle','reportTurtle']) if (canonicalGraph(nativeArtifacts.semantic[graph])!==canonicalGraph(artifacts.semantic[graph])) throw new Error(`Native/WASM semantic ${graph} differs`);
for (const field of ['brick','scene','svg','fdd','cdl']) if (JSON.stringify(nativeArtifacts[field])!==JSON.stringify(artifacts[field])) throw new Error(`Native/WASM ${field} artifact differs`);
const nativeSimulation=JSON.parse(nativeCli('simulate-project',fixturePath.pathname,new URL('../examples/simulation-request.json',import.meta.url).pathname));
// Subtracting large integrated energy terms can leave platform-specific ULP
// cancellation residues. Keep their parity tolerance at 1 microjoule, below
// the independent 1e-4 J conservation bounds checked above; all other numeric
// fields retain the original strict comparator.
const energyCancellationFields=new Set(['energyBalanceResidualJ','waterEnergyBalanceResidualJ','combinedEnergyBalanceResidualJ','energyResidualJ','mixerEnthalpyResidualJ']);
function compareValues(expected,actual,path='simulation') {
  if(typeof expected==='number' && typeof actual==='number') {
    const tolerance=energyCancellationFields.has(path.split('.').at(-1))?1e-6:1e-9+1e-10*Math.max(Math.abs(expected),Math.abs(actual));
    if(!Number.isFinite(expected)||!Number.isFinite(actual)||Math.abs(expected-actual)>tolerance) throw new Error(`Native/WASM numeric mismatch at ${path}: ${expected} != ${actual}`);
  } else if(Array.isArray(expected)&&Array.isArray(actual)) {
    if(expected.length!==actual.length)throw new Error(`Native/WASM array size differs at ${path}`);
    expected.forEach((value,index)=>compareValues(value,actual[index],`${path}[${index}]`));
  } else if(expected&&actual&&typeof expected==='object'&&typeof actual==='object') {
    if(JSON.stringify(Object.keys(expected).sort())!==JSON.stringify(Object.keys(actual).sort()))throw new Error(`Native/WASM keys differ at ${path}`);
    for(const key of Object.keys(expected))compareValues(expected[key],actual[key],`${path}.${key}`);
  } else if(expected!==actual)throw new Error(`Native/WASM value differs at ${path}`);
}
compareValues(nativeSimulation.result,simulation.result);
compareValues(nativeSimulation.series,simulation.series,'series');
for(const field of ['assertedTurtle','inferredTurtle','modelTurtle','reportTurtle'])if(canonicalGraph(validatedTurtle.semantic[field])!==canonicalGraph(referenceReport[field]))throw new Error(`Project/read-only semantic ${field} differs`);
const gzipBytes=gzipSync(bytes).length;
if (gzipBytes>=10*1024*1024) throw new Error(`Compressed WASM exceeds 10 MiB: ${gzipBytes}`);
const result = { runtime:'Node WebAssembly', wasmSha256:createHash('sha256').update(bytes).digest('hex'), projectSha256:createHash('sha256').update(fixture).digest('hex'), requestSha256:createHash('sha256').update(request).digest('hex'), initializeMs:Math.round(initializeMs), compileMs:Math.round(compileMs), validateTurtleMs:Math.round(validateMs), generationMs:Math.round(generationMs), simulationMs:Math.round(simulationMs), bytes:bytes.length, gzipBytes, elapsedMs:Math.round(performance.now()-start), turtleBytes:compiled.turtle.length, semantic:{conforms:referenceReport.conforms,complete:referenceReport.complete,applicable:referenceReport.applicable,issues:referenceReport.issues.length,inferredTriples:inferredLines.length}, nativeParity:true, fullSimulationTraceParity:true, editableDatasetRoundTrip:true, aparResults:evaluatedTrace.results.length, invalidInputGuard:true, generatedArtifacts:true, closedLoopSimulation:true, simulationSamples:simulation.result.samples.length, energyBalanceResidualJ:simulation.result.energyBalanceResidualJ, waterEnergyBalanceResidualJ:simulation.result.waterEnergyBalanceResidualJ, combinedEnergyBalanceResidualJ:simulation.result.combinedEnergyBalanceResidualJ, mixedAirC:simulation.result.mixedAirC, actuatedValveId:simulation.result.actuatedValveId, capabilities:JSON.parse(capabilities()) };
console.log(JSON.stringify(result,null,2));

if (compileMs>=2000 || validateMs>=2000) throw new Error(`Reference validation exceeded 2s (cold compile ${Math.round(compileMs)}ms, warm Turtle ${Math.round(validateMs)}ms)`);
