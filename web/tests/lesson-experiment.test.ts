import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {moveLessonObservation,observationPredicate,supplyLocation,returnLocation} from '../src/lib/lesson-experiment';
import {lessons,labs} from '../src/data/content';

test('the observation experiment replaces exactly one relationship and preserves all other dataset lines',()=>{
 const source=readFileSync(new URL('../public/models/one-model-running.trig',import.meta.url),'utf8');
 const updated=moveLessonObservation(source),before=new Set(source.split('\n')),after=new Set(updated.split('\n'));
 const removed=[...before].filter(line=>!after.has(line)),added=[...after].filter(line=>!before.has(line));
 assert.equal(removed.length,1);assert.equal(added.length,1);
 assert.ok(removed[0]!.includes(observationPredicate)&&removed[0]!.includes(supplyLocation));
 assert.ok(added[0]!.includes(observationPredicate)&&added[0]!.includes(returnLocation));
 assert.throws(()=>moveLessonObservation(updated),/exactly one/);
});

test('the course follows one model and exposes current lab workflows',()=>{
 const first=lessons.find(lesson=>lesson.id==='lesson-1')!.sections.flatMap(section=>section.body).join(' ');
 assert.match(first,/two-zone system/);assert.doesNotMatch(first,/Two named examples/);
 const labSteps=labs.flatMap(lab=>lab.steps).join(' ');
 assert.doesNotMatch(labSteps,/\*\*Generated\*\*|APAR point series JSON|APAR parameters JSON|Mapped building view|Pinned ontology profile|k real/);
 const control=lessons.find(lesson=>lesson.id==='lesson-9')!;
 assert.match(control.sections.find(section=>section.id==='lesson-9-control-execution')!.body.join(' '),/generated control/);
 assert.match(control.sections.find(section=>section.id==='lesson-9-generated-sequences')!.body.join(' '),/5\.16\.1/);
 assert.match(lessons.find(lesson=>lesson.id==='lesson-8')!.sections.flatMap(section=>section.body).join(' '),/Addendum p/);
});
