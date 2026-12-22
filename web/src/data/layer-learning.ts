import runningEvidence from './layer-learning-evidence.json' with {type:'json'};
/** Teaching descriptions of each consumer's model facts and additional context. */
export const layerDescriptions = [
 {id:'hmi',title:'HMI',reads:'Equipment, connections, observed Properties and their labels',adds:'Needs no new inputs to generate the layout. Live readings use simulation or telemetry samples.'},
 {id:'brick',title:'Brick',reads:'Equipment, containment, Properties, roles and flow paths',adds:'Optional presentation groups or class-specific presets.'},
 {id:'analytics',title:'Analytics',reads:'AHU topology and required measurements, setpoints and operating proof',adds:'Rule tolerances, persistence windows and operating parameters. Examples supply defaults to review or override.'},
 {id:'simulation',title:'Simulation',reads:'Connected equipment, media, observation locations and control graph',adds:'Design flows, boundary conditions and run settings. Reuse supplied values and provide only missing inputs.'},
 {id:'control',title:'Control',reads:'Equipment configuration, required points and their served relationships',adds:'Design settings for recognised sequences, reused from the model or example where available; authored blocks for other configurations.'},
] as const;
export type LearningLayer = typeof layerDescriptions[number]['id'];
export const runningExample='guideline36-two-zone';
export const layerHref=(layer:LearningLayer)=>`#workspace/example/${runningExample}?layer=${layer}&select=${encodeURIComponent(runningEvidence.propertyIri)}&return=learn/lesson-1`;
/** Stable IDs retain their subject meaning, saved completion and incoming section links. */
export const lessonPresentationOrder=['lesson-1','lesson-2','lesson-3','lesson-5','lesson-4','lesson-7','lesson-6','lesson-8','lesson-10','lesson-9'];
