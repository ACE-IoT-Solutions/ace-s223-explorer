import {ref} from 'vue';
import guideline36 from '../../../examples/guideline36-two-zone.json';
import guideline36Request from '../../../examples/guideline36-two-zone-plant-request.json';
import chilled from '../../../examples/chilled-water-plant.json';
import hot from '../../../examples/hot-water-plant.json';
import economizer from '../../../examples/economizer-dual-path.json';
import economizerRequest from '../../../examples/economizer-simulation-request.json';
import sequenceEconomizer from '../../../examples/sequence-economizer.json';
import sequenceFan from '../../../examples/sequence-fan-pressure.json';
import sequenceHeating from '../../../examples/sequence-heating-cooling.json';
import sequenceReset from '../../../examples/sequence-supply-reset.json';
import apar from '../../../examples/apar-instrumented-ahu.json';
import systemOnly from '../../../examples/system-only-air-handler.json';
import airHandlingSystem from '../../../examples/air-handling-system.json';
import aparRequest from '../../../examples/apar-instrumented-ahu-request.json';
import aparSystem from '../../../examples/apar-air-handling-system.json';
import aparSystemRequest from '../../../examples/apar-air-handling-system-request.json';
import thermalRoom from '../../../verification/fixtures/building-thermal/project.json';
import thermalRoomRequest from '../../../examples/thermal-coupled-request.json';
import type {SimulationRequest} from '../types/artifacts';
import fanPlantRequest from '../../../examples/sequence-fan-pressure-plant-request.json';
import economizerPlantRequest from '../../../examples/sequence-economizer-plant-request.json';
import resetPlantRequest from '../../../examples/sequence-supply-reset-plant-request.json';
import heatingPlantRequest from '../../../examples/sequence-heating-cooling-plant-request.json';
import {beginProjectReplacement,isProjectReplacementCurrent,project,projectNeedsPreserving,importProject,importTurtleProject,initializeProject,loadReference,loadBranched,setSimulationPreset} from './project';
/** Authored teaching documents are data; all interpretation and import stay in Rust. */
export const projectExamples=[{id:'guideline36-two-zone',title:'Guideline 36 · generated two-zone system'},{id:'reference',title:'Single duct VAV'},{id:'air-handling-system',title:'Air-handling system: AHU + VAV'},{id:'system-only-air-handler',title:'Contrast: logical System without AHU equipment'},{id:'branched',title:'Branched air and water'},{id:'chilled-water-plant',title:'Chilled-water plant · authoring only'},{id:'hot-water-plant',title:'Hot-water plant · authoring only'},{id:'economizer-dual-path',title:'Dual-path economizer'},{id:'sequence-economizer',title:'Control sequence: economizer'},{id:'sequence-fan-pressure',title:'Control sequence: fan pressure'},{id:'sequence-heating-cooling',title:'Control sequence: heating and cooling'},{id:'sequence-supply-reset',title:'Control sequence: supply reset'},{id:'apar-instrumented-ahu',title:'Instrumented AHU for APAR'},{id:'apar-air-handling-system',title:'Instrumented air-handling System for APAR'},{id:'thermal-room',title:'Room thermal mass · illustrative'}];
const documents:Record<string,unknown>={'thermal-room':thermalRoom,'guideline36-two-zone':guideline36,'apar-air-handling-system':aparSystem,'air-handling-system':airHandlingSystem,'system-only-air-handler':systemOnly,'chilled-water-plant':chilled,'hot-water-plant':hot,'economizer-dual-path':economizer,'sequence-economizer':sequenceEconomizer,'sequence-fan-pressure':sequenceFan,'sequence-heating-cooling':sequenceHeating,'sequence-supply-reset':sequenceReset,'apar-instrumented-ahu':apar};
const plantRequests={'thermal-room':thermalRoomRequest as SimulationRequest,'guideline36-two-zone':guideline36Request,'economizer-dual-path':economizerRequest,'sequence-economizer':economizerPlantRequest,'sequence-fan-pressure':fanPlantRequest,'sequence-supply-reset':resetPlantRequest,'sequence-heating-cooling':heatingPlantRequest,'apar-instrumented-ahu':aparRequest,'apar-air-handling-system':aparSystemRequest};
export const exampleStatus=ref('');
export async function loadNamedExample(id:string,preserveCurrent=false){
 const intent=beginProjectReplacement();await initializeProject();if(!isProjectReplacementCurrent(intent))return false;
 const currentId=(documents[id] as {project?:{id?:string}}|undefined)?.project?.id;
 if(preserveCurrent&&currentId===project.value.project.id){exampleStatus.value='Continuing with your current model';return true}
 if(projectNeedsPreserving.value&&!window.confirm('Opening this example replaces your current model. Export your work first if you need a copy. Open the example?')){exampleStatus.value='Current model preserved';return false}
 exampleStatus.value='Loading example…';
 if(id==='reference'){await loadReference(intent);if(!isProjectReplacementCurrent(intent))return false;exampleStatus.value='Reference example loaded';return true}
 if(id==='branched'){await loadBranched(intent);if(!isProjectReplacementCurrent(intent))return false;exampleStatus.value='Branched example loaded';return true}
 const document=documents[id];if(!document){exampleStatus.value='Example not found';return false}
 const loaded=await importProject(JSON.stringify(document),intent);if(!isProjectReplacementCurrent(intent))return false;if(loaded&&id in plantRequests)setSimulationPreset(plantRequests[id as keyof typeof plantRequests],true);exampleStatus.value=loaded?'Authored example loaded':'Example import needs attention';return loaded;
}
export async function loadPublishedExample(){
 const intent=beginProjectReplacement();await initializeProject();if(!isProjectReplacementCurrent(intent))return false;if(projectNeedsPreserving.value&&!window.confirm('Opening published RDF replaces your current model. Export your work first if you need a copy. Open the example?'))return false;exampleStatus.value='Loading published RDF…';
 try{const response=await fetch(`${import.meta.env.BASE_URL}models/published-open223-vav.ttl`);if(!response.ok)throw new Error('The packaged RDF example could not be loaded.');const result=await importTurtleProject(await response.text(),intent);if(!isProjectReplacementCurrent(intent))return false;exampleStatus.value=result==='readonly'?'Published RDF preserved in read-only mode':result==='editable'?'Published RDF imported':'Published RDF import needs attention';return result!=='error'}catch(error){if(!isProjectReplacementCurrent(intent))return false;exampleStatus.value=String(error);return false}
}
