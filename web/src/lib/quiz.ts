import type { QuizQuestion } from '../data/content';

export const PROGRESS_KEY = 'ace-s223-quiz-progress-v2';
export const PARTICIPANT_KEY = 'ace-s223-quiz-participant-v1';
export interface Participant { email: string; consentAt: string | null; privacyNoticeUrl: string | null; endpoint: string | null }
export interface Attempt { revision: number; attempts: number; correct: number; lastCorrect: boolean; seenAt: string }
export interface Delivery { status: 'local' | 'pending' | 'confirmed' | 'unconfirmed'; message: string }
export interface QuizRound {
  sessionId: string; bankVersion: number; questionIds: string[]; questionRevisions: number[];
  answers: Record<string, number>; index: number; selected: number | null;
  participant: Participant; startedAt: string; completedAt: string | null; delivery: Delivery;
}
export interface HistoryEntry { sessionId: string; completedAt: string; score: number; total: number; bankVersion: number }
export interface QuizProgress { version: 2; attempts: Record<string, Attempt>; history: HistoryEntry[]; round: QuizRound | null }
export const emptyProgress = (): QuizProgress => ({ version: 2, attempts: {}, history: [], round: null });
const object = (value: unknown): value is Record<string, unknown> => !!value && typeof value === 'object' && !Array.isArray(value);
const integer = (value: unknown, minimum = 0, maximum = 1_000_000): value is number => Number.isInteger(value) && Number(value) >= minimum && Number(value) <= maximum;
const timestamp = (value: unknown): value is string => typeof value === 'string' && /^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z$/.test(value) && Number.isFinite(Date.parse(value));
export const validEmail = (value: string) => value.length <= 254 && /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(value);

export function participantMatches(value: unknown, endpoint: string | null, privacyNoticeUrl: string): value is Participant {
  if (!object(value) || value.endpoint !== endpoint) return false;
  if (endpoint === null && value.email === '' && value.consentAt === null && value.privacyNoticeUrl === null) return true;
  return typeof value.email === 'string' && validEmail(value.email) && timestamp(value.consentAt)
    && value.privacyNoticeUrl === privacyNoticeUrl;
}

export interface QuizFilter { lessonId?: string; topic?: string }
/** Lesson and topic filters are intersected before sampling, without resetting progress. */
export function filterQuestions(bank: QuizQuestion[], filter: QuizFilter = {}): QuizQuestion[] {
  return bank.filter(question => (!filter.lessonId || question.lessonIds?.includes(filter.lessonId))
    && (!filter.topic || question.topic === filter.topic));
}
export const localParticipant = (): Participant => ({email:'',consentAt:null,privacyNoticeUrl:null,endpoint:null});

/** Prefer unseen material, then missed answers, then older mastered questions. */
export function sampleQuestions(bank: QuizQuestion[], attempts: Record<string, Attempt>, random = Math.random, filter: QuizFilter = {}): QuizQuestion[] {
  return filterQuestions(bank, filter).map(question => {
    const attempt = attempts[question.id];
    const current = attempt?.revision === question.revision ? attempt : null;
    return { question, priority: !current ? 0 : current.lastCorrect ? 2 : 1, seenAt: current?.seenAt ?? '', tie: random() };
  }).sort((a, b) => a.priority - b.priority || a.seenAt.localeCompare(b.seenAt) || a.tie - b.tie)
    .slice(0, 15).map(row => row.question);
}

export function startRound(bank: QuizQuestion[], progress: QuizProgress, participant: Participant, bankVersion: number,
  sessionId: string, now: string, random = Math.random, filter: QuizFilter = {}): QuizRound {
  const chosen = sampleQuestions(bank, progress.attempts, random, filter);
  if (!chosen.length || participant.consentAt !== null && Date.parse(now) < Date.parse(participant.consentAt)) throw new Error('Round cannot start');
  return { sessionId, bankVersion, questionIds: chosen.map(q => q.id), questionRevisions: chosen.map(q => q.revision),
    answers: {}, index: 0, selected: null, participant: { ...participant }, startedAt: now, completedAt: null,
    delivery: { status: participant.endpoint ? 'unconfirmed' : 'local', message: participant.endpoint ? 'Not submitted' : 'Results stay in this browser.' } };
}

export function roundQuestions(round: QuizRound, bank: QuizQuestion[]): QuizQuestion[] {
  return round.questionIds.map(id => bank.find(question => question.id === id)).filter((q): q is QuizQuestion => !!q);
}
export function scoreRound(round: QuizRound, bank: QuizQuestion[]): number {
  return roundQuestions(round, bank).filter(q => round.answers[q.id] === q.correctIndex).length;
}
export function recordAnswer(progress: QuizProgress, bank: QuizQuestion[], answer: number, now: string): boolean {
  const round = progress.round;
  if (!round || round.completedAt) return false;
  const question = roundQuestions(round, bank)[round.index];
  if (!question || !integer(answer, 0, question.choices.length - 1) || Object.hasOwn(round.answers, question.id)) return false;
  round.answers[question.id] = answer; round.selected = answer;
  const old = progress.attempts[question.id];
  const current = old?.revision === question.revision ? old : { attempts: 0, correct: 0 };
  const correct = answer === question.correctIndex;
  progress.attempts[question.id] = { revision: question.revision, attempts: current.attempts + 1,
    correct: current.correct + Number(correct), lastCorrect: correct, seenAt: now };
  return true;
}
export function completeRound(progress: QuizProgress, bank: QuizQuestion[], now: string): boolean {
  const round = progress.round;
  if (!round || round.completedAt || round.questionIds.some(id => !Object.hasOwn(round.answers, id))) return false;
  round.completedAt = now;
  progress.history = [{ sessionId: round.sessionId, completedAt: now, score: scoreRound(round, bank),
    total: round.questionIds.length, bankVersion: round.bankVersion }, ...progress.history.filter(item => item.sessionId !== round.sessionId)].slice(0, 50);
  return true;
}

/** Never restore a stale round or transfer its consent to a changed endpoint. */
export function restoreProgress(raw: string | null, bank: QuizQuestion[], endpoint: string | null, privacyNoticeUrl: string): QuizProgress {
  const progress = emptyProgress();
  try {
    const saved: unknown = JSON.parse(raw ?? 'null');
    if (!object(saved) || saved.version !== 2) return progress;
    if (object(saved.attempts)) for (const question of bank) {
      const attempt = saved.attempts[question.id];
      if (object(attempt) && attempt.revision === question.revision && integer(attempt.attempts, 1)
        && integer(attempt.correct, 0, attempt.attempts) && typeof attempt.lastCorrect === 'boolean' && timestamp(attempt.seenAt)) {
        progress.attempts[question.id] = { revision: question.revision, attempts: attempt.attempts,
          correct: attempt.correct, lastCorrect: attempt.lastCorrect, seenAt: attempt.seenAt };
      }
    }
    if (Array.isArray(saved.history)) progress.history = saved.history.filter((item): item is HistoryEntry => object(item)
      && typeof item.sessionId === 'string' && timestamp(item.completedAt) && integer(item.total, 1, 100)
      && integer(item.score, 0, item.total) && integer(item.bankVersion, 1)).slice(0, 50)
      .map(item => ({ sessionId: item.sessionId, completedAt: item.completedAt, score: item.score, total: item.total, bankVersion: item.bankVersion }));
    const round = saved.round;
    if (!object(round) || !participantMatches(round.participant, endpoint, privacyNoticeUrl)
      || typeof round.sessionId !== 'string' || !/^[A-Za-z0-9-]{8,100}$/.test(round.sessionId)
      || !integer(round.bankVersion, 1) || !timestamp(round.startedAt)
      || round.participant.consentAt !== null && Date.parse(round.startedAt) < Date.parse(round.participant.consentAt)
      || !Array.isArray(round.questionIds) || round.questionIds.length < 1 || round.questionIds.length > 15
      || new Set(round.questionIds).size !== round.questionIds.length || !Array.isArray(round.questionRevisions)
      || round.questionRevisions.length !== round.questionIds.length || !integer(round.index, 0, round.questionIds.length - 1)
      || !object(round.answers)) return progress;
    const revisions = round.questionRevisions;
    const selectedQuestions = round.questionIds.map((id, index) => bank.find(q => q.id === id && q.revision === revisions[index]));
    if (selectedQuestions.some(q => !q)) return progress;
    const answers: Record<string, number> = {};
    for (const [id, answer] of Object.entries(round.answers)) {
      const question = selectedQuestions.find(q => q?.id === id);
      if (!question || !integer(answer, 0, question.choices.length - 1)) return progress;
      answers[id] = answer;
    }
    if (selectedQuestions.slice(0, round.index).some(q => !Object.hasOwn(answers, q!.id))
      || selectedQuestions.slice(round.index + 1).some(q => Object.hasOwn(answers, q!.id)) && !round.completedAt) return progress;
    if (round.completedAt !== null && (!timestamp(round.completedAt) || Date.parse(round.completedAt) < Date.parse(round.startedAt)
      || selectedQuestions.some(q => !Object.hasOwn(answers, q!.id)))) return progress;
    if (round.selected !== null && !integer(round.selected, 0, 3)) return progress;
    let delivery: Delivery = { status: endpoint ? 'unconfirmed' : 'local', message: endpoint ? 'Delivery is not confirmed. You can retry this result.' : 'Results stay in this browser.' };
    if (endpoint && object(round.delivery) && round.delivery.status === 'confirmed') delivery = { status: 'confirmed', message: 'Results storage confirmed.' };
    progress.round = { sessionId: round.sessionId, bankVersion: round.bankVersion, questionIds: round.questionIds as string[],
      questionRevisions: round.questionRevisions as number[], index: round.index, answers,
      selected: answers[String(round.questionIds[round.index])] ?? round.selected as number | null, participant: round.participant, startedAt: round.startedAt,
      completedAt: round.completedAt as string | null, delivery };
  } catch { /* Invalid browser state is discarded, not trusted as a score. */ }
  return progress;
}

export function resultPayload(round: QuizRound, bank: QuizQuestion[], sourceUrl: string) {
  if (!round.completedAt || round.questionIds.some(id => !Object.hasOwn(round.answers, id))) throw new Error('Only completed rounds may be submitted');
  if (!validEmail(round.participant.email) || !round.participant.consentAt || !round.participant.privacyNoticeUrl) throw new Error('Anonymous local practice cannot be submitted');
  const score = scoreRound(round, bank), total = round.questionIds.length;
  return { version: 1, appId: 'ace-s223-explorer', sessionId: round.sessionId,
    email: round.participant.email, consentAt: round.participant.consentAt, privacyNoticeUrl: round.participant.privacyNoticeUrl,
    startedAt: round.startedAt, completedAt: round.completedAt, sourceUrl, bankVersion: round.bankVersion,
    questionIds: round.questionIds, questionRevisions: round.questionRevisions, answers: { ...round.answers }, score, total,
    percentage: Math.round(score / total * 10000) / 100, incorrectQuestionIds: roundQuestions(round, bank).filter(q => round.answers[q.id] !== q.correctIndex).map(q => q.id) };
}
