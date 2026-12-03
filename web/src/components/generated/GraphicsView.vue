<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import type { PointSeries, Scene } from '../../types/artifacts';
const props = defineProps<{ scene: Scene; svg: string | null; series: PointSeries[] }>();
const sampleIndex = ref(0);
const sampleCount = computed(() => Math.max(0, ...props.series.map((item) => item.samples.length)));
watch(sampleCount, (count) => { sampleIndex.value = Math.max(0, count - 1); }, { immediate: true });
const liveBindings = computed(() => props.scene.bindings.map((binding) => {
  const series = props.series.find((item) => item.propertyId === binding.propertyId && item.unitIri === binding.unitIri);
  const sample = series?.samples[Math.min(sampleIndex.value, (series?.samples.length ?? 1) - 1)];
  return { ...binding, value: sample?.value, timestamp: sample?.timestamp, status: sample ? `Simulation sample ${Math.min(sampleIndex.value, (series?.samples.length ?? 1) - 1) + 1}` : 'No matching simulation sample' };
}));
const displayValue = (value: number | undefined) => value === undefined ? '—' : `${Number(value.toFixed(2))}`;
const renderedSvg = computed(() => {
  if (!props.svg) return '';
  const document = new DOMParser().parseFromString(props.svg, 'image/svg+xml');
  const root = document.documentElement;
  const offsets = new Map<string, number>();
  for (const binding of liveBindings.value) {
    if (binding.value === undefined) continue;
    const symbol = props.scene.symbols.find(item => item.id === binding.symbolId);
    const frame = props.scene.groups?.find(item => item.id === binding.symbolId || item.assemblySymbolId === binding.symbolId);
    if (!symbol && !frame) continue;
    const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
    const ownerId = frame?.id ?? symbol!.id;
    const offset = offsets.get(ownerId) ?? 0;
    text.setAttribute('x', String(frame ? frame.x + 12 + offset * 120 : symbol!.x));
    text.setAttribute('y', String(frame ? frame.y + 42 : symbol!.y + 70 + offset * 18));
    text.setAttribute('fill', '#1446a0'); text.setAttribute('font-size', '14');
    text.setAttribute('data-property-id', binding.propertyId);
    text.setAttribute('data-symbol-id', binding.symbolId);
    if (frame) {
      text.setAttribute('data-display-frame-id', frame.id);
      text.setAttribute(frame.kind === 'physicalAssembly' ? 'data-display-equipment-id' : 'data-display-system-id', frame.id);
    }
    const unit = binding.unitIri.endsWith('/DEG_C') ? '°C' : binding.unitIri.split('/').at(-1);
    text.textContent = `${displayValue(binding.value)} ${unit}`;
    const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
    title.textContent = `${binding.label}, t = ${binding.timestamp} s`;
    text.appendChild(title); root.appendChild(text); offsets.set(ownerId, offset + 1);
  }
  return new XMLSerializer().serializeToString(root);
});
function downloadGraphic() {
  if (!props.svg) return;
  const url = URL.createObjectURL(new Blob([renderedSvg.value], { type: 'image/svg+xml' }));
  const anchor = document.createElement('a'); anchor.href = url; anchor.download = 'system-graphic.svg'; anchor.click(); URL.revokeObjectURL(url);
}
</script>

<template>
  <article class="panel output-panel artifact-panel graphics-panel">
    <div class="panel-heading"><div><span class="eyebrow">GENERATED P&amp;ID</span><h2>System graphic</h2></div><button class="button secondary" :disabled="!svg" @click="downloadGraphic">Download SVG</button></div>
    <p class="artifact-provenance">Symbols, routes, and bindings come from the generated scene. Values appear only when a simulation trace matches both property ID and unit.</p>
    <div v-if="svg" class="generated-svg" role="img" aria-label="Generated process and instrumentation diagram with available bound point values" v-html="renderedSvg"></div>
    <p v-else class="artifact-empty">The generator did not return an SVG graphic.</p>
    <section class="binding-section"><h3>Point bindings</h3><div v-if="sampleCount" class="sample-scrubber"><label for="graphic-sample">Simulation sample</label><input id="graphic-sample" v-model.number="sampleIndex" type="range" min="0" :max="sampleCount - 1" step="1"><span>{{ sampleIndex + 1 }} of {{ sampleCount }}</span></div><p v-if="!liveBindings.length" class="artifact-empty">No point bindings were generated.</p><ul v-else class="binding-list"><li v-for="binding in liveBindings" :key="`${binding.propertyId}-${binding.symbolId}`" :data-property-id="binding.propertyId" :data-symbol-id="binding.symbolId"><div><strong>{{ binding.label }}</strong><code>{{ binding.propertyId }}</code><small>On {{ binding.symbolId }}</small></div><div class="binding-reading"><strong>{{ displayValue(binding.value) }}</strong><span>{{ binding.status }}</span><small v-if="binding.timestamp !== undefined">t = {{ binding.timestamp }} s · {{ binding.unitIri }}</small><small v-else>{{ binding.unitIri }}</small></div></li></ul></section>
    <ul v-if="scene.diagnostics.length" class="artifact-diagnostics"><li v-for="(item, index) in scene.diagnostics" :key="`${item.code}-${index}`"><strong>{{ item.code }}</strong><span>{{ item.message }}</span></li></ul>
  </article>
</template>

<style scoped>
.graphics-panel { grid-column: 1 / -1; }
</style>
