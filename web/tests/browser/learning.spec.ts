import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { sourceCatalog } from '../../src/data/sources';
import { authoredGlossary as glossary } from '../../src/data/glossary';
import { authoredLabs as labs } from '../../src/data/labs';
import { authoredLessons as lessons } from '../../src/data/lessons';
import type { QuizQuestion } from '../../src/data/content';
const questions: QuizQuestion[] = JSON.parse(readFileSync(new URL('../../src/data/questions.json', import.meta.url), 'utf8'));

test('all authored lessons render, deep links select the lesson, and completion persists', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('./#learn/lesson-10');
  await expect(page.locator('.lesson-article h3')).toHaveText(lessons.find(lesson=>lesson.id==='lesson-10')!.title);
  for (const lesson of lessons) {
    await page.locator('.lesson-choice').filter({ hasText: lesson.title }).click();
    await expect(page.locator('.lesson-article h3')).toHaveText(lesson.title);
    await expect(page.locator('.lesson-article .lesson-block')).toHaveCount(lesson.sections.length);
    await expect(page.locator('.lesson-article .source-list a').first()).toHaveAttribute('href', /^https:\/\//);
    await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), {
      message: `Lesson ${lesson.id} must fit the narrow viewport`,
    }).toBe(true);
  }
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.getByRole('button', { name: 'Mark lesson complete', exact: true }).click();
  await page.evaluate(() => localStorage.setItem('ace-s223-progress-v1', JSON.stringify(['lesson-10', 'lesson-10', 'obsolete-lesson', 42])));
  await page.goto('./#learn/lesson-10');await page.reload();
  await expect(page.locator('.lesson-article h3')).toHaveText(lessons.find(lesson=>lesson.id==='lesson-10')!.title);
  await expect(page.getByRole('button', { name: 'Mark incomplete', exact: true })).toBeVisible();
  await expect(page.locator('.learning-section .learning-progress')).toHaveText('1 / 10 complete');
  await expect(page.locator('.lab-card')).toHaveCount(labs.length);
  await page.evaluate(() => window.scrollTo(0, 0));
  await page.screenshot({ path: fileURLToPath(new URL('../../../verification/c-learning-portal.png', import.meta.url)), fullPage: true });
});

test('glossary search and related lesson links lead to the authored explanation', async ({ page }) => {
  const term = glossary.find(item => item.lessonIds.includes('lesson-6')) ?? glossary[0];
  await page.goto('./#glossary');
  await page.getByRole('searchbox', { name: 'Search terms' }).fill(term.term);
  const card = page.locator('.glossary-card').filter({ has: page.getByRole('heading', { name: term.term, exact: true }) });
  await expect(card).toBeVisible();
  await card.getByRole('link', { name: lessons.find(item => item.id === term.lessonIds[0])!.title, exact: true }).click();
  await expect(page.locator('.lesson-article h3')).toHaveText(lessons.find(item => item.id === term.lessonIds[0])!.title);
  const relatedTerm = page.locator('.lesson-article .inline-glossary').first();
  const targetId = (await relatedTerm.getAttribute('href'))!.split('/')[1];
  await relatedTerm.click();
  const targetTerm = glossary.find(item => item.id === targetId)!;
  await expect(page.getByRole('dialog',{name:`${targetTerm.term} definition`,exact:true})).toContainText(targetTerm.definition);
  await page.getByRole('link',{name:'Open full glossary entry',exact:true}).click();
  await expect(page.getByRole('searchbox', { name: 'Search terms' })).toHaveValue(targetTerm.term);
  await expect(page.locator(`#term-${targetTerm.id}`)).toBeFocused();
});

test('consent gate, sourced answer review and a persisted fifteen-question round respect collection mode', async ({ page }) => {
  const posts: string[] = [];
  page.on('request', request => { if (request.method() === 'POST') posts.push(request.url()); });
  await page.route(/^https:\/\/script\.google\.com\/(?:macros\/s|a\/macros\/[^/]+\/s)\/[^/]+\/exec$/, async route => {
    const payload = JSON.parse(new URLSearchParams(route.request().postData()!).get('payload')!);
    await route.fulfill({ status: 200, contentType: 'application/json', headers: { 'Access-Control-Allow-Origin': '*' },
      body: JSON.stringify({ ok: true, sessionId: payload.sessionId }) });
  });
  await page.goto('./#quiz');
  const collectsResults = await page.getByText('The completed result will be sent to the quiz results service.', { exact: false }).count() > 0;
  if(collectsResults){
   await expect(page.getByRole('button', { name: 'Start quiz', exact: true })).toBeDisabled();
   await page.getByRole('textbox', { name: 'Email address' }).fill('learner@example.invalid');
   await expect(page.getByRole('button', { name: 'Start quiz', exact: true })).toBeDisabled();
   await page.getByRole('checkbox').focus();await page.keyboard.press('Space');await expect(page.getByRole('checkbox')).toBeChecked();
  }else{await expect(page.getByRole('textbox',{name:'Email address'})).toHaveCount(0);await expect(page.getByRole('checkbox')).toHaveCount(0)}
  await page.getByRole('button', { name: collectsResults?'Start quiz':'Start practice', exact: true }).click();
  const seen = new Set<string>();
  for (let index = 0; index < 15; index += 1) {
    expect(posts).toEqual([]);
    const prompt = await page.locator('.question-card h2').innerText();
    const question = questions.find(question => question.prompt === prompt)!;
    expect(question).toBeTruthy(); expect(seen.has(question.id)).toBe(false); seen.add(question.id);
    await page.getByRole('radio').nth(question.correctIndex).check();
    await page.getByRole('button', { name: 'Check answer', exact: true }).click();
    await expect(page.locator('.quiz-feedback')).toContainText(question.explanation);
    await expect(page.locator('.quiz-feedback .source-list a').first()).toHaveAttribute('href', sourceCatalog[question.sourceIds[0]].url);
    if (index === 0) {
      await page.reload();
      await expect(page.locator('.question-card .quiz-score')).toHaveText('Score 1');
      await expect(page.getByRole('button', { name: 'Check answer', exact: true })).toHaveCount(0);
    }
    await page.getByRole('button', { name: index === 14 ? 'Finish round' : 'Next question', exact: true }).click();
  }
  await expect(page.getByRole('heading', { name: 'You scored 15 / 15', exact: true })).toBeVisible();
  if (collectsResults) await expect(page.getByText('Results storage confirmed.', { exact: true })).toBeVisible();
  await page.reload();
  await expect(page.getByRole('heading', { name: 'You scored 15 / 15', exact: true })).toBeVisible();
  await expect(page.getByRole('region', { name: 'Round history' }).locator('li')).toHaveCount(1);
  await page.getByRole('button', { name: 'Start another round', exact: true }).click();
  if(collectsResults)await expect(page.getByRole('textbox', { name: 'Email address' })).toHaveValue('learner@example.invalid');
  await page.getByRole('button', { name: collectsResults?'Start quiz':'Start practice', exact: true }).click();
  const nextPrompt = await page.locator('.question-card h2').innerText();
  const nextQuestion = questions.find(question => question.prompt === nextPrompt);
  expect(seen.has(nextQuestion!.id)).toBe(false);
  await page.getByRole('button', { name: 'Reset quiz progress', exact: true }).click();
  if(collectsResults)await expect(page.getByRole('textbox', { name: 'Email address' })).toHaveValue('learner@example.invalid');
  await expect(page.getByRole('region', { name: 'Round history' })).toHaveCount(0);
  if(collectsResults){await page.getByRole('button', { name: 'Change email', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Email address' })).toHaveValue('')}
  expect(posts).toHaveLength(collectsResults ? 1 : 0);
});

test('completed remote-mode rounds require a matching acknowledgement and retry the same session', async ({ page, baseURL }) => {
  test.setTimeout(60000);
  const fixtureUrl=process.env.S223_QUIZ_FIXTURE_URL??(baseURL==='http://127.0.0.1:4173'?'http://127.0.0.1:4174':null);
  test.skip(!fixtureUrl, 'Mocked remote delivery runs only on the isolated development fixture server.');
  const records: { sessionId: string; score: number; percentage: number; consentAt: string; startedAt: string }[] = [];
  await page.route('https://script.google.com/a/macros/example.test/s/test-s223-receiver/exec', async route => {
    const payload = JSON.parse(new URLSearchParams(route.request().postData()!).get('payload')!);
    records.push(payload);
    await route.fulfill({ status: 200, contentType: 'application/json', headers: { 'Access-Control-Allow-Origin': '*' },
      body: JSON.stringify({ ok: true, duplicate: records.length > 1, sessionId: records.length === 1 ? 'wrong-session' : payload.sessionId }) });
  });
  await page.goto(`${fixtureUrl}/#quiz`);
  await page.getByRole('textbox', { name: 'Email address' }).fill('learner@example.invalid');
  await page.getByRole('checkbox').focus();await page.keyboard.press('Space');
  await expect(page.getByRole('checkbox')).toBeChecked();
  await page.getByRole('button', { name: 'Start quiz', exact: true }).click();
  for (let index = 0; index < 15; index++) {
    expect(records).toHaveLength(0);
    const prompt = await page.locator('.question-card h2').innerText();
    const question = questions.find(question => question.prompt === prompt)!;
    await page.getByRole('radio').nth(index === 0 ? (question.correctIndex + 1) % 4 : question.correctIndex).check();
    await page.getByRole('button', { name: 'Check answer', exact: true }).click();
    await page.getByRole('button', { name: index === 14 ? 'Finish round' : 'Next question', exact: true }).click();
  }
  await expect(page.getByRole('heading', { name: 'You scored 14 / 15', exact: true })).toBeVisible();
  await expect(page.getByText('Results storage is not confirmed.', { exact: false })).toBeVisible();
  await page.getByRole('button', { name: 'Retry result submission', exact: true }).click();
  await expect(page.getByText('Results storage confirmed.', { exact: true })).toBeVisible();
  expect(records).toHaveLength(2); expect(records[0].sessionId).toBe(records[1].sessionId);
  expect(records[0].score).toBe(14); expect(records[0].percentage).toBe(93.33);
  expect(Date.parse(records[0].consentAt)).toBeLessThanOrEqual(Date.parse(records[0].startedAt));
  await page.reload();
  await expect(page.getByText('Results storage confirmed.', { exact: true })).toBeVisible();
  expect(records).toHaveLength(2);
});
