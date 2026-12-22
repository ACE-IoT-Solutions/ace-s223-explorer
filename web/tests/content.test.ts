import assert from 'node:assert/strict';
import test from 'node:test';
import { existsSync, readFileSync } from 'node:fs';
import { glossary, labs, lessons, questions, contentStatus, questionBankVersion, quizTopicTitles } from '../src/data/content';
import { sourceCatalog } from '../src/data/sources';

function uniqueIds(items: { id: string }[], kind: string) {
  assert.equal(new Set(items.map(item => item.id)).size, items.length, `${kind} IDs must be unique`);
  assert.ok(items.every(item => /^[a-z][a-z0-9-]+$/.test(item.id)), `${kind} IDs must be stable URL-safe keys`);
}

test('public learning capabilities describe the actual published content bank', () => {
  const declared = JSON.parse(readFileSync(new URL('../public/capabilities.json', import.meta.url), 'utf8')).learning;
  assert.equal(declared.lessons, lessons.length);
  assert.equal(declared.glossaryTerms, glossary.length);
  assert.equal(declared.guidedLabs, labs.length);
  assert.equal(declared.quizQuestions, questions.length);
  assert.equal(declared.quizBankVersion, questionBankVersion);
});
function sourceUrl(url: string) {
  if (url.startsWith('./')) {
    const publicRoot = new URL('../public/', import.meta.url);
    const packaged = new URL(url, publicRoot);
    assert.ok(packaged.pathname.startsWith(publicRoot.pathname), `Source escapes packaged public files: ${url}`);
    assert.ok(existsSync(packaged), `Missing packaged source ${url}`);
  } else assert.equal(new URL(url).protocol, 'https:');
}

test('curriculum, glossary and guided labs have complete cross-references', () => {
  assert.equal(contentStatus, 'ready');
  assert.equal(lessons.length, 10);
  assert.ok(glossary.length >= 30, 'Core glossary must cover the curriculum');
  assert.ok(labs.length >= 4, 'Guided practice must cover more than one editor operation');
  uniqueIds(lessons, 'lesson'); uniqueIds(glossary, 'glossary'); uniqueIds(labs, 'lab');
  const lessonIds = new Set(lessons.map(lesson => lesson.id));
  const termIds = new Set(glossary.map(term => term.id));
  for (const lesson of lessons) {
    assert.ok(lesson.title.trim() && lesson.summary.trim());
    assert.ok(lesson.sections.length >= 3, `${lesson.id} needs a substantive progression`);
    assert.ok(lesson.sources.length, `${lesson.id} needs an explicit source basis`);
    for (const source of lesson.sources) sourceUrl(source.url);
    for (const section of lesson.sections) {
      assert.ok(section.heading.trim() && section.body.length);
      assert.ok(section.body.every(paragraph => paragraph.trim().length >= 30));
      for (const id of section.termIds ?? []) assert.ok(termIds.has(id), `Unknown term ${id}`);
    }
  }
  for (const item of [...glossary, ...labs]) {
    assert.ok(item.lessonIds.length, `${item.id} must lead back to a lesson`);
    for (const id of item.lessonIds) assert.ok(lessonIds.has(id), `Unknown lesson ${id}`);
  }
  for (const lab of labs) {
    assert.ok(lab.summary.trim() && lab.objective.trim());
    assert.ok(lab.steps.length >= 3 && lab.steps.every(step => step.trim().length >= 20));
  }
});

test('revisioned practice bank has resolvable sources, explanations and distinct choices', () => {
  assert.ok(questions.length >= 60, 'Launch requires at least 60 questions');
  uniqueIds(questions, 'question');
  const lessonIds = new Set(lessons.map(lesson => lesson.id));
  const sectionOwners = new Map(lessons.flatMap(lesson => lesson.sections.map(section => [section.id, lesson.id] as const)));
  const normalizedPrompts = new Set<string>();
  const answerPositions = new Set<number>();
  const answerCounts = [0, 0, 0, 0];
  const lessonCoverage = new Map(lessons.map(lesson => [lesson.id, 0]));
  for (const source of Object.values(sourceCatalog)) {
    assert.ok(source.title.trim() && source.basis.trim());
    sourceUrl(source.url);
  }
  for (const question of questions) {
    const normalized = question.prompt.trim().toLowerCase().replace(/\s+/g, ' ');
    assert.ok(!normalizedPrompts.has(normalized), `Repeated question: ${question.id}`);
    normalizedPrompts.add(normalized);
    assert.ok(Number.isInteger(question.revision) && question.revision > 0);
    assert.equal(question.choices.length, 4, `${question.id} must have four choices`);
    assert.equal(new Set(question.choices.map(choice => choice.trim().toLowerCase())).size, 4);
    assert.ok(question.choices.every(choice => choice.trim()));
    assert.ok(Number.isInteger(question.correctIndex) && question.correctIndex >= 0 && question.correctIndex < 4);
    assert.ok(question.explanation.trim().length >= 30, `${question.id} needs an explanation`);
    assert.ok(question.sourceIds?.length, `${question.id} needs a source basis`);
    assert.ok(question.lessonIds?.length, `${question.id} needs a lesson relationship`);
    assert.ok(question.sectionIds?.length, `${question.id} needs a specific taught section`);
    assert.ok(question.topic && quizTopicTitles[question.topic], `${question.id} needs a known learner topic`);
    assert.ok(['foundation', 'applied', 'analysis'].includes(question.difficulty ?? ''), `${question.id} needs an authored difficulty`);
    for (const id of question.sectionIds ?? []) {
      assert.ok(sectionOwners.has(id), `${question.id}: unknown teaching section ${id}`);
      assert.ok(question.lessonIds?.includes(sectionOwners.get(id)!), `${question.id}: section does not belong to tagged lesson`);
    }
    for (const id of question.sourceIds ?? []) assert.ok(id in sourceCatalog, `Unknown source ${id}`);
    for (const id of question.lessonIds ?? []) {
      assert.ok(lessonIds.has(id), `Unknown lesson ${id}`);
      lessonCoverage.set(id, (lessonCoverage.get(id) ?? 0) + 1);
    }
    answerPositions.add(question.correctIndex);
    answerCounts[question.correctIndex] += 1;
  }
  assert.equal(answerPositions.size, 4, 'Correct choices must not always occupy the same position');
  assert.ok(answerCounts.every(count => count / questions.length <= 0.35), 'Answer-key position should not give an easy bank-wide guessing strategy');
  for (const [id, count] of lessonCoverage) assert.ok(count >= 6, `${id} needs meaningful practice coverage`);
});

test('every standards lesson has source-linked RDF, an accessible figure and a worked example', () => {
  const sections = lessons.flatMap(lesson => lesson.sections);
  uniqueIds(sections, 'section');
  for (const lesson of lessons) {
    assert.ok(lesson.sections.some(section => section.turtleExample), `${lesson.id}: missing emitted Turtle`);
    assert.ok(lesson.sections.some(section => section.figure), `${lesson.id}: missing figure`);
    assert.ok(lesson.sections.some(section => section.workedExample), `${lesson.id}: missing worked example`);
    for (const section of lesson.sections) {
      for (const example of [...(section.turtleExample ? [section.turtleExample] : []), ...(section.additionalExamples ?? [])]) {
        const { caption, code, sourcePath } = example;
        assert.ok(['turtle','trig','sparql'].includes(example.format ?? 'turtle'));
        assert.ok(caption.trim() && code.trim().length > 30);
        assert.ok(!sourcePath.startsWith('/') && !sourcePath.split('/').includes('..'));
        assert.ok(existsSync(new URL(`../../${sourcePath}`, import.meta.url)), `${lesson.id}: missing RDF witness`);
      }
      if (section.demo) {
        assert.equal(section.demo.kind, 'validate-rdf');
        assert.ok(section.demo.title.trim());
        assert.ok(!section.demo.src.startsWith('/') && !section.demo.src.split('/').includes('..'));
        const packaged = readFileSync(new URL(`../public/${section.demo.src}`, import.meta.url), 'utf8');
        const witness = readFileSync(new URL(`../../${section.demo.sourcePath}`, import.meta.url), 'utf8');
        assert.equal(packaged, witness, `${lesson.id}: demo fixture differs from emitted witness`);
      }
      if (section.figure) {
        assert.ok(section.figure.alt.trim().length > 30 && section.figure.caption.trim());
        assert.ok(!section.figure.src.startsWith('/') && !section.figure.src.split('/').includes('..'));
        assert.ok(existsSync(new URL(`../public/${section.figure.src}`, import.meta.url)), `${lesson.id}: missing figure asset`);
      }
      if (section.workedExample) {
        assert.ok(section.workedExample.prompt.trim() && section.workedExample.answer.trim());
        assert.ok(section.workedExample.reasoning.length >= 2, `${lesson.id}: explain the worked reasoning`);
      }
    }
  }
});

test('guided lab resources resolve to packaged assets or supported model routes', () => {
  const routes = new Set(['reference', 'branched', 'guideline36-two-zone', 'apar-instrumented-ahu', 'hot-water-plant', 'chilled-water-plant', 'economizer-dual-path']);
  for (const lab of labs) for (const resource of lab.resources ?? []) {
    assert.ok(resource.label.trim());
    if (resource.href.startsWith('#editor/example/')) assert.ok(routes.has(resource.href.split('/')[2]));
    else if(resource.href.startsWith('#workspace/example/')) { const [example,query]=resource.href.slice('#workspace/example/'.length).split('?'); assert.ok(routes.has(example!)); assert.ok(['hmi','brick','analytics','simulation','control','rdf'].includes(new URLSearchParams(query).get('layer')??'')); }
    else if (resource.href.startsWith('#')) {const [path,query]=resource.href.split('?');assert.equal(path,'#workspace/published/open223-vav');const params=new URLSearchParams(query);assert.equal(params.get('layer'),'rdf');assert.match(params.get('return')??'',/^learn\/lab\/lab-[\w-]+\/step-1$/);}
    else {
      assert.ok(!resource.href.startsWith('/') && !resource.href.split('/').includes('..'));
      const file = new URL(`../public/${resource.href}`, import.meta.url);
      assert.ok(existsSync(file), `${lab.id}: missing ${resource.href}`);
      if (resource.href.endsWith('.json')) assert.doesNotThrow(() => JSON.parse(readFileSync(file, 'utf8')));
    }
  }
});
