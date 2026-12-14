<script setup lang="ts">
import { AceBadge, AceButton } from '../../vendor/ace';
import JsonSourceField from './JsonSourceField.vue';
import { computed, ref, watch } from 'vue';
import type { Evaluation, PointSeries, RuleSet } from '../../types/artifacts';
const props = defineProps<{ fdd: RuleSet; evaluation: Evaluation | null; status: string; series: PointSeries[] }>();
const emit = defineEmits<{ evaluate: [series: PointSeries[]] }>();
const input = ref('[]');
const inputError = ref('');
watch(() => props.series, (series) => { if (series.length) input.value = JSON.stringify(series, null, 2); }, { immediate: true, deep: true });
const count = computed(() => props.evaluation?.results.length ?? 0);
function evaluate() {
  try {
    const parsed: unknown = JSON.parse(input.value);
    if (!Array.isArray(parsed)) throw new Error('Enter a JSON array of point series.');
    inputError.value = '';
    emit('evaluate', parsed as PointSeries[]);
  } catch (error) { inputError.value = error instanceof Error ? error.message : 'Invalid JSON.'; }
}
</script>

<template>
  <article class="panel output-panel artifact-panel">
    <div class="panel-heading"><div><span class="eyebrow">FAULT RULES</span><h2>Prerequisites and results</h2></div></div>
    <p class="artifact-provenance">Rules are selected from this model’s generated topology. Evaluation uses the series below; outcomes describe these educational rules, not equipment health.</p>
    <ul v-if="fdd.rules.length" class="rule-list"><li v-for="rule in fdd.rules" :key="rule.id"><div><strong>{{ rule.title }}</strong><code>{{ rule.id }}</code></div><p>Requires <code>{{ rule.propertyId }}</code> · {{ rule.comparison }} {{ rule.threshold }} {{ rule.unitIri }} · {{ rule.minimumSamples }} samples in {{ rule.windowSeconds }} s</p></li></ul>
    <p v-else class="artifact-empty">No rules were generated because required model prerequisites were not satisfied.</p>
    <ul v-if="fdd.diagnostics.length" class="artifact-diagnostics"><li v-for="(item, index) in fdd.diagnostics" :key="`${item.code}-${index}`"><strong>{{ item.code }}</strong><span>{{ item.message }}</span></li></ul>
    <JsonSourceField id="instructional-series" v-model="input" label="Point series JSON" :rows="10" hint="Edit or paste a JSON array. Simulation traces are loaded here when available." />
    <p v-if="inputError" class="form-error" role="alert">{{ inputError }}</p>
    <AceButton :loading="status === 'Evaluating rules'" :disabled="!fdd.rules.length" @click="evaluate">{{ status === 'Evaluating rules' ? 'Evaluating…' : 'Evaluate rules' }}</AceButton>
    <p v-if="status === 'Evaluation needs attention' || status === 'Evaluation failed'" class="form-error" role="status">{{ status }}</p>
    <section v-if="evaluation" class="evaluation-results"><h3>Evaluation <AceBadge>{{ count }}</AceBadge></h3><ul class="rule-results"><li v-for="result in evaluation.results" :key="result.ruleId" :class="`state-${result.state}`"><AceBadge class="state-label" :tone="result.state === 'fault' ? 'danger' : result.state === 'healthy' ? 'success' : 'warning'">{{ result.state }}</AceBadge><div><strong>{{ result.title }}</strong><p>{{ result.explanation }}</p><small>{{ result.sampleCount }} usable samples</small></div></li></ul><ul v-if="evaluation.diagnostics.length" class="artifact-diagnostics"><li v-for="(item, index) in evaluation.diagnostics" :key="`${item.code}-${index}`"><strong>{{ item.code }}</strong><span>{{ item.message }}</span></li></ul></section>
  </article>
</template>
