import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import test from 'node:test';
import {sourceLessons} from '../../scripts/lessons-source';
import {lessons,labs,questions,questionBankVersion} from '../src/data/content';
import {lessonPresentationOrder} from '../src/data/layer-learning';
const read=(path:string)=>JSON.parse(readFileSync(new URL(`../../${path}`,import.meta.url),'utf8'));

test('the reordered curriculum preserves every legacy lesson and section identity with its original owner',()=>{
 assert.deepEqual(lessons.map(lesson=>lesson.id),lessonPresentationOrder);
 assert.deepEqual(new Set(lessons.map(lesson=>lesson.id)),new Set(sourceLessons.map(lesson=>lesson.id)));
 for(const original of sourceLessons){
  const current=lessons.find(lesson=>lesson.id===original.id)!;
  for(const section of original.sections)assert.ok(current.sections.some(candidate=>candidate.id===section.id),`${section.id} changed owner or disappeared`);
 }
 assert.deepEqual(lessons.slice(0,5).map(lesson=>lesson.id),['lesson-1','lesson-2','lesson-3','lesson-5','lesson-4']);
 assert.equal(lessons.at(-1)!.id,'lesson-9');
});

test('every layer lesson teaches model reuse and supplied settings and all excerpts share the actual running-model witness',()=>{
 const layerLessons=lessons.filter(lesson=>lesson.sections.some(section=>section.layer));
 assert.equal(layerLessons.length,5);
 assert.deepEqual(layerLessons.map(lesson=>lesson.sections[0]!.layer),['hmi','brick','analytics','simulation','control']);
 for(const lesson of lessons)for(const section of lesson.sections){
  if(section.turtleExample){
   assert.equal(section.turtleExample.sourcePath,'web/public/models/one-model-running.ttl');
   assert.match(section.turtleExample.code,/urn:pid:guideline36-two-zone:/);
   assert.doesNotMatch(section.turtleExample.code,/urn:pid:reference-vav:/);
  }
 }
 assert.ok(lessons.flatMap(lesson=>lesson.sections).filter(section=>section.interactive).length>=3);
});

test('actual five-use evidence retains one Property identity and exact native source hashes',()=>{
 const source=read('verification/communications-rust-review-2026-12-21/running-model/source.json');
 assert.equal(createHash('sha256').update(readFileSync(new URL(`../../${source.project}`,import.meta.url))).digest('hex'),source.projectSha256);
 assert.equal(createHash('sha256').update(readFileSync(new URL('../../scripts/layer-learning-evidence.py',import.meta.url))).digest('hex'),source.generatorSha256);
 for(const [path,hash] of Object.entries(source.files))assert.equal(createHash('sha256').update(readFileSync(new URL(`../../${path}`,import.meta.url))).digest('hex'),hash,path);
 const artifact=read('verification/communications-rust-review-2026-12-21/running-model/artifacts.json'),physical=read('verification/communications-rust-review-2026-12-21/running-model/simulation.json'),iri=source.propertyIri;
 assert.ok(artifact.scene.bindings.some((binding:{propertyId:string})=>binding.propertyId===iri));
 assert.ok(artifact.brick.points.some((point:{sourceId:string})=>point.sourceId===iri));
 assert.ok(artifact.fdd.aparInstances.some((instance:{bindings:{supply:string}})=>instance.bindings.supply===iri));
 assert.ok(artifact.cdl.bindings.some((binding:{propertyId:string})=>binding.propertyId===iri));
 assert.ok(physical.series.some((series:{propertyId:string;samples:unknown[]})=>series.propertyId===iri&&series.samples.length>0));
});

test('published-status and cross-layer practice have taught sections and working layer lab links',()=>{
 const status=read('web/src/data/questions-reference.json').questions.find((question:{id:string})=>question.id==='standard-status-edition')!;
 assert.match(status.prompt,/223-2026/);assert.doesNotMatch(status.explanation,/proposed/);
 assert.ok(status.sourceIds?.includes('ashrae-223-publication'));assert.equal(questionBankVersion,11);
 assert.ok(questions.filter(question=>question.topic==='layers').length>=16);
 for(const id of ['lab-move-supply-observation','lab-remove-setpoint-link','lab-change-control-context','lab-change-simulation-context','lab-generated-control-coverage']){
  const lab=labs.find(item=>item.id===id)!;assert.ok(lab);
  assert.match(lab.resources![0]!.href,/#workspace\/example\/[^?]+\?layer=(hmi|analytics|control|simulation)/);
 }
});
