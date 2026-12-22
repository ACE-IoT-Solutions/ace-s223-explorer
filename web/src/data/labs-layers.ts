import type {Lab} from './content';
const layerHref=(layer:string)=>`#workspace/example/guideline36-two-zone?layer=${layer}`;
export const layerLabs:Lab[]=[
 {id:'lab-move-supply-observation',title:'Move one observation and inspect its five uses',summary:'Change the supply-temperature observation location and compare layer coverage.',objective:'Explain why the exact observed interface matters to several consumers of one Property.',lessonIds:['lesson-5','lesson-7','lesson-8'],resources:[{label:'Open the running model and HMI',href:layerHref('hmi')}],steps:[
  'Open the running two-zone system. Select its Supply air temperature sensor and record the AHU supply-outlet observation location.',
  'Use the sensor observation inspector to choose another air interface, such as the return-air inlet, while retaining the selected Property. Inspect any diagnostic that names the inconsistent observation.',
  'Visit HMI, Analytics and Control in the layer switcher. Expand each coverage list and use “Where is this used” for the temperature Property. Compare the exact model requirements and bindings affected by the changed interface.',
  'Restore the supply-outlet observation with Undo. Explain which relationship restored the supply-specific interpretation and compare the coverage again.'
 ]},
 {id:'lab-remove-setpoint-link',title:'Remove a setpoint relationship',summary:'Keep the measured and desired Properties while removing their explicit link.',objective:'Distinguish two temperature values from a modeled measurement–setpoint relationship.',lessonIds:['lesson-5','lesson-8','lesson-9'],resources:[{label:'Open setpoint-dependent analytics',href:layerHref('analytics')}],steps:[
  'Select Supply air temperature in the running AHU and inspect its linked supply-temperature setpoint.',
  'Clear that Property’s setpoint relationship in the inspector. Keep both Property resources in the model.',
  'Compare Analytics and Control coverage, then select the temperature in HMI and inspect “Where is this used”. Identify which consumers require the removed relationship and which can still show the measured Property.',
  'Undo the relationship edit and observe the restored bindings. Explain how the explicit hasSetpoint relationship adds meaning beyond matching unit and quantity kind.'
 ]},
 {id:'lab-change-control-context',title:'Change a PI parameter while keeping the equipment model',summary:'Adjust a controller value and compare the resulting response with the same physical topology.',objective:'Separate algorithm context from equipment, connection and observation facts.',lessonIds:['lesson-9','lesson-10'],resources:[{label:'Open the running control layer',href:layerHref('control')}],steps:[
  'Open the running AHU Control layer. Select its generated supply-temperature PI; detach the sequence before editing and record its proportional gain, integration time and supply-temperature bindings.',
  'Change one PI parameter through the parameter form. Keep the measured and setpoint Properties and the physical connections unchanged.',
  'Compare the Simulation trend before and after the edit. Follow the same temperature Property in HMI, Analytics and Brick.',
  'Restore the parameter and describe the changed algorithm context alongside the unchanged equipment and observation facts.'
 ]},
 {id:'lab-change-simulation-context',title:'Change only a physical assumption',summary:'Use the same model with a different outdoor temperature.',objective:'Explain how an experiment changes without replacing the building identities.',lessonIds:['lesson-10','lesson-7','lesson-8'],resources:[{label:'Open simulation assumptions',href:layerHref('simulation')}],steps:[
  'Open the two-zone Simulation layer. Expand Air boundary and path assumptions and record Outdoor air (°C). Expand All property traces and conservation balances and record the desired supply-temperature setpoint trace; its source is the model’s supply-temperature setpoint Property.',
  'Change only the outdoor-air temperature. Let the simulation update and compare measured temperature, desired temperature and valve command.',
  'Visit HMI and Analytics. Select Supply air temperature and follow its unchanged source identity through the generated values and rule bindings.',
  'Restore the original assumption. Summarise the changed physical input and the model facts reused by all the layers.'
 ]},
 {id:'lab-generated-control-coverage',title:'Change equipment and inspect generated-control coverage',summary:'Explore the configuration and required points that select a supported sequence.',objective:'Connect sequence recognition and missing-point coverage to actual equipment facts.',lessonIds:['lesson-9','lesson-3','lesson-5'],resources:[{label:'Open generated two-zone control recognition',href:'#workspace/example/guideline36-two-zone?layer=control'}],steps:[
  'Open the generated two-zone example in Control. Inspect the recognised reheat VAV terminals and AHU supply-temperature and fan sequences. Follow a served-zone configuration fact back to its model element.',
  'Choose vav-1 in System or equipment and inspect its bound zone-temperature Property. Open the model pane and search Find model element for Zone 1 Temperature Sensor and select that physical Sensor equipment. Confirm its source identity ends in zone-1-temperature-sensor. Delete that Sensor and review the affected-layer warning before accepting cascade deletion.',
  'Observe the generated sequence’s coverage and its named missing TZon observation. Use Add required observation or Undo to restore the required observation.',
  'Compare the restored sequence and coverage. Identify which design settings are already supplied and which still need input and how the served-zone paths determine where requests go.'
 ]},
];
export const positiveLabConclusions:Record<string,string>={
 'lab-published-generation':'Inspect available Brick, rule and control outputs with their prerequisite diagnostics. Follow each named prerequisite to its relevant model fact, then return to Editor to export the recovered dataset again or restore the reference.',
 'lab-reference-graph':'Summarise the air and water paths with their actual interfaces, contained components and supply-temperature Property. Use these identities as the starting point for the layer exercises.',
 'lab-read-shacl-report':'Repair one named model finding, run the checks again and explain the relationship between the source fact, its inferred consequences and the resulting report.',
 'lab-follow-generated-views':'Select Supply air temperature and follow its uses across the layers. Explain the model facts reused by each view and the settings and data sources used by each calculation, including supplied defaults and any missing inputs.',
 'lab-run-reference-simulation':'Compare the desired and measured temperature curves with the valve response and balance summary. Describe how changing the selected branch input changed that experiment.',
 'lab-brick-recipe':'Inspect the created composition and interface mappings, then choose the next equipment or measurement the task requires. Compare the preset with the running AHU model.',
 'lab-two-block-control':'Record the implementation classes, execution host, parameter and shared Property. Follow the shared output into both downstream inputs, then restore the running model for the next exercise.',
 'lab-apar-evidence':'Record the exact Property identities, rule, units, parameters and time window. Restore healthy evidence and compare the affected rule and its equipment indication.',
 'lab-plant-examples':'For each example, record its project name, checked report status and one exact graph relationship that differs. Explain how the model facts determine available layer coverage.',
};
