import assert from 'node:assert/strict';
import test from 'node:test';
import {readFileSync} from 'node:fs';
import type {QuizQuestion} from '../src/data/content';
import {authoredLessons} from '../src/data/lessons';
import {sourceCatalog} from '../src/data/sources';
import {completeRound,emptyProgress,recordAnswer,startRound,type Participant} from '../src/lib/quiz';
import {completedRoundReview,practiceCounts,practiceSummary} from '../src/lib/quiz-review';
const bank:QuizQuestion[]=JSON.parse(readFileSync(new URL('../src/data/questions.json',import.meta.url),'utf8'));
const participant:Participant={email:'private@example.invalid',consentAt:'2026-12-03T12:00:00.000Z',endpoint:'https://script.google.com/macros/s/private-receiver/exec',privacyNoticeUrl:'https://example.invalid/privacy'};

test('ever-correct counts actual cumulative current-revision evidence separately from the latest attempt',()=>{
 const [a,b,c]=bank;const attempt={attempts:2,correct:1,lastCorrect:false,seenAt:participant.consentAt};
 assert.deepEqual(practiceCounts([a!,b!,c!],{[a!.id]:{...attempt,revision:a!.revision},[b!.id]:{...attempt,revision:b!.revision-1},[c!.id]:{...attempt,correct:0,lastCorrect:true,revision:c!.revision}}),{seen:2,latestCorrect:1,everCorrect:1});
});

test('completed review preserves round order, exact answers and revisions, sources and privacy-safe portable results',()=>{
 const progress=emptyProgress();progress.round=startRound(bank.slice(0,3),progress,participant,7,'session-review-test','2026-12-03T12:01:00.000Z',()=>.5);
 const selected=progress.round.questionIds.map(id=>bank.find(question=>question.id===id)!);selected.forEach((question,index)=>{progress.round!.index=index;assert.equal(recordAnswer(progress,bank,index===0?(question.correctIndex+1)%question.choices.length:question.correctIndex,'2026-12-03T12:02:00.000Z'),true)});
 assert.equal(completedRoundReview(progress.round,bank,authoredLessons,sourceCatalog),null);completeRound(progress,bank,'2026-12-03T12:03:00.000Z');const result=completedRoundReview(progress.round,bank,authoredLessons,sourceCatalog)!;
 assert.equal(result.score,2);assert.equal(result.percentage,66.67);assert.deepEqual(result.questions.map(question=>question.id),progress.round.questionIds);assert.equal(result.questions[0]!.correct,false);assert.equal(result.questions[0]!.selectedAnswer,selected[0]!.choices[progress.round.answers[selected[0]!.id]!]);assert.equal(result.questions[0]!.correctAnswer,selected[0]!.choices[selected[0]!.correctIndex]);assert.equal(result.questions[0]!.sources[0]!.url,sourceCatalog[selected[0]!.sourceIds![0]!]!.url);assert.ok(result.questions[0]!.lessons.length||result.questions[0]!.sections.length);
 const portable=JSON.stringify(result)+practiceSummary(result);for(const value of [participant.email,participant.consentAt,participant.endpoint!,participant.privacyNoticeUrl])assert.ok(!portable.includes(value));assert.ok(practiceSummary(result).includes('2 / 3 correct'));
 const changed=bank.map(question=>question.id===selected[0]!.id?{...question,revision:question.revision+1}:question);assert.equal(completedRoundReview(progress.round,changed,authoredLessons,sourceCatalog),null);
});
