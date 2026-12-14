import test from 'node:test'
import assert from 'node:assert/strict'
import { analyzeSource } from '../../scripts/check-web-domain-boundary.mjs'

test('rejects executable ontology construction, semantic decisions, edits and layout', () => {
  const bad = [
    `function iri(id:string){ return 'http://data.ashrae.org/standard223#' + id }`,
    `function type(x:string){ return x==='ahu' ? 'AirHandlingUnit' : 'System' }`,
    `function edit(document:any){ return {...document,equipment:document.equipment.map((x:any)=>x)} }`,
    `function layout(document:any){ return draftSystemFrames(document) }`,
  ]
  for (const source of bad) assert.ok(analyzeSource('fixture.ts', source).length, source)
})

test('permits cited instructional material, static labels and generated types', () => {
  assert.deepEqual(analyzeSource('web/src/data/lessons.ts', `export const lesson={sources:['pinned ontology'],body:['s223:AirHandlingUnit mapsTo']}`), [])
  assert.deepEqual(analyzeSource('web/src/components/Example.vue', `<template><p>s223:AirHandlingUnit</p></template>`), [])
  assert.deepEqual(analyzeSource('web/src/types/project.ts', `export type ClassName='s223:AirHandlingUnit'`), [])
})

test('permits rendering, affine pointer math, undo and opaque Rust document replacement', () => {
  const source = `function draw(points:any[]){return points.map(x=>x.x)}\nfunction move(p:any,c:any){return {x:(p.x-c.x)/c.scale,y:(p.y-c.y)/c.scale}}\nfunction undo(snapshot:any){return snapshot}\nfunction acceptRustResult(result:any){return result.document}`
  assert.deepEqual(analyzeSource('web/src/lib/ui.ts', source), [])
})

test('checks Vue bindings as executable and leaves static copy alone', () => {
  assert.ok(analyzeSource('web/src/components/X.vue', `<template><p>s223:AirHandlingUnit</p><span>{{ makeIri('s223:Fan') }}</span></template>`).length)
})

test('allowlisted learning files cannot hide executable rules or runtime ontology constants', () => {
  assert.ok(analyzeSource('web/src/data/lessons.ts', `export function cascade(document:any){return document.equipment.map((x:any)=>x)}`).length)
  assert.ok(analyzeSource('web/src/data/lessons.ts', `export const namespace='http://data.ashrae.org/standard223#'`).length)
})

test('type literals and comments are not executable ontology use', () => {
  assert.deepEqual(analyzeSource('web/src/lib/contracts.ts', `// s223:Fan\ntype OntologyClass='s223:AirHandlingUnit'`), [])
})

test('generated type paths permit contracts but reject implementation', () => {
  assert.deepEqual(analyzeSource('web/src/types/generated.ts', `export type X='s223:AirHandlingUnit'`), [])
  assert.ok(analyzeSource('web/src/types/generated.ts', `export function create(){return 's223:Fan'}`).length)
})

test('rejects QUDT constants and local entity IRI builders in executable code', () => {
  assert.ok(analyzeSource('runtime.ts', `const unit = 'http://qudt.org/vocab/unit/DEG_C'`).length)
  assert.ok(analyzeSource('runtime.ts', "function identity(id:string){ return `urn:pid:${id}:entity:fan` }").length)
})

test('a generated-type directory cannot conceal a runtime semantic dictionary', () => {
  assert.ok(analyzeSource('web/src/types/model.ts', `export const mapping={fan:'http://data.ashrae.org/standard223#Fan'}`).length)
})

test('Vue executable attributes retain nested string quotes for checking', () => {
  const source = `<template><a :href="'urn:pid:' + id">model</a></template>`
  assert.ok(analyzeSource('web/src/components/Bad.vue', source).length)
})

test('new-project serialization factories belong to the native boundary', () => {
  assert.ok(analyzeSource('web/src/lib/session.ts', `function reset(){ updateProject({schema:'pid-project-v1',equipment:[],connections:[]}) }`).length);
});

test('shared icon labels are exempt only for the byte-identical pinned ACE source', async () => {
  const { readFileSync } = await import('node:fs');
  const source = readFileSync(new URL('../src/vendor/ace/lib/iconLibrary.ts', import.meta.url), 'utf8');
  const path = 'web/src/vendor/ace/lib/iconLibrary.ts';
  assert.deepEqual(analyzeSource(path, source), []);
  assert.ok(analyzeSource(path, source + '\nconst hiddenRule = 1;').length);
  assert.ok(analyzeSource('web/src/lib/iconLibrary.ts', source).length);
});
