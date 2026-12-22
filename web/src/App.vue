<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import {loadNamedExample,loadPublishedExample} from "./lib/project-examples";
import {learningReturn,readLearningReturn} from "./lib/learning-navigation";
import {selectSource} from "./lib/layers";
import { initializeProject,focusTarget } from "./lib/project";
import LearnPage from "./components/LearnPage.vue";
import WorkspacePage from "./components/WorkspacePage.vue";
import {activeLayer,layerOrder,type LayerId} from "./lib/layers";
import GlossaryPage from "./components/GlossaryPage.vue";
import QuizPage from "./components/QuizPage.vue";
import SupportedSubsetPage from "./components/SupportedSubsetPage.vue";
import ValidationPage from "./components/ValidationPage.vue";
import { AceBadge, AceField } from "./vendor/ace";
import aceMark from "./assets/brand/ace-mark.svg";

type Route = "learn" | "workspace" | "editor" | "generated" | "glossary" | "quiz" | "supported" | "validation";
const nav: { id: Route; label: string }[] = [
  { id: "learn", label: "Learn" }, { id: "workspace", label: "Workspace" }, { id: "glossary", label: "Glossary" },
  { id: "quiz", label: "Quiz" }, { id: "supported", label: "Supported subset" }, { id: "validation", label: "Validation" },
];
const route = ref<Route>("learn");
const appearance = ref(document.documentElement.dataset.aceAppearance ?? 'system');
function changeAppearance(event: Event) {
  appearance.value = (event.target as HTMLSelectElement).value;
  window.dispatchEvent(new CustomEvent('ace-appearance-change', { detail: appearance.value }));
}
const isWorkspace=computed(()=>["workspace","editor","generated"].includes(route.value));
const routeLabel = computed(() => isWorkspace.value?"Workspace":nav.find((n) => n.id === route.value)?.label ?? "Learn");
watch(route, (next) => { if (['workspace','editor','generated'].includes(next)) void initializeProject(); });
let navigationEpoch=0;
async function syncRoute() {
  const token=++navigationEpoch;
  const [path='',query='']=location.hash.slice(1).split('?'),parts=path.split('/'),id=parts[0] as Route;
  route.value = nav.some(item=>item.id===id)||id==='editor'||id==='generated'?id:'learn';
  const params=new URLSearchParams(query);
  const layer=params.get('layer');if(layer&&layerOrder.includes(layer as LayerId))activeLayer.value=layer as LayerId;
  if(['workspace','editor','generated'].includes(id)&&parts[1]==='example'&&parts[2]){const loaded=await loadNamedExample(parts[2],!!params.get('return'));if(token!==navigationEpoch)return;if(!loaded){history.replaceState(null,'',`${location.pathname}${location.search}#workspace?layer=${activeLayer.value}`);return}}
  if(token!==navigationEpoch)return;
  if(['workspace','editor','generated'].includes(id)){learningReturn.value=readLearningReturn(params.get('return'));const selected=params.get('select');if(selected){selectSource(selected);focusTarget.value=selected}}
  if(['workspace','editor','generated'].includes(id)&&parts[1]==='published'&&parts[2]==='open223-vav')void loadPublishedExample();
}

function skipToMain() { document.getElementById("main")?.focus({ preventScroll: false }); }
onMounted(() => { syncRoute(); window.addEventListener("hashchange", syncRoute); });
onUnmounted(() => window.removeEventListener("hashchange", syncRoute));
</script>

<template>
  <a class="skip-link" href="#main" @click.prevent="skipToMain">Skip to content</a>
  <header class="site-header" :class="{'editor-header':isWorkspace}">
    <a class="brand" href="#learn">
      <img :src="aceMark" alt="" aria-hidden="true" />
      <span><strong>S223 EXPLORER</strong><small>BY ACE IoT</small></span>
    </a>
    <span class="header-caption">SEMANTIC BUILDING SYSTEMS</span>
    <AceField for="appearance" label="Appearance" class="appearance-field"><select id="appearance" :value="appearance" @change="changeAppearance"><option value="system">System</option><option value="light">Light</option><option value="dark">Dark</option></select></AceField>
    <AceBadge tone="info">EXPLORER PREVIEW</AceBadge>
  </header>
  <nav class="main-nav" :class="{'editor-nav':isWorkspace}" aria-label="Main navigation">
    <a v-for="item in nav" :key="item.id" :href="`#${item.id}`" :aria-current="(route===item.id||item.id==='workspace'&&isWorkspace) ? 'page' : undefined">{{ item.label }}</a>
  </nav>
  <main id="main" tabindex="-1" :aria-label="routeLabel">
    <LearnPage v-if="route === 'learn'" />
    <WorkspacePage v-else-if="isWorkspace" />
    <GlossaryPage v-else-if="route === 'glossary'" />
    <QuizPage v-else-if="route === 'quiz'" /><SupportedSubsetPage v-else-if="route === 'supported'" /><ValidationPage v-else />
  </main>
  <footer v-if="!isWorkspace" class="site-footer"><span>ACE IoT · S223 Explorer</span><a href="#validation">Validation and limitations</a></footer>
</template>
