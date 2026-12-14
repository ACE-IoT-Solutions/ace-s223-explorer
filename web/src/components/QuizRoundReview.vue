<script setup lang="ts">
import {AceBadge} from '../vendor/ace';
import type {CompletedRoundReview} from '../lib/quiz-review';
defineProps<{review:CompletedRoundReview}>();
</script>
<template>
 <section class="panel completed-review" aria-label="Completed round review"><h2>Review this round</h2><p>Revisit your answers and the explanations behind them.</p>
  <ol><li v-for="(question,index) in review.questions" :key="question.id" :data-question-id="question.id"><details><summary><AceBadge :tone="question.correct?'success':'warning'">{{question.correct?'Correct':'Review'}}</AceBadge><span>{{index+1}}. {{question.prompt}}</span></summary>
   <dl><div><dt>Your answer</dt><dd>{{question.selectedAnswer}}</dd></div><div><dt>Correct answer</dt><dd>{{question.correctAnswer}}</dd></div></dl><p>{{question.explanation}}</p>
   <nav v-if="question.lessons.length||question.sections.length" class="review-reading" :aria-label="`Related reading for question ${index+1}`"><strong>Revisit the lesson</strong><a v-for="lesson in question.lessons" :key="lesson.id" :href="lesson.href">{{lesson.title}}</a><a v-for="section in question.sections" :key="section.id" :href="section.href">{{section.title}}</a></nav>
   <div v-if="question.sources.length" class="source-list"><span class="source-label">BASIS &amp; SOURCES</span><a v-for="source in question.sources" :key="source.id" :href="source.url" target="_blank" rel="noopener">{{source.title}}<small> · {{source.basis}}</small></a></div>
  </details></li></ol>
 </section>
</template>
<style scoped>
.completed-review{margin:1.5rem 0;padding:clamp(1rem,3vw,2rem);min-width:0;overflow-wrap:anywhere}.completed-review h2{font-size:1.8rem;margin-bottom:.7rem}.completed-review ol{list-style:none;padding:0;margin:1rem 0 0}.completed-review li{border-top:1px solid var(--ace-border);padding:1rem 0}.completed-review summary{display:list-item;cursor:pointer;font-weight:600;line-height:1.6}.completed-review summary :deep(.ace-badge){margin-right:.7rem;vertical-align:middle}.completed-review dl{display:grid;gap:.8rem;margin:1rem 0}.completed-review dt{font-size:.8rem;font-weight:700;color:var(--ace-text-subtle)}.completed-review dd{margin:.25rem 0 0}.review-reading{display:grid;gap:.5rem;margin-top:1rem;font-size:.9rem}.source-list{margin-bottom:0}
</style>
