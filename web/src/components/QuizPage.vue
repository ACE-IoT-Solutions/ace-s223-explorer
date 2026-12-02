<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { questions, questionBankVersion } from '../data/content';
import { sourceCatalog } from '../data/sources';
import { completeRound, emptyProgress, participantMatches, PARTICIPANT_KEY, PROGRESS_KEY, recordAnswer,
  restoreProgress, resultPayload, roundQuestions, scoreRound, startRound, validEmail, type Participant } from '../lib/quiz';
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
const questionSources = computed(() => (question.value?.sourceIds ?? []).map(id => sourceCatalog[id]).filter(Boolean));
const mastered = computed(() => questions.filter(q => progress.value.attempts[q.id]?.revision === q.revision && progress.value.attempts[q.id].lastCorrect).length);
const seen = computed(() => questions.filter(q => progress.value.attempts[q.id]?.revision === q.revision).length);
const gateReady = computed(() => validEmail(email.value.trim()) && consent.value);
const pending = computed(() => round.value?.delivery.status === 'pending');
watch(progress, value => save(PROGRESS_KEY, value), { deep: true });

function start() {
  if (!gateReady.value || !questions.length) return;
  const normalized = email.value.trim().toLowerCase();
  const now = new Date().toISOString();
  const previous = participant.value;
  const nextParticipant: Participant = previous?.email === normalized && participantMatches(previous, endpoint, privacyPolicyUrl)
    ? previous : { email: normalized, consentAt: now, privacyNoticeUrl: privacyPolicyUrl, endpoint };
  participant.value = nextParticipant; save(PARTICIPANT_KEY, nextParticipant);
  progress.value.round = startRound(questions, progress.value, nextParticipant, questionBankVersion, crypto.randomUUID(), now);
}
function submitAnswer() {
  if (selected.value !== null) recordAnswer(progress.value, questions, selected.value, new Date().toISOString());
}
function next() {
  if (!submitted.value || !round.value) return;
  if (round.value.index + 1 < answerOrder.value.length) { round.value.index++; round.value.selected = null; }
  else if (completeRound(progress.value, questions, new Date().toISOString())) void submitResult();
}
async function submitResult() {
  const current = round.value;
  if (!endpoint || !current?.completedAt || pending.value || current.delivery.status === 'confirmed') return;
  if (!participantMatches(current.participant, endpoint, privacyPolicyUrl)) return;
  current.delivery = { status: 'pending', message: 'Confirming results storage…' };
  const delivery = await deliverResult(endpoint, resultPayload(current, questions, location.href));
  if (round.value?.sessionId === current.sessionId) round.value.delivery = delivery;
}
function anotherRound() { progress.value.round = null; }
function changeEmail() {
  if (pending.value) return;
  participant.value = null; email.value = ''; consent.value = false; progress.value.round = null;
  try { localStorage.removeItem(PARTICIPANT_KEY); } catch { storageMessage.value = 'The saved participant could not be removed.'; }
}
function resetProgress() { if (!pending.value) progress.value = emptyProgress(); }
</script>

<template>
  <section class="page-intro"><span class="eyebrow">PRACTICE</span><h1>Knowledge check</h1><p>Rounds draw up to 15 questions from all {{ questions.length }} reviewed questions, prioritizing unseen material and answers to revisit.</p></section>
  <section class="content-section quiz-section">
    <p v-if="storageMessage" role="status">{{ storageMessage }}</p>
    <section class="panel quiz-progress" aria-label="Practice progress"><h2>Your browser progress</h2><p>{{ seen }} / {{ questions.length }} questions attempted · {{ mastered }} / {{ questions.length }} answered correctly on the latest attempt.</p><p class="muted">Counts use current question revisions. This browser history is practice progress, not a verified personal transcript.</p><div class="quiz-tools"><button class="button" :disabled="pending" @click="changeEmail">Change email</button><button class="button" :disabled="pending" @click="resetProgress">Reset quiz progress</button></div></section>
    <div v-if="!questions.length" class="empty-state panel"><h2>No practice questions are available</h2></div>
    <div v-else-if="round?.completedAt" class="panel quiz-gate"><span class="eyebrow">ROUND COMPLETE</span><h2>You scored {{ score }} / {{ answerOrder.length }}</h2><p role="status">{{ round.delivery.message }}</p><p v-if="endpoint && round.delivery.status !== 'confirmed'">Request ID: {{ round.sessionId }}</p><div class="quiz-tools"><button v-if="endpoint && round.delivery.status === 'unconfirmed'" class="button" @click="submitResult">Retry result submission</button><button class="button primary" :disabled="pending" @click="anotherRound">Start another round</button></div></div>
    <form v-else-if="!round" class="panel quiz-gate" @submit.prevent="start"><span class="eyebrow">BEFORE YOU BEGIN</span><h2>Start a practice round</h2><p v-if="endpoint">Your email and consent stay in this browser until you finish a round. The completed result will be sent to the quiz results service.</p><p v-else>Practice stays in this browser. Your email identifies this browser session and is not transmitted.</p><label class="field-label">Email address<input v-model="email" type="email" required autocomplete="email" placeholder="you@example.com" /></label><label class="consent-label"><input v-model="consent" type="checkbox" /><span>I consent to storing my email and practice progress in this browser<span v-if="endpoint"> and sending completed rounds to the quiz results service</span>. Read the <a :href="privacyPolicyUrl" target="_blank" rel="noopener noreferrer">privacy policy</a>.</span></label><button class="button primary" type="submit" :disabled="!gateReady">Start quiz</button></form>
    <article v-else-if="question" class="panel question-card"><div class="question-meta"><span class="eyebrow">QUESTION {{ round.index + 1 }} OF {{ answerOrder.length }}</span><span class="progress-chip">Score {{ score }}</span></div><h2>{{ question.prompt }}</h2><fieldset :disabled="submitted"><legend>Choose one answer</legend><label v-for="(choice, choiceIndex) in question.choices" :key="choiceIndex" class="answer-choice" :class="{ correct: submitted && choiceIndex === question.correctIndex, incorrect: submitted && selected === choiceIndex && choiceIndex !== question.correctIndex }"><input v-model="selected" type="radio" :value="choiceIndex" /><span>{{ choice }}</span><b v-if="submitted && choiceIndex === question.correctIndex">Correct</b><b v-else-if="submitted && selected === choiceIndex">Selected</b></label></fieldset><div v-if="submitted" class="answer-feedback" role="status"><strong>{{ selected === question.correctIndex ? 'Correct' : 'Review this answer' }}</strong><p>{{ question.explanation }}</p><div v-if="questionSources.length" class="source-list"><span class="source-label">BASIS &amp; SOURCES</span><a v-for="source in questionSources" :key="source.url" :href="source.url" target="_blank" rel="noopener">{{ source.title }}<small> · {{ source.basis }}</small></a></div></div><div class="quiz-actions"><button v-if="!submitted" class="button primary" :disabled="selected === null" @click="submitAnswer">Check answer</button><button v-else class="button primary" @click="next">{{ round.index + 1 === answerOrder.length ? 'Finish round' : 'Next question' }}</button></div></article>
    <section v-if="progress.history.length" class="panel quiz-history" aria-label="Round history"><h2>Round history</h2><ol><li v-for="entry in progress.history" :key="entry.sessionId"><time :datetime="entry.completedAt">{{ new Date(entry.completedAt).toLocaleString() }}</time><span>{{ entry.score }} / {{ entry.total }} · Bank {{ entry.bankVersion }}</span></li></ol></section>
  </section>
</template>

<style scoped>
.quiz-progress,.quiz-history{padding:1.5rem}.quiz-progress h2,.quiz-history h2{margin-top:0}.quiz-tools{display:flex;gap:.75rem;flex-wrap:wrap}.quiz-history ol{padding-left:1.25rem}.quiz-history li{padding:.6rem 0;display:flex;gap:1rem;flex-wrap:wrap}.quiz-gate p{overflow-wrap:anywhere}.muted{color:var(--text-muted,#a5acb8)}
</style>
