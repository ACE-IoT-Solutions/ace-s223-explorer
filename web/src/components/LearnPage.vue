<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import { AceBadge, AceButton } from "../vendor/ace";
import { labs, lessons } from "../data/content";
import ContentText from "./ContentText.vue";
import {layerHref} from '../data/layer-learning';
import ModelWorkflow from "./ModelWorkflow.vue";
import LessonSectionContent from "./LessonSectionContent.vue";

const publicBase = import.meta.env.BASE_URL;
const completed = ref<string[]>([]);
const activeId = ref(lessons[0]?.id ?? "");
const lesson = computed(() => lessons.find((item) => item.id === activeId.value));
const nextLesson = computed(() => lesson.value ? lessons[lessons.indexOf(lesson.value) + 1] : undefined);
const storageMessage = ref("");
function syncLessonFromHash() {
  const parts=location.hash.split("/");
  if(parts[1]==='lab'){void nextTick(()=>document.getElementById(parts[3]?`${parts[2]}-${parts[3]}`:parts[2]!)?.scrollIntoView({block:'start'}));return}
  const requested = parts[1];
  if (requested && lessons.some((item) => item.id === requested)) activeId.value = requested;
  const sectionId = location.hash.split("/")[2];
  if (sectionId) void nextTick(() => document.getElementById(sectionId)?.scrollIntoView({ block: "start" }));
}
function selectLesson(id: string) { activeId.value = id; location.hash = `learn/${id}`; void nextTick(() => { const heading=document.querySelector<HTMLElement>(".lesson-article h3"); heading?.focus(); heading?.scrollIntoView({block:"start"}); }); }
watch(completed, (value) => {
  try { localStorage.setItem("ace-s223-progress-v1", JSON.stringify(value)); storageMessage.value = ""; }
  catch { storageMessage.value = "Progress could not be saved in this browser."; }
}, { deep: true });
onMounted(() => {
  syncLessonFromHash();
  window.addEventListener("hashchange", syncLessonFromHash);
  try {
    const saved: unknown = JSON.parse(localStorage.getItem("ace-s223-progress-v1") ?? "[]");
    if (Array.isArray(saved)) completed.value = [...new Set(saved.filter((id): id is string => typeof id === "string" && lessons.some((item) => item.id === id)))];
  } catch { storageMessage.value = "Saved progress could not be read. You can still use the lessons."; }
});
onUnmounted(() => window.removeEventListener("hashchange", syncLessonFromHash));
function toggleComplete(id: string) {
  completed.value = completed.value.includes(id) ? completed.value.filter((x) => x !== id) : [...completed.value, id];
}
</script>

<template>
  <section class="hero">
    <div class="hero-copy">
      <span class="eyebrow">A PRACTICAL INTRODUCTION TO ASHRAE STANDARD 223</span>
      <h1>One model. <em>Many uses.</em></h1>
      <p>Build one S223 model to drive simulation, control, HMI and analytics, reusing supplied settings and providing only missing inputs. Follow one supply-air temperature Property through every use.</p>
      <div class="actions"><AceButton :href="layerHref('hmi')" size="lg">Explore the model and layers</AceButton><AceButton :href="`${layerHref('hmi')}&tour=layers`" variant="secondary">Take the layers tour</AceButton><AceButton href="#glossary" variant="link">Browse terminology</AceButton></div>
    </div>
    <ModelWorkflow />
  </section>
  <section class="content-section learning-section">
    <div class="section-heading"><div><span class="eyebrow">LEARN</span><h2>Lessons</h2><p>Your progress is saved in this browser.</p></div><AceBadge tone="info" class="learning-progress">{{ completed.length }} / {{ lessons.length }} complete</AceBadge></div>
    <p v-if="storageMessage" class="notice" role="status">{{ storageMessage }}</p>
    <div v-if="lessons.length" class="lesson-layout">
      <aside class="lesson-list" aria-label="Lessons"><AceButton v-for="item in lessons" :key="item.id" class="lesson-choice" :variant="activeId === item.id ? 'secondary' : 'ghost'" :aria-current="activeId === item.id ? 'page' : undefined" @click="selectLesson(item.id)"><span class="lesson-number">{{ String(lessons.indexOf(item) + 1).padStart(2, '0') }}</span><span>{{ item.title }}</span><span v-if="completed.includes(item.id)" class="complete-mark" aria-label="Complete">✓</span></AceButton></aside>
      <article v-if="lesson" class="panel lesson-article"><span class="eyebrow">LESSON {{ String(lessons.indexOf(lesson) + 1).padStart(2, '0') }}</span><h3 tabindex="-1">{{ lesson.title }}</h3><p class="lead">{{ lesson.summary }}</p><LessonSectionContent v-for="section in lesson.sections" :key="section.id" :section="section" :lesson-id="lesson.id" /><aside v-if="lesson.takeaways?.length" class="lesson-takeaways"><h4>Take away</h4><ul><li v-for="item in lesson.takeaways" :key="item">{{item}}</li></ul></aside><div v-if="lesson.sources.length" class="source-list"><span class="source-label">BASIS & SOURCES</span><a v-for="source in lesson.sources" :key="source.title" :href="source.url" target="_blank" rel="noopener">{{ source.title }}<small v-if="source.basis"> · {{ source.basis }}</small></a></div><div class="lesson-actions"><AceButton variant="secondary" @click="toggleComplete(lesson.id)">{{ completed.includes(lesson.id) ? 'Mark incomplete' : 'Mark lesson complete' }}</AceButton><AceButton v-if="nextLesson" @click="selectLesson(nextLesson.id)">Next lesson: {{nextLesson.title}}</AceButton><AceButton v-else href="#quiz">Practice with the quiz</AceButton></div></article>
    </div>
    <div v-else class="empty-state panel"><span class="empty-icon">01</span><div><span class="eyebrow">CONTENT IN PREPARATION</span><h3>Lessons are being authored</h3><p>The lesson bank is not yet populated. The curriculum and source references will appear here when the learning content is ready.</p></div><a href="#glossary" class="text-link">Explore the glossary shell →</a></div>
  </section>
  <section class="content-section path-section"><span class="eyebrow">THE WORKFLOW</span><h2>Change one fact, follow its effects</h2><div class="workflow-grid"><article class="panel"><span class="step-index">01</span><h3>Describe the system</h3><p>Identify equipment, interfaces and Properties with stable graph identities.</p></article><article class="panel"><span class="step-index">02</span><h3>Validate the graph</h3><p>Follow asserted and inferred relationships to understand what each layer can read.</p></article><article class="panel"><span class="step-index">03</span><h3>Explore outputs</h3><p>Select a Property, visit its layers, then change the model or one layer’s context and compare the result.</p></article></div></section>
  <p class="learning-scope-note">Scope: these educational models and source-checked examples support exploration; installed-system calibration, commissioning and practitioner acceptance use their own evidence.</p>
  <section class="content-section labs-section"><div class="section-heading"><div><span class="eyebrow">GUIDED PRACTICE</span><h2>Labs</h2><p>Exercises connect the ideas in each lesson to a working project.</p></div></div><div v-if="labs.length" class="workflow-grid"><article v-for="lab in [...labs.filter(item=>!item.comparison),...labs.filter(item=>item.comparison)]" :key="lab.id" class="panel lab-card" :id="lab.id"><span class="eyebrow">{{lab.comparison?'OPTIONAL COMPARISON':'RUNNING-MODEL LAB'}}</span><h3>{{ lab.title }}</h3><p>{{ lab.summary }}</p><h4>Objective</h4><p><ContentText :text="lab.objective" /></p><div v-if="lab.resources?.length" class="lab-resources"><AceButton v-for="resource in lab.resources" :key="resource.href" :href="resource.href.startsWith('#') ? resource.href : `${publicBase}${resource.href}`" :target="resource.href.startsWith('#') ? undefined : '_blank'" :rel="resource.href.startsWith('#') ? undefined : 'noopener'" :download="resource.download || undefined" variant="secondary" size="sm">{{ resource.label }}</AceButton></div><ol><li v-for="(step, i) in lab.steps" :key="i" :id="`${lab.id}-step-${i+1}`"><ContentText :text="step" /></li></ol><div v-if="lab.lessonIds.length" class="term-lessons"><span class="source-label">RELATED LESSONS</span><a v-for="id in lab.lessonIds" :key="id" :href="`#learn/${id}`">{{ lessons.find(lesson => lesson.id === id)?.title ?? id }}</a></div></article></div><div v-else class="empty-state panel"><span class="empty-icon">LAB</span><div><span class="eyebrow">CONTENT IN PREPARATION</span><h3>Guided labs are being authored</h3><p>Exercises will be tied to the lessons and reference project when the content bank is ready.</p></div></div></section>
</template>

<style scoped>
.learning-scope-note{padding:0 2rem;max-width:80ch;color:var(--ace-text-muted);font-size:14px;line-height:1.6}
.lesson-article { min-width: 0; overflow-wrap: anywhere; }
.lesson-article h3 { scroll-margin-top:5rem; }
.lesson-choice { width: 100%; text-align: left; white-space: normal; }
.lesson-choice :deep(> span:last-child) { display: grid; grid-template-columns: 2rem minmax(0,1fr) 1rem; align-items: center; gap: .5rem; width: 100%; line-height: 1.4; }
.complete-mark { color: var(--ace-success-text); }
.lab-resources { display:flex;flex-wrap:wrap;gap:.5rem;margin:1rem 0; }
.lab-resources :deep(.ace-button) { white-space:normal;text-align:left;line-height:1.4; }
.lesson-actions { display:flex;flex-wrap:wrap;gap:.75rem;margin-top:1.5rem; }.lesson-actions :deep(.ace-button){white-space:normal;text-align:left;line-height:1.4}
</style>
