import type {Lesson, QuizQuestion} from '../data/content';
import type {Attempt, QuizRound} from './quiz';

export function practiceCounts(bank: QuizQuestion[], attempts: Record<string, Attempt>) {
  const current = bank.flatMap(question => {
    const attempt = attempts[question.id];
    return attempt?.revision === question.revision ? [attempt] : [];
  });
  return {seen: current.length, latestCorrect: current.filter(attempt => attempt.lastCorrect).length,
    everCorrect: current.filter(attempt => attempt.correct > 0).length};
}

type Source = {title: string; url: string; basis: string};
/** Detailed review uses actual answers at matching revisions; history summaries cannot reconstruct it. */
export function completedRoundReview(round: QuizRound | null, bank: QuizQuestion[], lessons: Lesson[], sources: Record<string, Source>) {
  if (!round?.completedAt || !round.questionIds.length || round.questionIds.length!==round.questionRevisions.length) return null;
  const questions = round.questionIds.map((id, index) => {
    const question = bank.find(question => question.id === id && question.revision === round.questionRevisions[index]);
    const selectedIndex = round.answers[id];
    if (!question || !Number.isInteger(selectedIndex) || selectedIndex < 0 || selectedIndex >= question.choices.length) return null;
    return {id, revision: question.revision, prompt: question.prompt, selectedIndex,
      selectedAnswer: question.choices[selectedIndex]!, correctIndex: question.correctIndex,
      correctAnswer: question.choices[question.correctIndex]!, correct: selectedIndex === question.correctIndex,
      explanation: question.explanation,
      lessons: (question.lessonIds ?? []).flatMap(id => {
        const lesson = lessons.find(lesson => lesson.id === id);
        return lesson ? [{id, title: lesson.title, href: `#learn/${id}`}] : [];
      }),
      sections: (question.sectionIds ?? []).flatMap(id => lessons.flatMap(lesson => lesson.sections
        .filter(section => section.id === id).map(section => ({id, title: `${lesson.title}: ${section.heading}`, href: `#learn/${lesson.id}/${id}`})))),
      sources: (question.sourceIds ?? []).flatMap(id => sources[id] ? [{id, ...sources[id]}] : [])};
  });
  if (questions.some(question => !question)) return null;
  const complete = questions.filter((question): question is NonNullable<typeof question> => question !== null);
  const score = complete.filter(question => question.correct).length;
  return {format: 'ace-s223-practice-result-v1', title: 'S223 Explorer practice result', bankVersion: round.bankVersion,
    sessionId: round.sessionId, startedAt: round.startedAt, completedAt: round.completedAt,
    score, total: complete.length, percentage: Math.round(score / complete.length * 10000) / 100, questions: complete};
}
export type CompletedRoundReview = NonNullable<ReturnType<typeof completedRoundReview>>;

/** Public summary deliberately omits participant, consent, session and receiver metadata. */
export function practiceSummary(review:CompletedRoundReview){return `${review.title}\n${review.score} / ${review.total} correct · ${review.percentage}%\nCompleted ${review.completedAt.slice(0,10)} · Browser practice`;}
