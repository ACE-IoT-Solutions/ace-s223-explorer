import assert from 'node:assert/strict';
import test from 'node:test';
import fs from 'node:fs';
import { answerLengthMetrics, binomialUpperTail, lengthCueFailures, absoluteWordMetrics, absoluteWordCueFailures, omissionWordMetrics, displayWordMetrics } from '../../scripts/quiz-quality.mjs';

test('authored bank passes unique-extreme fraction and exact binomial cue gates', () => {
  const bank = JSON.parse(fs.readFileSync(new URL('../src/data/questions.json', import.meta.url), 'utf8'));
  assert.deepEqual(lengthCueFailures(answerLengthMetrics(bank)), []);
});

const rankFixture = (counts: number[]) => counts.flatMap((count, index) => Array.from({ length: count }, () => ({
  choices: ['RDF', 'graph data', 'modeled Equipment', 'specific ConnectionPoint'], correctIndex: index,
})));

test('balanced ranks pass but the real legacy longest cue and first bank-6 shortest cue fail', () => {
  assert.deepEqual(lengthCueFailures(answerLengthMetrics(rankFixture([24, 23, 23, 23]))), []);
  const legacy = JSON.parse(fs.readFileSync(new URL('../../verification/c9-bank5-baseline.json', import.meta.url), 'utf8'));
  const first = JSON.parse(fs.readFileSync(new URL('../../verification/c9-initial-bank6-length-baseline.json', import.meta.url), 'utf8')).items;
  assert.ok(lengthCueFailures(answerLengthMetrics(legacy)).some((reason: string) => reason.startsWith('longest')));
  assert.equal(answerLengthMetrics(first).strictShortest, 36);
  assert.ok(lengthCueFailures(answerLengthMetrics(first)).some((reason: string) => reason.startsWith('shortest')));
});

test('exact tail catches a significant cue below the fraction cap and excludes tied extrema', () => {
  assert.equal(binomialUpperTail(2, 2), .0625);
  assert.equal(binomialUpperTail(4, 1), .68359375);
  const belowCap = answerLengthMetrics(rankFixture([68, 44, 44, 44]));
  assert.equal(belowCap.strictShortestEligibleFraction, .34);
  assert.ok(belowCap.shortestUpperTailP < .01);
  assert.ok(lengthCueFailures(belowCap).some((reason: string) => reason.includes('binomial')));
  const ties = answerLengthMetrics([{ choices: ['same', 'size', 'text', 'word'], correctIndex: 1 }]);
  assert.equal(ties.shortestEligible, 0);
  assert.equal(ties.longestEligible, 0);
  assert.deepEqual(lengthCueFailures(ties), []);
});

test('answer-length audit distinguishes ties from strict extrema and follows the actual key', () => {
  const rows = [
    { choices: ['same', 'size', 'text', 'word'], correctIndex: 2 },
    { choices: ['long answer', 'a', 'medium', 'more'], correctIndex: 0 },
    { choices: ['long answer', 'a', 'medium', 'more'], correctIndex: 1 },
  ];
  const result = answerLengthMetrics(rows);
  assert.equal(result.strictLongest, 1);
  assert.equal(result.strictShortest, 1);
  assert.equal(result.longestIncludingTies, 2);
});


test('meaningful bank-6 replacements preserve revision boundaries and canonical assembly', () => {
  const bank = JSON.parse(fs.readFileSync(new URL('../src/data/questions.json', import.meta.url), 'utf8'));
  const prior = new Map(JSON.parse(fs.readFileSync(new URL('../../verification/c9-bank5-baseline.json', import.meta.url), 'utf8')).map((q: any) => [q.id, q]));
  const authored = ['questions-foundations.json', 'questions-applications.json'].flatMap(name => JSON.parse(fs.readFileSync(new URL(`../src/data/${name}`, import.meta.url), 'utf8')));
  assert.deepEqual(bank, authored);
  for (const q of bank) {
    const old: any = prior.get(q.id);
    if (old) assert.ok(q.revision > old.revision, `${q.id}: changed choices need a new revision`);
    else assert.ok(q.revision >= 1);
  }
});


test('absolute-word drift gate detects avoidance and attraction without flagging balanced or shared wording', () => {
  const fixture = (key: number) => ({choices:['Only this path', 'A modeled path', 'Another modeled path', 'A third modeled path'],correctIndex:key});
  const balanced = Array.from({length:80},(_,i)=>fixture(i%4));
  assert.deepEqual(absoluteWordCueFailures(absoluteWordMetrics(balanced)),[]);
  assert.ok(absoluteWordCueFailures(absoluteWordMetrics(Array.from({length:40},()=>fixture(1)))).some((x: string)=>x.includes('distractors')));
  assert.ok(absoluteWordCueFailures(absoluteWordMetrics(Array.from({length:40},()=>fixture(0)))).some((x: string)=>x.includes('keys')));
  assert.equal(absoluteWordMetrics([{choices:['read-only source','all-severity report','read-only graph','read-only mode'],correctIndex:0}]).eligible,0);
  assert.equal(absoluteWordMetrics([{choices:['Only A','Only B','Only C','Only D'],correctIndex:0}]).eligible,0);
  const before = JSON.parse(fs.readFileSync(new URL('../../verification/c12-pre-edit-bank6.json',import.meta.url),'utf8'));
  assert.ok(absoluteWordCueFailures(absoluteWordMetrics(before)).length>0);
  const current = JSON.parse(fs.readFileSync(new URL('../src/data/questions.json',import.meta.url),'utf8'));
  assert.deepEqual(absoluteWordCueFailures(absoluteWordMetrics(current)),[]);
});


test('third-pass omission/display cue audit catches historical distractor enrichment', () => {
  const before=JSON.parse(fs.readFileSync(new URL('../../verification/c13-third-pass/bank6-before.json',import.meta.url),'utf8'));
  const current=JSON.parse(fs.readFileSync(new URL('../src/data/questions.json',import.meta.url),'utf8'));
  assert.ok(absoluteWordCueFailures(omissionWordMetrics(before)).length);
  for(const metric of [omissionWordMetrics(current),displayWordMetrics(current)])assert.deepEqual(absoluteWordCueFailures(metric),[]);
});
