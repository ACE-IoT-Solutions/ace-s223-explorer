<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue';
import { AceBadge, AceButton, AceCheckbox, AceField, AceTextInput } from '../vendor/ace';
import { lessons, questions, questionBankVersion, quizTopicTitles } from '../data/content';
import { sourceCatalog } from '../data/sources';
import QuizRoundReview from './QuizRoundReview.vue';
import QuizResultActions from './QuizResultActions.vue';
import {completedRoundReview,practiceCounts} from '../lib/quiz-review';
import { completeRound, emptyProgress, participantMatches, PARTICIPANT_KEY, PROGRESS_KEY, recordAnswer,
  restoreProgress, resultPayload, roundQuestions, scoreRound, startRound, validEmail, filterQuestions, localParticipant, type Participant } from '../lib/quiz';
import { deliverResult, resultEndpoint } from '../lib/quiz-delivery';

const privacyPolicyUrl = 'https://www.privacypolicyonline.com/live.php?token=IuZqxCYZLiM2psa7Bf3mOhJ1tESPxPQU';
const endpoint = resultEndpoint(import.meta.env.VITE_QUIZ_RESULTS_ENDPOINT);
const storageMessage = ref('');
function read(key: string) { try { return localStorage.getItem(key); } catch { storageMessage.value = 'Progress cannot be saved on this device.'; return null; } }
function save(key: string, value: unknown) { try { localStorage.setItem(key, JSON.stringify(value)); } catch { storageMessage.value = 'Progress cannot be saved on this device.'; } }
function savedParticipant(): Participant | null {
  try { const candidate: unknown = JSON.parse(read(PARTICIPANT_KEY) ?? 'null'); return participantMatches(candidate, endpoint, privacyPolicyUrl) ? candidate : null; } catch { return null; }
}
const participant = ref(savedParticipant());
const email = ref(participant.value?.email ?? '');
const consent = ref(!!participant.value);
const progress = ref(restoreProgress(read(PROGRESS_KEY), questions, endpoint, privacyPolicyUrl));
const round = computed(() => progress.value.round);
const answerOrder = computed(() => round.value ? roundQuestions(round.value, questions) : []);
const question = computed(() => round.value ? answerOrder.value[round.value.index] : null);
const selected = computed({ get: () => round.value?.selected ?? null, set: (value: number | null) => { if (round.value) round.value.selected = value; } });
const submitted = computed(() => !!question.value && typeof round.value?.answers[question.value.id] === 'number');
const score = computed(() => round.value ? scoreRound(round.value, questions) : 0);
const questionSections = computed(() => (question.value?.sectionIds ?? []).flatMap(id => lessons.flatMap(lesson => lesson.sections.filter(section => section.id === id).map(section => ({ id, title: `${lesson.title}: ${section.heading}`, href: `#learn/${lesson.id}/${section.id}` })))));
const questionSources = computed(() => (question.value?.sourceIds ?? []).map(id => sourceCatalog[id]).filter(Boolean));
const counts = computed(() => practiceCounts(questions,progress.value.attempts));
const review = computed(() => completedRoundReview(round.value,questions,lessons,sourceCatalog));

const lessonFilter=ref(''),topicFilter=ref('');
const availableQuestions=computed(()=>filterQuestions(questions,{lessonId:lessonFilter.value,topic:topicFilter.value}));
const topics=computed(()=>[...new Set(questions.flatMap(question=>question.topic?[question.topic]:[]))]);
const gateReady = computed(() => availableQuestions.value.length>0 && (!endpoint || validEmail(email.value.trim()) && consent.value));
const pending = computed(() => round.value?.delivery.status === 'pending');
const questionHeading=ref<HTMLElement|null>(null),resultHeading=ref<HTMLElement|null>(null);
function focusRound(){void nextTick(()=>{if(round.value?.completedAt)resultHeading.value?.focus();else if(round.value)questionHeading.value?.focus();else document.getElementById(endpoint?'quiz-email':'quiz-start')?.focus()})}
onMounted(()=>{if(round.value)focusRound()});
watch(progress, value => save(PROGRESS_KEY, value), { deep: true });

function start() {
  if (!gateReady.value || !questions.length) return;
  const normalized = email.value.trim().toLowerCase();
  const now = new Date().toISOString();
  const previous = participant.value;
  const nextParticipant: Participant = !endpoint ? localParticipant() : previous?.email === normalized && participantMatches(previous, endpoint, privacyPolicyUrl)
    ? previous : { email: normalized, consentAt: now, privacyNoticeUrl: privacyPolicyUrl, endpoint };
  participant.value = nextParticipant; if(endpoint)save(PARTICIPANT_KEY, nextParticipant);
  progress.value.round = startRound(questions, progress.value, nextParticipant, questionBankVersion, crypto.randomUUID(), now, Math.random, {lessonId:lessonFilter.value,topic:topicFilter.value});
  focusRound();
}
function submitAnswer() {
  if (selected.value !== null) recordAnswer(progress.value, questions, selected.value, new Date().toISOString());
}
function next() {
  if (!submitted.value || !round.value) return;
  if (round.value.index + 1 < answerOrder.value.length) { round.value.index++; round.value.selected = null; }
  else if (completeRound(progress.value, questions, new Date().toISOString())) void submitResult();
  focusRound();
}
async function submitResult() {
  const current = round.value;
  if (!endpoint || !current?.completedAt || pending.value || current.delivery.status === 'confirmed') return;
  if (!participantMatches(current.participant, endpoint, privacyPolicyUrl)) return;
  current.delivery = { status: 'pending', message: 'Confirming results storage…' };
  const delivery = await deliverResult(endpoint, resultPayload(current, questions, location.href));
  if (round.value?.sessionId === current.sessionId) round.value.delivery = delivery;
}
function anotherRound() { progress.value.round = null; focusRound(); }
function changeEmail() {
  if (pending.value) return;
  participant.value = null; email.value = ''; consent.value = false; progress.value.round = null;
  try { localStorage.removeItem(PARTICIPANT_KEY); } catch { storageMessage.value = 'The saved participant could not be removed.'; }
  focusRound();
}
function resetProgress() { if (!pending.value) {progress.value = emptyProgress();focusRound();} }
</script>

<template>
  <section class="page-intro"><span class="eyebrow">PRACTICE</span><h1>Knowledge check</h1><p>Choose a lesson, a topic or the whole bank. Each round draws up to 15 questions, prioritizing unseen material and answers to revisit.</p></section>
  <section class="content-section quiz-section">
    <p v-if="storageMessage" role="status">{{ storageMessage }}</p>
    <section class="panel quiz-progress" aria-label="Practice progress"><h2>Your browser progress</h2><p>{{ counts.seen }} / {{ questions.length }} questions attempted · {{ counts.latestCorrect }} / {{ questions.length }} answered correctly on the latest attempt.</p><p>{{counts.everCorrect}} / {{questions.length}} answered correctly at least once at the current revision.</p><p class="muted">Counts use current question revisions. This browser history is practice progress, not a verified personal transcript.</p><div class="quiz-tools"><AceButton v-if="endpoint" variant="ghost" :disabled="pending" @click="changeEmail">Change email</AceButton><AceButton variant="ghost" :disabled="pending" @click="resetProgress">Reset quiz progress</AceButton></div></section>
    <div v-if="!questions.length" class="empty-state panel"><h2>No practice questions are available</h2></div>
    <div v-else-if="round?.completedAt" class="panel quiz-gate"><span class="eyebrow">ROUND COMPLETE</span><h2 ref="resultHeading" tabindex="-1">You scored {{ score }} / {{ answerOrder.length }}</h2><p role="status">{{ round.delivery.message }}</p><p v-if="endpoint && round.delivery.status !== 'confirmed'">Request ID: {{ round.sessionId }}</p><QuizResultActions v-if="review" :review="review" /><div class="quiz-tools"><AceButton v-if="endpoint && round.delivery.status === 'unconfirmed'" variant="secondary" @click="submitResult">Retry result submission</AceButton><AceButton :disabled="pending" @click="anotherRound">Start another round</AceButton></div></div>
    <form v-else-if="!round" class="panel quiz-gate" @submit.prevent="start"><span class="eyebrow">BEFORE YOU BEGIN</span><h2>Start a practice round</h2><p v-if="endpoint">Your email and consent stay in this browser until you finish a round. The completed result will be sent to the quiz results service.</p><p v-else>Start in one click. Practice stays in this browser, with no email or consent form.</p><div class="quiz-filters"><AceField for="quiz-lesson" label="Practice lesson"><select id="quiz-lesson" v-model="lessonFilter"><option value="">All lessons</option><option v-for="lesson in lessons" :key="lesson.id" :value="lesson.id">{{lesson.title}}</option></select></AceField><AceField for="quiz-topic" label="Practice topic"><select id="quiz-topic" v-model="topicFilter"><option value="">All topics</option><option v-for="topic in topics" :key="topic" :value="topic">{{quizTopicTitles[topic]??topic}}</option></select></AceField></div><p role="status">{{availableQuestions.length}} questions match this selection.</p><AceField v-if="endpoint" for="quiz-email" label="Email address" class="quiz-email"><AceTextInput id="quiz-email" v-model="email" type="email" required autocomplete="email" placeholder="you@example.com" /></AceField><AceCheckbox v-if="endpoint" v-model="consent" class="quiz-consent"><span>I consent to storing my email and practice progress in this browser<span v-if="endpoint"> and sending completed rounds to the quiz results service</span>. Read the <a :href="privacyPolicyUrl" target="_blank" rel="noopener noreferrer">privacy policy</a>.</span></AceCheckbox><AceButton id="quiz-start" type="submit" :disabled="!gateReady">{{endpoint ? 'Start quiz' : 'Start practice'}}</AceButton></form>
    <article v-else-if="question" class="panel question-card"><div class="question-meta"><span class="eyebrow">QUESTION {{ round.index + 1 }} OF {{ answerOrder.length }}</span><AceBadge tone="info" class="quiz-score">Score {{ score }}</AceBadge></div><p v-if="question.topic || question.difficulty" class="question-tags"><AceBadge v-if="question.topic" tone="info">{{ quizTopicTitles[question.topic] ?? question.topic }}</AceBadge><AceBadge v-if="question.difficulty">{{ question.difficulty }}</AceBadge></p><h2 ref="questionHeading" tabindex="-1">{{ question.prompt }}</h2><pre v-if="question.turtle" class="question-turtle" aria-label="Question Turtle graph"><code>{{question.turtle}}</code></pre><fieldset :disabled="submitted"><legend>Choose one answer</legend><label v-for="(choice, choiceIndex) in question.choices" :key="choiceIndex" class="quiz-answer" :class="{ correct: submitted && choiceIndex === question.correctIndex, incorrect: submitted && selected === choiceIndex && choiceIndex !== question.correctIndex }"><input v-model="selected" type="radio" name="quiz-answer" :value="choiceIndex" /><span>{{ choice }}</span><AceBadge v-if="submitted && choiceIndex === question.correctIndex" tone="success">Correct</AceBadge><AceBadge v-else-if="submitted && selected === choiceIndex" tone="danger">Selected</AceBadge></label></fieldset><div v-if="submitted" class="quiz-feedback" role="status"><AceBadge :tone="selected === question.correctIndex ? 'success' : 'warning'">{{ selected === question.correctIndex ? 'Correct' : 'Review this answer' }}</AceBadge><p>{{ question.explanation }}</p><div v-if="questionSections.length" class="question-reading"><span class="source-label">REVISIT THE EXPLANATION</span><a v-for="section in questionSections" :key="section.id" :href="section.href">{{ section.title }}</a></div><div v-if="questionSources.length" class="source-list"><span class="source-label">BASIS &amp; SOURCES</span><a v-for="source in questionSources" :key="source.url" :href="source.url" target="_blank" rel="noopener">{{ source.title }}<small> · {{ source.basis }}</small></a></div></div><div class="quiz-actions"><AceButton v-if="!submitted" :disabled="selected === null" @click="submitAnswer">Check answer</AceButton><AceButton v-else @click="next">{{ round.index + 1 === answerOrder.length ? 'Finish round' : 'Next question' }}</AceButton></div></article>
    <QuizRoundReview v-if="review" :review="review" />
    <section v-if="progress.history.length" class="panel quiz-history" aria-label="Round history"><h2>Round history</h2><ol><li v-for="entry in progress.history" :key="entry.sessionId"><time :datetime="entry.completedAt">{{ new Date(entry.completedAt).toLocaleString() }}</time><span>{{ entry.score }} / {{ entry.total }} · Bank {{ entry.bankVersion }}</span></li></ol></section>
  </section>
</template>

<style scoped>
.quiz-filters{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:1rem}.quiz-filters select{width:100%}.quiz-progress,.quiz-history{padding:1.5rem}.quiz-progress h2,.quiz-history h2{margin-top:0}.quiz-tools{display:flex;gap:.75rem;flex-wrap:wrap}.quiz-history ol{padding-left:1.25rem}.quiz-history li{padding:.6rem 0;display:flex;gap:1rem;flex-wrap:wrap}.quiz-gate p{overflow-wrap:anywhere}.muted{color:var(--ace-text-muted)}
.question-turtle{padding:16px;background:var(--ace-bg);border:1px solid var(--ace-border);border-radius:8px;overflow:auto;white-space:pre;font:14px/1.6 var(--ace-font-mono,monospace)}
</style>

<style scoped>
.question-tags{display:flex;flex-wrap:wrap;gap:8px;margin:20px 0 0;font-size:14px;color:var(--ace-text-muted)}.question-tags :deep(.ace-badge:last-child){text-transform:capitalize}.question-reading{display:grid;gap:8px;margin-top:16px;font-size:14px;overflow-wrap:anywhere}
.question-turtle{padding:16px;background:var(--ace-bg);border:1px solid var(--ace-border);border-radius:8px;overflow:auto;white-space:pre;font:14px/1.6 var(--ace-font-mono,monospace)}
</style>

<style scoped>
.question-card{min-width:0;overflow-wrap:anywhere}.question-card .source-list{min-width:0}.quiz-feedback{padding:1rem;margin:1rem 0;background:var(--ace-bg-soft);border:1px solid var(--ace-border);border-radius:var(--ace-radius-md)}.quiz-feedback p{margin:.5rem 0}.quiz-email,.quiz-consent{margin:1.2rem 0}.quiz-consent{display:flex}.quiz-tools,.quiz-actions,.question-meta{flex-wrap:wrap}.quiz-score{white-space:nowrap}
.quiz-answer{display:grid;grid-template-columns:1.25rem minmax(0,1fr) auto;align-items:start;gap:.75rem;padding:.85rem;border:1px solid var(--ace-control-border);border-radius:var(--ace-radius-md);margin:.5rem 0;color:var(--ace-text);background:var(--ace-control-bg);cursor:pointer;line-height:1.5}
.quiz-answer input{accent-color:var(--ace-primary);margin-top:.3rem}.quiz-answer>span{min-width:0;overflow-wrap:anywhere}.quiz-answer :deep(.ace-badge){margin-left:auto}
.quiz-answer:focus-within{outline:2px solid var(--ace-focus-border);outline-offset:3px}.quiz-answer:has(input:checked){border-color:var(--ace-secondary)}.quiz-answer.correct{border-color:var(--ace-success-border);background:var(--ace-success-soft)}.quiz-answer.incorrect{border-color:var(--ace-danger-border);background:var(--ace-danger-soft)}
fieldset:disabled .quiz-answer{cursor:default}@media(max-width:480px){.quiz-answer{grid-template-columns:1.25rem minmax(0,1fr)}.quiz-answer :deep(.ace-badge){grid-column:2;justify-self:end}}
.question-turtle{padding:16px;background:var(--ace-bg);border:1px solid var(--ace-border);border-radius:8px;overflow:auto;white-space:pre;font:14px/1.6 var(--ace-font-mono,monospace)}
</style>
