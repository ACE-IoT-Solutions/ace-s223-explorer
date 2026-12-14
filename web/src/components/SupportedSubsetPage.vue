<script setup lang="ts">
import { AceBadge, AceButton } from '../vendor/ace';
import { onMounted, ref } from 'vue';
interface Coverage {
  sourcePath: string; ontology: string; catalog_template_count: number;
  counts: Record<string, number>; simulation_support: string;
  supported_equipment_classes: string[]; supported_sensor_classes: string[];
  unsupported_template_defaults: Record<string, string>;
}
const coverage = ref<Coverage | null>(null);
const downloadUrl = `${import.meta.env.BASE_URL}supported-subset.json`;
const error = ref('');
onMounted(async () => {
  try {
    const response = await fetch(`${import.meta.env.BASE_URL}supported-subset.json`);
    if (!response.ok) throw new Error('Coverage file could not be loaded.');
    coverage.value = await response.json();
  } catch (reason) { error.value = String(reason); }
});
</script>
<template>
  <section class="content-section supported-subset">
    <span class="eyebrow">MODEL COVERAGE</span><h1>Supported subset</h1>
    <p>The pinned vocabulary is broader than the catalog and the executable plant model. These generated lists show which classes the catalog represents. Representation, a conforming authoring recipe and physical simulation are separate levels of support. The palette identifies available recipes and required context; completed graphs still need validation.</p>
    <p v-if="error" role="alert">{{ error }}</p>
    <template v-if="coverage">
      <p class="coverage-summary"><AceBadge tone="info">{{ coverage.catalog_template_count }} catalog templates</AceBadge> {{ coverage.simulation_support }}</p>
      <div class="coverage-grid">
        <article class="panel"><h2>Equipment classes represented in the catalog</h2><ul><li v-for="name in coverage.supported_equipment_classes" :key="name">{{ name }}</li></ul></article>
        <article class="panel"><h2>Sensor classes represented in the catalog</h2><ul><li v-for="name in coverage.supported_sensor_classes" :key="name">{{ name }}</li></ul></article>
      </div>
      <section class="panel unavailable"><h2>Classes without catalog defaults</h2><p>Each entry records why a catalog default is unavailable. Some represented classes also require a composite or contextual recipe; a class name alone does not establish a complete model.</p><dl><template v-for="(reason, name) in coverage.unsupported_template_defaults" :key="name"><dt>{{ name }}</dt><dd>{{ reason }}</dd></template></dl></section>
      <p class="source">Source: <code>{{ coverage.sourcePath }}</code>; pinned vocabulary: <code>{{ coverage.ontology }}</code>. <AceButton :href="downloadUrl" variant="secondary" size="sm">Download coverage data</AceButton></p>
    </template>
  </section>
</template>
<style scoped>
.supported-subset{max-width:1440px;margin:auto;font-size:16px;line-height:1.65}.supported-subset h1{margin:12px 0;font-size:clamp(32px,4vw,48px)}.coverage-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:20px;margin:24px 0}.panel{padding:24px;min-width:0;overflow-wrap:anywhere}.panel h2{font-size:22px}.panel ul{padding-left:20px;columns:2;column-gap:24px}.unavailable dl{display:grid;grid-template-columns:minmax(180px,1fr) 3fr;gap:12px 24px}.unavailable dt{font-weight:700}.unavailable dd{margin:0}.coverage-summary{display:flex;gap:.75rem;align-items:center;flex-wrap:wrap}.source{margin-top:24px;font-size:14px;overflow-wrap:anywhere}@media(max-width:700px){.coverage-grid{grid-template-columns:minmax(0,1fr)}.panel ul{columns:1}.unavailable dl{display:block}.unavailable dd{margin:0 0 16px}}
</style>
