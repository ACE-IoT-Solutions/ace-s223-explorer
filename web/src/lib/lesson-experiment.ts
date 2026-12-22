import contextFixture from '../data/lesson-context-experiment.json' with {type:'json'};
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

/** Change one declared S231 parameter; the S223 building assertions stay intact. */
export function changeLessonGain(source:string):string{
 const {parameter,predicate,before,after,datatype}=contextFixture;
 const from=`<${parameter}> <${predicate}> "${before}"^^<${datatype}> .`;
 const to=`<${parameter}> <${predicate}> "${after}"^^<${datatype}> .`;
 if(source.split(from).length!==2)throw Error('Expected exactly one source PI gain statement.');
 return source.replace(from,to);
}
