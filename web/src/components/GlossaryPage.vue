<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref } from "vue";
import { AceField, AceTextInput } from "../vendor/ace";
import { glossary, lessons } from "../data/content";
const query = ref("");
const filtered = computed(() => glossary.filter((item) => `${item.term} ${item.definition}`.toLowerCase().includes(query.value.toLowerCase().trim())));
async function syncTermFromHash() {
  const id = location.hash.split("/")[1];
  const term = glossary.find(item => item.id === id);
  if (!term) return;
  query.value = term.term;
  await nextTick();
  document.getElementById(`term-${term.id}`)?.focus();
}
onMounted(() => { void syncTermFromHash(); window.addEventListener("hashchange", syncTermFromHash); });
onUnmounted(() => window.removeEventListener("hashchange", syncTermFromHash));
</script>

<template>
  <section class="page-intro"><span class="eyebrow">REFERENCE</span><h1>Glossary</h1><p>Search the terms used throughout the learning portal.</p><AceField for="glossary-query" label="Search terms" class="glossary-search"><AceTextInput id="glossary-query" v-model="query" type="search" placeholder="Try a term or definition" autocomplete="off" /></AceField></section>
  <section class="content-section"><div v-if="filtered.length" class="glossary-grid"><article v-for="term in filtered" :id="`term-${term.id}`" :key="term.id" tabindex="-1" class="panel glossary-card"><h2>{{ term.term }}</h2><p>{{ term.definition }}</p><div v-if="term.lessonIds.length" class="term-lessons"><span class="source-label">RELATED LESSONS</span><a v-for="id in term.lessonIds" :key="id" :href="`#learn/${id}`">{{ lessons.find(lesson => lesson.id === id)?.title ?? id }}</a></div></article></div><div v-else class="empty-state panel"><span class="empty-icon">Aa</span><div><span class="eyebrow">{{ glossary.length ? 'NO MATCHES' : 'CONTENT IN PREPARATION' }}</span><h3>{{ glossary.length ? 'No terms found' : 'Glossary terms are being prepared' }}</h3><p>{{ glossary.length ? 'Try a shorter or different search.' : 'The glossary bank is not yet populated. Definitions will be added with their lesson relationships and source basis.' }}</p></div></div></section>
</template>

<style scoped>
.glossary-search { max-width: 35rem; margin-top: 1.6rem; }
</style>
