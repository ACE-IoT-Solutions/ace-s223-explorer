/** Replace one explicit observation relationship in the source-preserving lesson dataset. */
import fixture from '../data/lesson-observation-experiment.json' with {type:'json'};
export const lessonSensor=fixture.sensor;
export const observedProperty=fixture.property;
export const supplyLocation=fixture.from;
export const returnLocation=fixture.to;
export const observationPredicate=fixture.predicate;
export function moveLessonObservation(source:string):string{
 const before=`<${lessonSensor}> <${observationPredicate}> <${supplyLocation}> .`;
 const after=`<${lessonSensor}> <${observationPredicate}> <${returnLocation}> .`;
 if(source.split(before).length!==2)throw Error('Expected exactly one supply-sensor observation-location statement.');
 return source.replace(before,after);
}
