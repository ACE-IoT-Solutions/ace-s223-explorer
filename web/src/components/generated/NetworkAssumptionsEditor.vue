<script setup lang="ts">
import { AceButton, AceCheckbox, AceField, AceNumberInput, AceTextInput } from '../../vendor/ace';
import AirDuctFields from './AirDuctFields.vue';
import MixingDamperFields from './MixingDamperFields.vue';
import {sourceLabel} from '../../lib/layers';
import { reactive } from 'vue';
import type { SimulationRequest } from '../../types/artifacts';
type Parameters = NonNullable<SimulationRequest['network']>;
const props = defineProps<{ modelValue: Parameters | undefined | null }>();
const emit = defineEmits<{ 'update:modelValue': [value: Parameters | undefined] }>();
const groups = [
  { key: 'boundaryTemperaturesC', label: 'Boundary temperatures (°C)', id: 'Boundary resource' },
  { key: 'zoneHeatLoadsW', label: 'Dynamic room sensible heat loads (W)', id: 'DomainSpace resource' },
  { key: 'fanSensibleHeatW', label: 'Fan sensible heat (W)', id: 'Fan resource' },
  { key: 'boundaryFlowsKgS', label: 'Signed air boundary flows (kg/s)', id: 'Node ID' },
  { key: 'nodeThroughflowsKgS', label: 'Prescribed air throughflows (kg/s)', id: 'Node ID' },
  { key: 'splitWeights', label: 'Air split weights', id: 'Connection ID' },
  { key: 'nodeVolumesM3', label: 'Node volumes (m³)', id: 'Medium:node ID' },
  { key: 'coilConductanceRatios', label: 'Coil UA/Cmin ratios', id: 'Coil ID' },
  { key: 'pumpRatedFlowsKgS', label: 'All-open pump ratings (kg/s)', id: 'Pump ID' },
  { key: 'edgeResistances', label: 'Relative water resistances', id: 'Connection ID' },
  { key: 'pumpHeads', label: 'Explicit ideal pump heads', id: 'Pump ID' },
  { key: 'fanRatedPressuresPa', label: 'Rated fan static pressures (Pa)', id: 'Fan ID' },
] as const;
type MapKey = typeof groups[number]['key'];
const drafts = reactive<Record<string, { id: string; value: number | null }>>({});
for (const group of groups) drafts[group.key] = { id: '', value: 1 };
function empty(): Parameters {
  return { boundaryFlowsKgS: {}, boundaryTemperaturesC: {}, nodeThroughflowsKgS: {}, splitWeights: {}, nodeVolumesM3: {}, coilConductanceRatios: {}, defaultFlowKgS: null, pumpRatedFlowsKgS: {}, edgeResistances: {}, pumpHeads: {}, fanRatedPressuresPa: {} };
}
function change(key: MapKey, id: string, value: number | undefined) {
  const next = JSON.parse(JSON.stringify(props.modelValue ?? empty())) as Parameters;
  next[key]??={};if (value === undefined) delete next[key]![id]; else next[key]![id] = value;
  emit('update:modelValue', next);
}
function add(key: MapKey) {
  const draft = drafts[key];
  if (!draft?.id.trim() || draft.value === null) return;
  change(key, draft.id.trim(), draft.value); draft.id = '';
}
function controlInterval(value:number|null){const next=JSON.parse(JSON.stringify(props.modelValue??empty())) as Parameters;if(value===null)delete next.controlTimestepSeconds;else next.controlTimestepSeconds=value;emit('update:modelValue',next)}
function zones(value:string){const next=JSON.parse(JSON.stringify(props.modelValue??empty())) as Parameters;next.dynamicZoneIds=value.split(',').map(id=>id.trim()).filter(Boolean);emit('update:modelValue',next)}
function fallback(value: number | null) {
  const next = JSON.parse(JSON.stringify(props.modelValue ?? empty())) as Parameters;
  next.defaultFlowKgS = value;
  emit('update:modelValue', next);
}
</script>

<template>
  <details class="network-assumptions">
    <summary>Network assumptions and local overrides</summary>
    <p>Use the model’s identifiers. Rust checks locations, equations and values. Air rates and split weights prescribe flow; water uses declared constant-head conductance assumptions, not a calibrated hydraulic model.</p>
    <AceCheckbox :model-value="Boolean(modelValue)" @update:model-value="emit('update:modelValue', $event ? empty() : undefined)">Use explicit network inputs</AceCheckbox>
    <template v-if="modelValue">
      <AceField for="network-fallback-flow" label="Fallback air source rate (kg/s)" hint="Leave blank to use the air mass flow above"><AceNumberInput id="network-fallback-flow" :model-value="modelValue.defaultFlowKgS ?? null" :step="0.01" @update:model-value="fallback" /></AceField>
      <div v-for="group in groups" :key="group.key" class="network-input-group">
        <h4>{{ group.label }}</h4>
        <div v-for="(value, id) in modelValue[group.key]" :key="id" class="network-input-row"><span :title="String(id)">{{sourceLabel(String(id))}}<small>{{id}}</small></span><AceNumberInput :model-value="value ?? null" :step="0.01" required :aria-label="`${group.label}: ${id}`" @update:model-value="$event !== null && change(group.key, String(id), $event)" /><AceButton variant="secondary" size="sm" :aria-label="`Remove ${group.key} ${id}`" @click="change(group.key, String(id), undefined)">Remove</AceButton></div>
        <div class="network-input-row"><AceTextInput v-model="drafts[group.key]!.id" :placeholder="group.id" :aria-label="`New ${group.label} identifier`" /><AceNumberInput v-model="drafts[group.key]!.value" :step="0.01" :aria-label="`New ${group.label} value`" /><AceButton variant="secondary" size="sm" :disabled="!drafts[group.key]!.id.trim() || drafts[group.key]!.value === null" @click="add(group.key)">Add</AceButton></div>
      </div>
      <AceField for="network-control-interval" label="Control execution interval (s)" hint="Optional internal control step, aligned with the output sampling interval. The native solver checks cadence."><AceNumberInput id="network-control-interval" :model-value="modelValue.controlTimestepSeconds??null" @update:model-value="controlInterval"/></AceField>
      <AceField for="dynamic-rooms" label="Dynamic room DomainSpaces" hint="Comma-separated resource identifiers. Provide each room volume above; room air is additional to the duct air volume."><AceTextInput id="dynamic-rooms" :model-value="modelValue.dynamicZoneIds?.join(', ')??''" @update:model-value="zones"/></AceField>
      <AirDuctFields :model-value="modelValue" @update:model-value="emit('update:modelValue',$event)"/>
      <MixingDamperFields :model-value="modelValue" @update:model-value="emit('update:modelValue',$event)"/>
    </template>
  </details>
</template>

<style scoped>
summary { cursor:pointer;font-weight:700; }
p { font-size:16px;margin:.8rem 0; }
.network-assumptions { border:1px solid var(--ace-border);border-radius:8px;padding:.8rem; }
.network-input-group { margin-top:1rem; }
.network-input-group h4 { font-size:14px;margin-bottom:.4rem; }
.network-input-row { display:grid;grid-template-columns:minmax(0,1fr) minmax(150px,1fr) auto;gap:.5rem;align-items:center;margin:.4rem 0; }
.network-input-row code { overflow-wrap:anywhere;font-size:14px; }
@media(max-width:560px) { .network-input-row { grid-template-columns:minmax(0,1fr); }.network-input-row> :first-child { grid-column:1/-1; } }
</style>
