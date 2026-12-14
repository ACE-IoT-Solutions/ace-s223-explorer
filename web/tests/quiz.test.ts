import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import type { QuizQuestion } from '../src/data/content';
import { completeRound, emptyProgress, participantMatches, recordAnswer, restoreProgress, resultPayload,
  roundQuestions, scoreRound, startRound, type Participant, type QuizProgress } from '../src/lib/quiz';
import { deliverResult, resultEndpoint } from '../src/lib/quiz-delivery';

const bank: QuizQuestion[] = JSON.parse(readFileSync(new URL('../src/data/questions.json', import.meta.url), 'utf8'));
const notice = 'https://example.test/privacy';
const endpoint = 'https://script.google.com/macros/s/test-deployment/exec';
const participant: Participant = { email: 'learner@example.invalid', consentAt: '2026-12-02T12:00:00.000Z', privacyNoticeUrl: notice, endpoint: null };
const now = (seconds: number) => new Date(Date.parse(participant.consentAt) + seconds * 1000).toISOString();
function finish(progress: QuizProgress, number: number, wrongFirst = false) {
  const start = number * 60 + 1;
  progress.round = startRound(bank, progress, participant, 1, `session-round-${number}`, now(start), () => .5);
  const chosen = roundQuestions(progress.round, bank);
  chosen.forEach((question, index) => {
    progress.round!.index = index;
    const answer = wrongFirst && index === 0 ? (question.correctIndex + 1) % 4 : question.correctIndex;
    assert.equal(recordAnswer(progress, bank, answer, now(start + index + 1)), true);
    assert.equal(recordAnswer(progress, bank, answer, now(start + index + 1)), false, 'Checking again must not count another attempt');
  });
  assert.equal(completeRound(progress, bank, now(start + 20)), true);
  assert.equal(completeRound(progress, bank, now(start + 21)), false);
  return chosen;
}

test('successive rounds reach the whole bank with no repeated question inside a round', () => {
  const progress = emptyProgress(), seen = new Set<string>();
  for (let index = 0; index < Math.ceil(bank.length / 15); index++) {
    const chosen = finish(progress, index);
    assert.equal(chosen.length, 15); assert.equal(new Set(chosen.map(q => q.id)).size, 15);
    chosen.forEach(q => seen.add(q.id));
  }
  assert.equal(seen.size, bank.length);
  assert.equal(Object.keys(progress.attempts).length, bank.length);
  assert.equal(progress.history.length, Math.ceil(bank.length / 15));
});

test('resume is revision-safe, recomputes scores, and cannot move consent to a new endpoint', () => {
  const progress = emptyProgress(); finish(progress, 0, true);
  const encoded = JSON.stringify({ ...progress, score: 999 });
  const restored = restoreProgress(encoded, bank, null, notice);
  assert.ok(restored.round); assert.equal(scoreRound(restored.round, bank), 14);
  assert.equal(restored.history.length, 1);
  assert.equal(restoreProgress(encoded, bank, endpoint, notice).round, null);
  assert.equal(participantMatches(participant, endpoint, notice), false);
  const changedId = progress.round!.questionIds[0];
  const revised = bank.map(q => q.id === changedId ? { ...q, revision: q.revision + 1 } : q);
  const newer = restoreProgress(encoded, revised, null, notice);
  assert.equal(newer.round, null); assert.equal(newer.attempts[changedId], undefined);
  assert.equal(newer.history.length, 1, 'Historical scores keep their bank version');
  const malformed = JSON.parse(encoded); malformed.round.answers[changedId] = 99;
  assert.equal(restoreProgress(JSON.stringify(malformed), bank, null, notice).round, null);
  malformed.round = null; malformed.attempts[changedId].attempts = 'many';
  assert.equal(restoreProgress(JSON.stringify(malformed), bank, null, notice).attempts[changedId], undefined);
});

test('only a completed round yields a receiver-compatible score and stable retry identity', () => {
  const progress = emptyProgress();
  progress.round = startRound(bank, progress, participant, 1, 'session-incomplete', now(1));
  assert.throws(() => resultPayload(progress.round!, bank, 'https://example.test/#quiz'));
  finish(progress, 0, true);
  const payload = resultPayload(progress.round!, bank, 'https://example.test/#quiz');
  assert.equal(payload.score, 14); assert.equal(payload.percentage, 93.33);
  assert.equal(payload.incorrectQuestionIds.length, 1);
  assert.equal(payload.sessionId, resultPayload(progress.round!, bank, 'https://example.test/#quiz').sessionId);
  assert.ok(!('endpoint' in payload), 'Local connection metadata is not transmitted');
  assert.ok(!JSON.stringify(progress.history).includes(participant.email), 'History summaries contain no email');
});

test('delivery requires readable matching acknowledgement and never trusts opaque or failed responses', async () => {
  const payload = { sessionId: 'session-confirmation' };
  const workspaceEndpoint = 'https://script.google.com/a/macros/example.test/s/test-deployment/exec';
  assert.equal(resultEndpoint(workspaceEndpoint), workspaceEndpoint);
  const workspaceDelivery = await deliverResult(workspaceEndpoint, payload, (async url => {
    assert.equal(url, workspaceEndpoint);
    return new Response(JSON.stringify({ ok: true, sessionId: payload.sessionId }));
  }) as typeof fetch);
  assert.equal(workspaceDelivery.status, 'confirmed');
  let request: RequestInit | undefined;
  const confirmed = await deliverResult(endpoint, payload, (async (_url, options) => {
    request = options; return new Response(JSON.stringify({ ok: true, duplicate: true, sessionId: payload.sessionId }));
  }) as typeof fetch);
  assert.equal(confirmed.status, 'confirmed');
  assert.equal(request?.method, 'POST'); assert.equal(request?.mode, undefined);
  assert.ok(request?.body instanceof URLSearchParams);
  assert.equal(JSON.parse((request!.body as URLSearchParams).get('payload')!).sessionId, payload.sessionId);
  for (const response of [new Response('<html>login</html>'), new Response(JSON.stringify({ ok: true, sessionId: 'wrong' })),
    new Response(JSON.stringify({ ok: false })), { ok: true, type: 'opaque' }]) {
    const result = await deliverResult(endpoint, payload, (async () => response) as typeof fetch);
    assert.equal(result.status, 'unconfirmed');
  }
  const timedOut = await deliverResult(endpoint, payload, ((_url, options) => new Promise((_resolve, reject) => {
    options?.signal?.addEventListener('abort', () => reject(new Error('aborted')));
  })) as typeof fetch, 5);
  assert.equal(timedOut.status, 'unconfirmed');
  for (const url of ['https://evil.test/exec', endpoint + '?token=x', endpoint.replace('/exec', '/dev'), 'https://name@script.google.com/macros/s/x/exec', workspaceEndpoint + '?token=x', workspaceEndpoint.replace('/exec', '/dev')]) {
    assert.equal(resultEndpoint(url), null);
    assert.equal((await deliverResult(url, payload, (async () => { throw new Error('Must not send'); }) as typeof fetch)).status, 'unconfirmed');
  }
});

test('anonymous local rounds need no email or consent and cannot transfer to remote collection', async () => {
 const {localParticipant,filterQuestions}=await import('../src/lib/quiz');
 const participant=localParticipant();assert.equal(participant.email,'');assert.equal(participant.consentAt,null);
 assert.equal(participantMatches(participant,null,notice),true);assert.equal(participantMatches(participant,endpoint,notice),false);
 const filtered=filterQuestions(bank,{lessonId:'lesson-9',topic:'layers'});assert.ok(filtered.length>0);
 const progress=emptyProgress();progress.round=startRound(bank,progress,participant,9,'anonymous-local-round',now(1),()=>.5,{lessonId:'lesson-9',topic:'layers'});
 assert.deepEqual(new Set(progress.round.questionIds),new Set(filtered.map(question=>question.id)));
 assert.ok(restoreProgress(JSON.stringify(progress),bank,null,notice).round);
 assert.equal(restoreProgress(JSON.stringify(progress),bank,endpoint,notice).round,null);
 for(const question of filtered){progress.round.index=filtered.findIndex(item=>item.id===question.id);recordAnswer(progress,bank,question.correctIndex,now(2))}
 completeRound(progress,bank,now(3));assert.throws(()=>resultPayload(progress.round!,bank,'https://example.test/#quiz'),/Anonymous/);
});
