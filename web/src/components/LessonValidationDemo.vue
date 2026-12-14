<script setup lang="ts">
import { onUnmounted, ref, shallowRef } from 'vue';
import { AceButton } from '../vendor/ace';
import type { LessonSection } from '../data/content';
import type { CompileResult } from '../types/project';
import { validateTurtle } from '../lib/wasm';
import SemanticReportView from './SemanticReportView.vue';
const props = defineProps<{ demo: NonNullable<LessonSection['demo']> }>();
const result = shallowRef<CompileResult | null>(null);
const source = ref('');
const busy = ref(false);
const status = ref('Run the checks to inspect this immutable example.');
let disposed = false;
onUnmounted(() => { disposed = true; });
async function run() {
  busy.value = true;
  status.value = 'Loading the example and running model checks…';
  try {
    const response = await fetch(`${import.meta.env.BASE_URL}${props.demo.src.replace(/^\/+/, '')}`);
    if (!response.ok) throw new Error('The packaged model example could not be loaded.');
    const text = await response.text();
    const report = await validateTurtle(text);
    if (disposed) return;
    source.value = text;
    result.value = report;
    status.value = 'Model checks finished. Read completion, applicability and conformance separately.';
  } catch (error) {
    if (!disposed) status.value = `Model checks could not finish: ${String(error)}`;
  } finally { if (!disposed) busy.value = false; }
}
</script>
<template>
  <aside class="lesson-demo" :aria-label="demo.title">
    <h5>{{ demo.title }}</h5>
    <p>This runs the actual model checker on the packaged RDF example. Your editor project is preserved.</p>
    <AceButton variant="secondary" :loading="busy" @click="run">{{ busy ? 'Running model checks…' : 'Run model checks' }}</AceButton>
    <p role="status">{{ status }}</p>
    <SemanticReportView v-if="result" :result="result" />
    <ul v-if="result?.diagnostics.length" class="demo-diagnostics"><li v-for="(diagnostic, index) in result.diagnostics" :key="index"><strong>{{ diagnostic.code }}</strong> {{ diagnostic.message }}</li></ul>
    <details v-if="source"><summary>Inspect the checked RDF source</summary><pre tabindex="0" :aria-label="`${demo.title} source`"><code>{{ source }}</code></pre></details>
    <p class="demo-source">Immutable source: <code>{{ demo.sourcePath }}</code></p>
  </aside>
</template>
<style scoped>
.lesson-demo{margin:24px 0;padding:20px;border:1px solid var(--ace-secondary-border);border-radius:8px;background:var(--ace-secondary-soft);min-width:0;font-size:16px;line-height:1.6}.lesson-demo h5{font-size:18px;margin:0 0 12px}.lesson-demo p{margin:12px 0}.demo-source{font-size:14px;overflow-wrap:anywhere;color:var(--ace-text-subtle)}pre{max-width:100%;overflow:auto;padding:14px;background:var(--ace-bg);font:14px/1.6 monospace;white-space:pre}.demo-diagnostics{padding-left:20px;font-size:14px}summary{cursor:pointer;font-size:14px}
</style>
