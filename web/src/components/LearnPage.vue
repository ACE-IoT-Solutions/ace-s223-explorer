<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { glossary, labs, lessons } from "../data/content";
import ContentText from "./ContentText.vue";

const completed = ref<string[]>([]);
const activeId = ref(lessons[0]?.id ?? "");
const lesson = computed(() => lessons.find((item) => item.id === activeId.value));
const storageMessage = ref("");
const termNames = new Map(glossary.map(term => [term.id, term.term]));
function syncLessonFromHash() {
  const requested = location.hash.split("/")[1];
  if (requested && lessons.some((item) => item.id === requested)) activeId.value = requested;
}
function selectLesson(id: string) { activeId.value = id; location.hash = `learn/${id}`; }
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
      <h1>Make building systems <em>understandable.</em></h1>
      <p>Explore a semantic model from equipment and connections through validation and generated views. Follow the reference model through each implemented stage and inspect the evidence behind its outputs.</p>
      <div class="actions"><a class="button primary" href="#editor">Open the model editor</a><a class="text-link" href="#glossary">Browse terminology</a></div>
    </div>
    <div class="hero-art" aria-label="Modeling workflow: project to S223 graph to generated views" role="img">
      <div class="node node-project"><b>PROJECT</b><span>Equipment · Ports</span></div><div class="flow-line"></div><div class="node node-graph"><b>S223 GRAPH</b><span>Connections · Properties</span></div><div class="flow-line"></div><div class="node node-view"><b>VIEWS</b><span>Brick · Graphics · Logic</span></div>
      <small>Authored model · pinned semantic validation · graph-derived views</small>
    </div>
  </section>
  <section class="content-section learning-section">
    <div class="section-heading"><div><span class="eyebrow">LEARN</span><h2>Lessons</h2><p>Progress is stored in this browser only.</p></div><div class="progress-chip">{{ completed.length }} / {{ lessons.length }} complete</div></div>
    <p v-if="storageMessage" class="notice" role="status">{{ storageMessage }}</p>
    <div v-if="lessons.length" class="lesson-layout">
      <aside class="lesson-list" aria-label="Lessons"><button v-for="item in lessons" :key="item.id" class="lesson-choice" :class="{ selected: activeId === item.id }" @click="selectLesson(item.id)"><span class="lesson-number">{{ String(lessons.indexOf(item) + 1).padStart(2, '0') }}</span><span>{{ item.title }}</span><span v-if="completed.includes(item.id)" class="complete-mark" aria-label="Complete">✓</span></button></aside>
      <article v-if="lesson" class="panel lesson-article"><span class="eyebrow">LESSON {{ String(lessons.indexOf(lesson) + 1).padStart(2, '0') }}</span><h3>{{ lesson.title }}</h3><p class="lead">{{ lesson.summary }}</p><section v-for="(section, index) in lesson.sections" :key="`${section.heading}-${index}`" class="lesson-block"><h4>{{ section.heading }}</h4><p v-for="(paragraph, p) in section.body" :key="p"><ContentText :text="paragraph" /></p><div v-if="section.termIds?.length" class="term-lessons"><span class="source-label">RELATED TERMS</span><a v-for="id in section.termIds" :key="id" :href="`#glossary/${id}`">{{ termNames.get(id) ?? id }}</a></div></section><div v-if="lesson.sources.length" class="source-list"><span class="source-label">BASIS & SOURCES</span><a v-for="source in lesson.sources" :key="source.title" :href="source.url" target="_blank" rel="noopener">{{ source.title }}<small v-if="source.basis"> · {{ source.basis }}</small></a></div><button class="button secondary" @click="toggleComplete(lesson.id)">{{ completed.includes(lesson.id) ? 'Mark incomplete' : 'Mark lesson complete' }}</button></article>
    </div>
    <div v-else class="empty-state panel"><span class="empty-icon">01</span><div><span class="eyebrow">CONTENT IN PREPARATION</span><h3>Lessons are being authored</h3><p>The lesson bank is not yet populated. The curriculum and source references will appear here when the learning content is ready.</p></div><a href="#glossary" class="text-link">Explore the glossary shell →</a></div>
  </section>
  <section class="content-section path-section"><span class="eyebrow">THE WORKFLOW</span><h2>From a model to useful views</h2><div class="workflow-grid"><article class="panel"><span class="step-index">01</span><h3>Describe the system</h3><p>Arrange equipment and connect compatible ports in a P&amp;ID style canvas.</p></article><article class="panel"><span class="step-index">02</span><h3>Validate the graph</h3><p>Review diagnostics attached to the project elements that need attention.</p></article><article class="panel"><span class="step-index">03</span><h3>Explore outputs</h3><p>Inspect graph-derived graphics, rules, control exports and supported physical simulation.</p></article></div></section>
  <section class="content-section labs-section"><div class="section-heading"><div><span class="eyebrow">GUIDED PRACTICE</span><h2>Labs</h2><p>Exercises connect the ideas in each lesson to a working project.</p></div></div><div v-if="labs.length" class="workflow-grid"><article v-for="lab in labs" :key="lab.id" class="panel lab-card"><span class="eyebrow">LAB</span><h3>{{ lab.title }}</h3><p>{{ lab.summary }}</p><h4>Objective</h4><p><ContentText :text="lab.objective" /></p><ol><li v-for="(step, i) in lab.steps" :key="i"><ContentText :text="step" /></li></ol><div v-if="lab.lessonIds.length" class="term-lessons"><span class="source-label">RELATED LESSONS</span><a v-for="id in lab.lessonIds" :key="id" :href="`#learn/${id}`">{{ id }}</a></div></article></div><div v-else class="empty-state panel"><span class="empty-icon">LAB</span><div><span class="eyebrow">CONTENT IN PREPARATION</span><h3>Guided labs are being authored</h3><p>Exercises will be tied to the lessons and reference project when the content bank is ready.</p></div></div></section>
</template>
