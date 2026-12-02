<script setup lang="ts">
import { reactive } from 'vue';
import type { SimulationRequest } from '../../types/artifacts';
type Parameters = NonNullable<SimulationRequest['network']>;
const props = defineProps<{ modelValue: Parameters | undefined | null }>();
const emit = defineEmits<{ 'update:modelValue': [value: Parameters | undefined] }>();
const groups = [
  { key: 'boundaryFlowsKgS', label: 'Signed air boundary flows (kg/s)', id: 'Node ID' },
  { key: 'nodeThroughflowsKgS', label: 'Prescribed air throughflows (kg/s)', id: 'Node ID' },
  { key: 'splitWeights', label: 'Air split weights', id: 'Connection ID' },
  { key: 'nodeVolumesM3', label: 'Node volumes (m³)', id: 'Medium:node ID' },
  { key: 'coilConductanceRatios', label: 'Coil UA/Cmin ratios', id: 'Coil ID' },
  { key: 'pumpRatedFlowsKgS', label: 'All-open pump ratings (kg/s)', id: 'Pump ID' },
  { key: 'edgeResistances', label: 'Relative water resistances', id: 'Connection ID' },
  { key: 'pumpHeads', label: 'Explicit ideal pump heads', id: 'Pump ID' },
] as const;
type MapKey = typeof groups[number]['key'];
const drafts = reactive<Record<string, { id: string; value: number }>>({});
for (const group of groups) drafts[group.key] = { id: '', value: 1 };
function empty(): Parameters {
  return { boundaryFlowsKgS: {}, nodeThroughflowsKgS: {}, splitWeights: {}, nodeVolumesM3: {}, coilConductanceRatios: {}, defaultFlowKgS: null, pumpRatedFlowsKgS: {}, edgeResistances: {}, pumpHeads: {} };
}
function change(key: MapKey, id: string, value: number | undefined) {
  const next = JSON.parse(JSON.stringify(props.modelValue ?? empty())) as Parameters;
  if (value === undefined) delete next[key][id]; else next[key][id] = value;
  emit('update:modelValue', next);
}
function add(key: MapKey) {
  const draft = drafts[key];
  if (!draft?.id.trim()) return;
  change(key, draft.id.trim(), draft.value); draft.id = '';
}
function fallback(value: string) {
  const next = JSON.parse(JSON.stringify(props.modelValue ?? empty())) as Parameters;
  next.defaultFlowKgS = value.trim() ? Number(value) : null;
  emit('update:modelValue', next);
}
</script>

<template>
  <details class="network-assumptions">
    <summary>Network assumptions and local overrides</summary>
    <p>Use the model’s identifiers. Rust checks locations, equations and values. Air rates and split weights prescribe flow; water uses declared constant-head conductance assumptions, not a calibrated hydraulic model.</p>
    <label class="network-toggle"><input type="checkbox" :checked="Boolean(modelValue)" @change="emit('update:modelValue', ($event.target as HTMLInputElement).checked ? empty() : undefined)"> Use explicit network inputs</label>
    <template v-if="modelValue">
      <label>Fallback air source rate (kg/s)<input type="number" step="any" :value="modelValue.defaultFlowKgS ?? ''" placeholder="Use the air mass flow above" @change="fallback(($event.target as HTMLInputElement).value)"></label>
      <div v-for="group in groups" :key="group.key" class="network-input-group">
        <h4>{{ group.label }}</h4>
        <div v-for="(value, id) in modelValue[group.key]" :key="id" class="network-input-row"><code>{{ id }}</code><input type="number" step="any" :value="value" :aria-label="`${group.label}: ${id}`" @change="change(group.key, String(id), Number(($event.target as HTMLInputElement).value))"><button class="button secondary network-action" type="button" :aria-label="`Remove ${group.key} ${id}`" @click="change(group.key, String(id), undefined)">Remove</button></div>
        <div class="network-input-row"><input v-model="drafts[group.key]!.id" :placeholder="group.id" :aria-label="`New ${group.label} identifier`"><input v-model.number="drafts[group.key]!.value" type="number" step="any" :aria-label="`New ${group.label} value`"><button class="button secondary network-action" type="button" @click="add(group.key)">Add</button></div>
      </div>
    </template>
  </details>
</template>

<style scoped>
summary { cursor:pointer;font-weight:700; }
p { font-size:16px;margin:.8rem 0; }
.network-assumptions { border:1px solid var(--ace-border);border-radius:8px;padding:.8rem; }
.network-input-group { margin-top:1rem; }
.network-input-group h4 { font-size:14px;margin-bottom:.4rem; }
.network-input-row { display:grid;grid-template-columns:minmax(0,1fr) minmax(70px,.6fr) auto;gap:.5rem;align-items:center;margin:.4rem 0; }
.network-input-row code { overflow-wrap:anywhere;font-size:14px; }
.network-action { padding:.35rem .55rem;min-height:2rem;font-size:14px; }
.network-toggle { display:flex !important;align-items:center;gap:.5rem; }
.network-toggle input { width:auto !important; }
@media(max-width:560px) { .network-input-row { grid-template-columns:minmax(0,1fr) auto; }.network-input-row> :first-child { grid-column:1/-1; } }
</style>
