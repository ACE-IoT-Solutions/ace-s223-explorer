<script setup lang="ts">
import { computed } from 'vue';
import type { SimulationResult } from '../../types/artifacts';
const props = defineProps<{ result: SimulationResult }>();
const last = computed(() => props.result.samples.at(-1));
const properties = computed(() => [...new Map(props.result.propertyMetadata.map(property => [property.propertyId, property])).values()]);
function values(id: string) { return props.result.samples.map(sample => sample.propertyValues[id]).filter((value): value is number => typeof value === 'number'); }
function points(id: string) {
  const trace = values(id); const min = Math.min(...trace); const span = Math.max(...trace) - min || 1;
  return trace.map((value, index) => `${100 * index / Math.max(1, trace.length - 1)},${95 - 85 * (value - min) / span}`).join(' ');
}
function extent(id: string) {
  const trace = values(id);
  return trace.length ? `${Math.min(...trace).toFixed(3)} to ${Math.max(...trace).toFixed(3)}` : 'No samples';
}
function unit(iri: string) { return iri.split(/[#/]/).at(-1) || iri; }
</script>

<template>
  <section class="network-results" aria-label="Network property traces and balances">
    <h3>Bound property traces</h3>
    <div v-for="property in properties" :key="`${property.propertyId}-${property.port}`" class="trend-row property-trace" :data-property="property.propertyId">
      <div class="trend-heading"><strong>{{ property.propertyId }}</strong><span>{{ last?.propertyValues[property.propertyId]?.toFixed(3) }} {{ unit(property.unit) }}</span></div>
      <small>{{ property.ownerId }} · {{ property.port }} · {{ property.direction }}</small>
      <svg viewBox="0 0 100 100" preserveAspectRatio="none" role="img" :aria-label="`Property ${property.propertyId} trend over simulation time`"><polyline :points="points(property.propertyId)" fill="none" stroke="#adddfc" stroke-width="2" vector-effect="non-scaling-stroke" /></svg>
      <small>Individual scale · t = {{ result.samples[0]?.timeSeconds }} to {{ last?.timeSeconds }} s · range {{ extent(property.propertyId) }} {{ unit(property.unit) }}</small>
    </div>
    <details><summary>Latest node temperatures and edge flows</summary><div class="network-table" role="region" tabindex="0" aria-label="Node temperatures and connection flows"><table><thead><tr><th>Node</th><th>Temperature (°C)</th></tr></thead><tbody><tr v-for="(value, id) in last?.nodeTemperaturesC" :key="id"><td><code>{{ id }}</code></td><td>{{ value?.toFixed(4) ?? 'Unavailable' }}</td></tr></tbody></table><table><thead><tr><th>Connection</th><th>Mass flow (kg/s)</th></tr></thead><tbody><tr v-for="(value, id) in last?.edgeMassFlowsKgS" :key="id"><td><code>{{ id }}</code></td><td>{{ value?.toFixed(6) ?? 'Unavailable' }}</td></tr></tbody></table></div></details>
    <details><summary>Local conservation balances</summary><div class="network-table" role="region" tabindex="0" aria-label="Local conservation balances"><table><thead><tr><th>Medium / node</th><th>Mass residual (kg)</th><th>Energy residual (J)</th><th>Storage change (J)</th></tr></thead><tbody><tr v-for="balance in result.nodeBalances" :key="`${balance.medium}:${balance.nodeId}`"><td>{{ balance.medium }} / {{ balance.nodeId }}</td><td>{{ balance.massResidualKg.toExponential(3) }}</td><td>{{ balance.energyResidualJ.toExponential(3) }}</td><td>{{ balance.storageChangeJ.toExponential(3) }}</td></tr></tbody></table></div></details>
    <details><summary>Named boundary exchanges</summary><div class="network-table" role="region" tabindex="0" aria-label="Named boundary exchanges"><table><thead><tr><th>Medium / boundary</th><th>Mass in / out (kg)</th><th>Boundary energy (J)</th></tr></thead><tbody><tr v-for="boundary in result.boundaryExchanges" :key="`${boundary.medium}:${boundary.boundaryId}`"><td>{{ boundary.medium }} / {{ boundary.boundaryId }}</td><td>{{ boundary.massInKg.toFixed(3) }} / {{ boundary.massOutKg.toFixed(3) }}</td><td>{{ boundary.energyFromBoundaryJ.toExponential(3) }}</td></tr></tbody></table></div></details>
  </section>
</template>

<style scoped>
h3 { margin-top:1.2rem; }
details { margin:.8rem 0; }
summary { cursor:pointer;font-weight:700;font-size:14px; }
.network-table { overflow:auto;max-width:100%;margin-top:.6rem; }
.network-table:focus-visible { outline:2px solid #adddfc;outline-offset:3px; }
table { border-collapse:collapse;min-width:100%;font-size:16px;text-align:left; }
th,td { border-bottom:1px solid var(--ace-border);padding:.5rem; }
td { font-variant-numeric:tabular-nums; }
code { overflow-wrap:anywhere;font-size:14px; }
small { font-size:14px; }
th { font-size:14px; }
</style>
