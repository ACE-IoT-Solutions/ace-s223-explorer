<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { initializeProject } from "./lib/project";
import LearnPage from "./components/LearnPage.vue";
import EditorPage from "./components/EditorPage.vue";
import GeneratedPage from "./components/GeneratedPage.vue";
import GlossaryPage from "./components/GlossaryPage.vue";
import QuizPage from "./components/QuizPage.vue";
import aceMark from "./assets/brand/ace-mark.svg";

type Route = "learn" | "editor" | "generated" | "glossary" | "quiz";
const nav: { id: Route; label: string }[] = [
  { id: "learn", label: "Learn" }, { id: "editor", label: "Editor" },
  { id: "generated", label: "Generated" }, { id: "glossary", label: "Glossary" },
  { id: "quiz", label: "Quiz" },
];
const route = ref<Route>("learn");
const routeLabel = computed(() => nav.find((n) => n.id === route.value)?.label ?? "Learn");
watch(route, (next) => { if (next === 'editor' || next === 'generated') void initializeProject(); });
function syncRoute() {
  const id = location.hash.slice(1).split("/")[0] as Route;
  route.value = nav.some((n) => n.id === id) ? id : "learn";
}
function skipToMain() { document.getElementById("main")?.focus({ preventScroll: false }); }
onMounted(() => { syncRoute(); window.addEventListener("hashchange", syncRoute); });
onUnmounted(() => window.removeEventListener("hashchange", syncRoute));
</script>

<template>
  <a class="skip-link" href="#main" @click.prevent="skipToMain">Skip to content</a>
  <header class="site-header">
    <a class="brand" href="#learn">
      <img :src="aceMark" alt="" aria-hidden="true" />
      <span><strong>S223 EXPLORER</strong><small>BY ACE IoT</small></span>
    </a>
    <span class="header-caption">SEMANTIC BUILDING SYSTEMS</span>
    <span class="status-pill">EXPLORER PREVIEW</span>
  </header>
  <nav class="main-nav" aria-label="Main navigation">
    <a v-for="item in nav" :key="item.id" :href="`#${item.id}`" :aria-current="route === item.id ? 'page' : undefined">{{ item.label }}</a>
  </nav>
  <main id="main" tabindex="-1" :aria-label="routeLabel">
    <LearnPage v-if="route === 'learn'" />
    <EditorPage v-else-if="route === 'editor'" />
    <GeneratedPage v-else-if="route === 'generated'" />
    <GlossaryPage v-else-if="route === 'glossary'" />
    <QuizPage v-else />
  </main>
  <footer class="site-footer"><span>ACE IoT · S223 Explorer</span><span>Learning content and generated outputs are clearly labeled by availability.</span></footer>
</template>
