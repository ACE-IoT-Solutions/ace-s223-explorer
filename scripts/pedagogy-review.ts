import type {Lab,Lesson} from '../web/src/data/content';
import runningEvidence from '../web/src/data/layer-learning-evidence.json';
import {layerHref} from '../web/src/data/layer-learning';
const iri='urn:pid:guideline36-two-zone:entity:supply-temp';
const readers:Record<string,string>={
 'lesson-2':'Who reads this: HMI places equipment and sensor leaders from these interfaces; Brick derives flow paths; Analytics, Simulation and Control follow the same connected locations.',
 'lesson-3':'Who reads this: HMI and Brick group components using containment. Simulation follows the contained flow paths; Control uses served-zone relationships to bind the intended equipment.',
 'lesson-5':'Who reads this: HMI displays the observed Property, Analytics binds its evidence, Simulation supplies samples, Control reads or writes it, and Brick projects its Point under the same source identity.',
 'lesson-4':'Who reads this: all five uses depend on the checked model. A finding names the fact to repair before a consumer can use it; RDF is the model view for inspecting that fact.',
};
const conceptReaders:Record<string,string>={
 'lesson-2-interfaces':'Who reads this: HMI sensor leaders and Brick aggregate flow paths use mapsTo to follow contained interfaces to their assembly boundary.',
 'lesson-2-medium-paths':'Who reads this: Simulation uses the declared medium for its air or water balances; Brick and Analytics follow the directed flow paths.',
 'lesson-2-asserted-inferred':'Who reads this: the five uses reuse checked assertions and their inferred paths when finding equipment and observations.',
 'lesson-3-assemblies-systems':'Who reads this: HMI and Brick group contained components; Control follows the intended equipment and served relationships.',
 'lesson-3-roles-domains':'Who reads this: Analytics uses roles to distinguish supply and return measurements; Control uses served relationships to select the intended points.',
 'lesson-3-space-zone':'Who reads this: Control finds zone observations through served DomainSpaces; Simulation binds room states to those same space identities.',
 'lesson-5-property-kinds':'Who reads this: HMI and Brick retain the source Property identity; Simulation and Control interpret numeric values using quantity kind and unit.',
 'lesson-5-observation-location':'Who reads this: location-sensitive graphics, rule bindings and calculations use the exact interface where the Sensor observes its Property.',
 'lesson-5-actuation-references':'Who reads this: Control writes a command Property, Simulation applies it to the modeled device, and Analytics compares commands with measured evidence.',
 'lesson-4-authoring-workflow':'Who reads this: each generated use receives the compiled model rather than inferring connections from the editor drawing.',
 'lesson-4-shacl-reports':'Who reads this: each consumer checks its model prerequisites. Repair the named fact once, then compare the affected uses.',
 'lesson-4-model-exchange':'Who reads this: preserve identities and named context graphs so applications can retain their existing Property bindings after exchange.',
};
const takeaways:Record<string,string[]>={
 'lesson-1':['Use a stable identity instead of interpreting a point-name abbreviation.','Reuse one model for five uses.','Review supplied settings and enter only the extra values your task needs.'],
 'lesson-2':['Connect exact interfaces and declare their medium.','Map contained interfaces to assembly boundaries.','Follow the same paths in graphics, calculations and control bindings.'],
 'lesson-3':['Use contains for physical components and hasMember for logical membership.','Separate physical rooms, service DomainSpaces and Zones.','Follow served relationships to select the intended controller and observations.'],
 'lesson-4':['Read the finding and inspect its named resource.','Compare asserted facts with their inferred consequences.','Preserve identities and graph membership when exchanging the model.'],
 'lesson-5':['Keep the Property separate from its sensor, command and sample.','Name the observation location, quantity and unit.','Trace one Property into all five uses.'],
 'lesson-6':['Project Brick Points from the same source Properties.','Use optional presentation groups to organise the view.','Trace a projected relationship back to its S223 source.'],
 'lesson-7':['Generate the graphic from equipment and connections.','Keep value, timestamp and sample quality together.','A new label changes presentation while the source identity stays fixed.'],
 'lesson-8':['Bind evidence through topology and observation locations.','Predict which prerequisite or time window changes the result.','Distinguish healthy, fault, unknown and not applicable.'],
 'lesson-10':['Declare physical inputs separately from equipment identities.','Change one assumption and compare sampled responses.','Check the physical model limits on the Validation page.'],
 'lesson-9':['Recognise equipment and bind existing model points.','Review design settings before generating a sequence.','Compare a model-relationship edit with an algorithm-setting edit.'],
};
function learnerCopy(text:string){return text
 .replace('The small authored example has a prescribed return-air boundary; the two-zone example additionally has separate room observations on its DomainSpaces.','The running two-zone system also has separate room observations on its DomainSpaces.')
 .replace(/instrumented AHU’s air path/g,'two-zone system’s air path')
 .replace(/urn:pid:apar-instrumented-ahu:/g,'urn:pid:guideline36-two-zone:')
 .replace(/small authored AHU|running instrumented AHU|instrumented AHU throughout this course/gi,'running two-zone system')
 .replace(/the recognised two-zone example has different counts\.?/g,'')
 .replace(/Agent source review is recorded separately from the outstanding human comparison with the published Addendum\./g,'See Validation for the checked scope and remaining source-review limits.')
 .replace(/These two projections are portal policy/g,'These two projections organise the same source relationships')
 .replace(/Cargo\.lock/g,'the selected source edition')
 .replace(/inspect its provenance resource above for commit and checksum\. Its filename does not establish Guideline 36 conformance of this portal\./g,'follow its source link to the published example. Check Validation for the sequences this portal executes.')
 .replace(/publication is separate from complete portal execution\/translation acceptance/g,'check the selected sequence’s execution scope in Validation')
 .replace(/\bpinned\b/gi,'reference');}
export function pedagogyLessons(lessons:Lesson[]):Lesson[]{return lessons.map(lesson=>{
 const sections=lesson.sections.map(section=>{
  const deeper=section.body.filter(p=>/EquipmentShape|SensorShape|HeatTransferRoleShape|isDeltaQuantity/.test(p));
  let body=section.body.filter(p=>!deeper.includes(p)&&!p.startsWith('Two named examples support the course.')).map(learnerCopy);
  if(section.id==='lesson-1-standard-status'){
   const problem=body.find(p=>p.startsWith('Start with a familiar BAS point name'));
   const standard=body.find(p=>p.startsWith('ASHRAE develops standards'));
   const goal=body.find(p=>p.startsWith('Build one S223 model'));
   body=[problem!,standard!,goal!,`Follow the two-zone system throughout the course. Its Supply air temperature Property is ${iri}. Each workspace link selects that same identity.`];
  }
  if(section.id==='lesson-9-functions-blocks'||section.id==='lesson-9-control-execution'){
   body=['A Controller executes Functions. A Function’s hasInput and hasOutput relationships connect Properties into an algorithm. These information paths are separate from the air and water ConnectionPoints.', 'In the running two-zone system, inspect the AHU’s generated control and follow its supply-temperature input and cooling-valve-command output. Open the imported sequence’s nested Functions to see the PI and its surrounding enable and reset logic. Detach a sequence before editing its implementation, then use Undo to restore generated control.'];
   return {...section,body,deeper,figure:{src:'models/running-control-bindings.svg',alt:'The running AHU Controller executes control Functions that read the shared supply-temperature Property.',caption:'Follow the Controller, its Functions and the same measured Property in the two-zone model.'},workedExample:{prompt:'A supply-temperature label is changed. Which identity should the controller continue reading?',reasoning:['The sensor still observes the original Property.','The Function input still references that Property’s IRI.'],answer:iri}};
  }
  if(section===lesson.sections[0]&&['lesson-6','lesson-10','lesson-8'].includes(lesson.id)){
   const layerId=lesson.id==='lesson-6'?'brick':lesson.id==='lesson-10'?'simulation':'analytics';
   const counts=runningEvidence.layerCounts[layerId] as {supported:number;required:number;designerInputs?:number;missing?:{label:string;reason:string}[]};
   body.push(`Running-example check: ${counts.supported} of ${counts.required} model prerequisites are available; ${counts.designerInputs??0} additional designer inputs remain. These are different counts: model repairs, optional settings and software defaults are separate.`);
   if(layerId==='brick')body.push(`Intentional projection exercise: inspect the aggregate-flow warnings for ${(counts.missing??[]).map(item=>item.label).join(', ')}. Opposite aggregate aliases cannot both become asymmetric Brick feeds. The leaf air and water paths remain available. Compare those paths before changing any physical connection.`);
   if(layerId==='simulation')body.push('The running example supplies a two-zone Simulation assumptions sidecar, including the fan/duct model and separate room volumes and heat loads. Generic automatic-flow assumptions cannot replace that multi-room context. Inspect the supplied values before the first run; provide sourced assumptions for a different building.');
   if(layerId==='analytics'&&counts.missing?.length)body.push(`Input exercise: ${(counts.missing??[]).map(item=>item.reason).join(' ')} Supply the documented operating threshold in Layer settings, then compare applicability. Treat a training value as an assumption, not your building’s design value.`);
  }
  if(section.id==='lesson-1-rdf-identity')body.push('ANSI/ASHRAE Standard 223-2026 is published. The lessons use the public Standard 223 vocabulary; consult the named source edition when checking a model.');
  if(readers[lesson.id])body.push(conceptReaders[section.id]??readers[lesson.id]!);
  if(lesson.id==='lesson-10'&&section===lesson.sections[0])body.push('Control preview: a Controller executes Functions whose hasInput and hasOutput links identify the Properties they read and write. Simulation can execute that graph; the final lesson opens the sequence in detail.');
  return {...section,heading:learnerCopy(section.heading),demo:section.demo?{...section.demo,title:learnerCopy(section.demo.title)}:undefined,body,termIds:[...(section.termIds??[]),...(section.id==='lesson-1-standard-status'?['layer','binding','hmi']:[])],deeper:deeper.map(learnerCopy)};
 });
 return {...lesson,sections,takeaways:takeaways[lesson.id]!,sources:lesson.sources.map(source=>({...source,title:learnerCopy(source.title),basis:source.basis?.split(/;| at (?:the )?(?:(?:pinned|public|reference) )*commit\b|; pinned/)[0]?.replace(/\bpinned\b/gi,'public')}))};
});}
const coreSteps:Record<string,string[]>={
 'lab-reference-graph':['Open the running two-zone model. Find the AHU, its contained fan and coil, the two VAV terminals and their served spaces.','Predict: moving a symbol changes the drawing, while its modeled air and water endpoints stay fixed.','Record one connection in Project JSON, move its equipment, then compare the endpoints and the generated engineering view.','Select Supply air temperature. Follow the same Property in HMI, Brick, Analytics, Simulation and Control.'],
 'lab-read-shacl-report':['Open the running model in RDF and record its current findings.','Predict: clearing the supply Sensor’s observation location removes evidence needed to locate the measurement. The Property resource and its label still exist.','Select the Supply air temperature Sensor in the model, clear its observation location and compile. Inspect the finding that names that Sensor and the missing observation location.','Undo that edit and compile again. Compare the original and repaired findings; do not count unrelated pre-existing findings as failures of this repair.'],
 'lab-follow-generated-views':['Open the running HMI with Supply air temperature selected. Record its source IRI and use Where is this used to visit all five uses.','Predict: renaming this Property changes readable labels wherever they are displayed, while its IRI, connections and controller bindings stay fixed.','Rename it Supply air temperature — training. Observe the persistent affected-layers summary and trace the unchanged IRI across the five uses.','Undo the rename. Explain which displays changed and why this edit required no duplicate point mapping.'],
 'lab-run-reference-simulation':['Open the running model in Simulation and run the supplied experiment. Find the supply-temperature and cooling-valve-command traces.','Predict: changing the outdoor temperature changes physical response and resulting HMI/Analytics evidence, while equipment, connections, Property identities and Brick classes stay fixed.','Change only Outdoor air (°C), run again and compare supply temperature and valve command. Compare a desired-temperature trace only if this run provides one.','Restore the input. Describe the observed response, the unchanged model identities and the physical assumptions that limit this experiment.'],
 'lab-move-supply-observation':['Open the running model with Supply air temperature selected. Record its Sensor and supply-outlet location.','Predict: moving the Sensor to the return inlet keeps the Property IRI but changes the measurement’s location. HMI and Brick location relationships need updating; Analytics, Simulation and Control must recheck their supply-specific bindings.','Change hasObservationLocation to the return inlet while retaining observes. Read the model diagnostics and the affected-layer badges before opening another use.','Observe each use: the source IRI is retained; inspect the HMI leader, Brick relationships, analytics prerequisites, simulated observation and control input coverage. A blocked consumer reports its prerequisite rather than a fresh result.','Undo the edit and compare the restored observation and bindings.'],
 'lab-remove-setpoint-link':['Select the running Supply air temperature Property and its hasSetpoint relationship.','Predict: HMI can still identify the measured Property and Brick can still project its Point. An Analytics check that needs this link loses its desired-value association; a Control input bound directly to the setpoint Property may remain bound.','Clear only hasSetpoint, retaining both Properties. Inspect the actual affected-layer summary and each consumer’s prerequisite list.','Undo. Explain the difference between a relationship required by a rule and a direct Function input binding.'],
 'lab-change-control-context':['Open Control for the running two-zone AHU. Inspect the generated sequence and its supply-temperature PI.','Predict: a PI gain changes Control and the simulated response. Equipment, connections, observation identities and Brick classification remain fixed; HMI and Analytics may show different resulting samples.','Detach the AHU sequence before editing. Record a PI gain and change only that parameter through its parameter form. Run the same simulation inputs and compare temperature and valve command.','Restore the gain and use Undo to restore generated control. Distinguish S223 building facts from S231 algorithm parameters and from resulting samples.'],
 'lab-change-simulation-context':['Open the running Simulation layer and record Outdoor air (°C).','Predict: physical response and sampled HMI/Analytics values can change. The S223 graph, Brick projection and control wiring keep their identities.','Change only outdoor temperature and run the same model again. Compare supply temperature and cooling-valve-command traces.','Restore the input and describe the measured response and unchanged relationships.'],
};
export function pedagogyLabs(labs:Lab[]):Lab[]{return labs.map(lab=>{
 const steps=(coreSteps[lab.id]??lab.steps).map(learnerCopy);
 if(lab.id==='lab-generated-control-coverage')steps.splice(1,0,'Predict: removing the Zone 1 temperature Sensor makes the VAV 1 temperature input unavailable. The VAV 2 sequence remains bound to its own observations. Restore the Sensor and compare both configurations.');
 const core=!!coreSteps[lab.id]||lab.id==='lab-generated-control-coverage'||lab.id==='lab-two-block-control';
 const layer=lab.id==='lab-read-shacl-report'||lab.id==='lab-reference-graph'?'rdf':lab.id.includes('simulation')?'simulation':lab.id.includes('control')?'control':'hmi';
 const resources=core?[{label:'Open the running two-zone model',href:`${layerHref(layer as Parameters<typeof layerHref>[0]).split('&return=')[0]}&return=learn/lab/${lab.id}/step-1` }]:lab.resources?.map(resource=>({...resource,href:resource.href.startsWith('#workspace')?`${resource.href}${resource.href.includes('?')?'&':'?'}return=learn/lab/${lab.id}/step-1`:resource.href,label:resource.href.startsWith('#workspace')?`Comparison: ${resource.label}`:resource.label}));
 const title=lab.id==='lab-run-reference-simulation'?'Run and inspect the two-zone system':learnerCopy(lab.title);
 const summary=lab.id==='lab-run-reference-simulation'?'Run the shared two-zone model, change one physical input, and compare its sampled response.':learnerCopy(lab.summary);
 const objective=lab.id==='lab-run-reference-simulation'?'Distinguish physical assumptions and resulting samples from the building model’s stable equipment and Property identities.':lab.id==='lab-follow-generated-views'?'Trace one Property identity through all five uses, then explain which labels change and which model relationships stay fixed.':learnerCopy(lab.objective);
 return {...lab,title,comparison:!core,steps,resources,summary,objective};
});}
