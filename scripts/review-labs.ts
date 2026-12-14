import type {Lab} from '../web/src/data/content';
const steps:Record<string,string[]>={
 'lab-read-shacl-report':[
  'Open the model workspace and load the reference model. Use Compile model, then open the RDF layer.',
  'Read Semantic validation report. Record completion, applicability, conformance and the findings for this particular graph and pinned profile.',
  'Use Authored RDF, Inferred RDF and SHACL report to download the three separate artifacts. Compare asserted connection endpoints with the derived connectedTo paths.',
  'Use the finding focus and path to inspect one named model relationship. After repairing a finding, compile again and compare its inferred consequences and report.'
 ],
 'lab-follow-generated-views':[
  'Open the instrumented AHU with the resource link. Wait for the workspace model, then choose HMI in the layer switcher.',
  'Select Supply air temperature in the operator display and inspect Where is this used. Record its exact source identity. Switch to Engineering P&ID and locate its observation at the AHU supply outlet.',
  'Choose Brick. Expand the AHU and inspect its component equipment, Point ownership and equipment feeds. Compare the same source Property identity with HMI.',
  'Choose Analytics and expand Points read from the model. Follow the supply, return, mixed and outdoor temperature bindings. Expand Published rule definitions and inspect Rule 27.',
  'Choose Control. Inspect the authored cooling loop and its shared signal Properties. Trace cooling-pi-hold through the PID to cooling-pi-enable and the final cooling-valve-command.',
  'Summarise the equipment and point facts shared by the views and the context supplied separately for each calculation.'
 ],
 'lab-apar-evidence':[
  'Open the instrumented AHU in Simulation using the resource link. Expand Air boundary and path assumptions and set Duration (s) to 3600. Keep all other baseline assumptions fixed.',
  'In Run a physical fault experiment, use Run healthy comparison. After the run, open Analytics, expand Points read from the model and Published rule definitions, and record the applicable states and timing evidence.',
  'Return to Simulation. In Fault target choose the actual Mixed air temperature sensor temperature bias, then set Fault value to 10 and use Run selected fault. This changes the reported observation while retaining its Property and observation location.',
  'Open HMI and compare the mixed-air reading with the healthy comparison. Open Analytics and use Evaluate APAR after the faulted run. For Rule 27 compare mixed air with max(return,outdoor) plus the configured temperature tolerance. Record its applicability, state and continuous violation duration; the result depends on the run and evaluation context.',
  'In Analytics expand Evaluation context. Inspect Sampling period (s), Temperature uncertainty (K), Occupied delay (s), Steady mode delay (s) and Rule persistence (s). Keep the defaults or record any deliberate tutorial override alongside the result.',
  'Use Run healthy comparison in Simulation to remove the injected fault, then compare the same Property readings and rule evidence across HMI and Analytics.'
 ],
 'lab-generated-control-coverage':[
  'Open the two-zone example in Control. Inspect the recognised VAV terminals and AHU sequences. Select a served-room configuration fact and locate its source model element.',
  'Select the first terminal in System or equipment. In the model pane use Find model element to choose Zone 1 Temperature Sensor. Inspect its observes Property and room observation location before deleting it.',
  'Read the delete warning and its affected layers, then accept cascade deletion. Compare the missing Zone 1 Temperature requirement in Control with coverage in the other layers. Check that the independently bound terminal remains available.',
  'Use Add required observation to recreate the Sensor and observed Property at the named location, or Undo to restore the original resources. Wait for regeneration and verify that the named requirement is satisfied again.',
  'Select the first terminal’s reheat coil in the model pane and remove it. It becomes cooling-only, which this source profile recognises but does not generate automatically. Check that the second terminal and AHU keep their generated sequences. Undo and verify that the first terminal recovers its reheat sequence.',
  'Explain how the served-room paths, reheat equipment and exact observations determine the selected sequence and its requirements.'
 ],
};
const replace=(step:string)=>step
 .replace(/Open Editor/g,'Open Workspace and show the Model pane')
 .replace(/in Editor/g,'in the Model pane')
 .replace(/return to Editor/g,'return to the Model pane')
 .replace(/\*\*Load reference\*\*/g,'**Choose a model example → Authored model examples → Single duct VAV**')
 .replace(/\*\*Load branched example\*\*/g,'**Choose a model example → Authored model examples → Branched air and water**')
 .replace(/Choose \*\*Generated\*\* in the main navigation and wait for \*\*Generated views ready\*\*\./g,'Choose the relevant workspace layer and wait for its model to load.')
 .replace(/Navigate to \*\*Generated\*\* and wait for \*\*Generated views ready\*\*\./g,'Choose Simulation in the workspace layer switcher.')
 .replace(/Choose \*\*Generated\*\*\./g,'Choose RDF in the workspace layer switcher.')
 .replace(/pinned ontology report/g,'Semantic validation report')
 .replace(/\*\*Pinned ontology profile\*\*/g,'**Semantic validation report**')
 .replace(/\*\*k real\*\*/g,'**Constant value**')
 .replace(/connect these to lessons 2, 3 and 5/g,'connect these to Things, Assemblies and Points')
 .replace(/with lesson 7/g,'with the HMI lesson');
export function reviewLabs(labs:Lab[]):Lab[]{return labs.map(lab=>{
 const out={...lab,steps:(steps[lab.id]??lab.steps).map(replace)};
 const route:Record<string,string>={'lab-reference-graph':'reference?layer=rdf','lab-read-shacl-report':'reference?layer=rdf','lab-run-reference-simulation':'branched?layer=simulation','lab-lossless-exchange':'reference?layer=rdf','lab-two-block-control':'reference?layer=control'};
 if(route[lab.id])out.resources=[{label:'Open lab model',href:`#workspace/example/${route[lab.id]}`},...(out.resources??[])];
 if(out.resources)out.resources=out.resources.map(resource=>{let href=resource.href.replace(/^#editor\//,'#workspace/');if(href.startsWith('#workspace/')&&!href.includes('?'))href+='?layer=rdf';return{...resource,href};});
 if(lab.id==='lab-reference-graph')out.steps[0]='Use Open lab model above. In the Model pane expand Choose a model example and confirm Single duct VAV is selected. Its project title is Single duct VAV with chilled water.';
 if(lab.id==='lab-run-reference-simulation')out.steps[0]='Use Open lab model above to load Branched air and water in Simulation. Expand the Model pane to inspect its real components and connections.';
 if(lab.id==='lab-lossless-exchange')out.steps[0]='Use Open lab model above. Expand Project actions in the Model pane and choose Compile model. Expand Model checks and exports to download Export S223 Turtle and Export editable dataset (.trig).';
 if(lab.id==='lab-two-block-control')out.steps[0]='Use Open lab model above. In the Model pane select AHU AirHandlingUnit with Find model element. Open Palette, choose Controls, search for Reals.Sources.Constant and choose Constant. The selected physical AHU is its execution host.';
 if(lab.id==='lab-follow-generated-views')out.resources=[{label:'Open authored instrumented AHU',href:'#workspace/example/apar-instrumented-ahu?layer=hmi'}];
 if(lab.id==='lab-apar-evidence'){
  out.title='Inject a physical sensor fault and trace APAR evidence';out.summary='Compare healthy and biased mixed-air observations using the physical simulation and bound APAR rules.';
  out.objective='Trace a real modeled sensor from its observation location through simulated samples and APAR applicability, tolerance and timing.';
  out.resources=[{label:'Open instrumented AHU simulation',href:'#workspace/example/apar-instrumented-ahu?layer=simulation'}];
 }
 return out;
});}
