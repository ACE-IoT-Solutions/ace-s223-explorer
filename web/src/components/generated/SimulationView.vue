<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import example from '../../../../examples/simulation-request.json';
import type { SimulationEnvelope, SimulationRequest } from '../../types/artifacts';
import NetworkAssumptionsEditor from './NetworkAssumptionsEditor.vue';
import NetworkResults from './NetworkResults.vue';
const props = defineProps<{ simulation: SimulationEnvelope | null; status: string; preset?: SimulationRequest }>();
const emit = defineEmits<{ run: [request: SimulationRequest]; stop: []; reset: [] }>();
const request = ref<SimulationRequest>({ ...example });
watch(() => props.preset, value => { request.value = JSON.parse(JSON.stringify(value ?? example)); }, { immediate: true });
const result = computed(() => props.simulation?.result ?? null);
const series = computed(() => result.value?.samples ?? []);
function polyline(key: 'supplyAirC' | 'waterCoilC' | 'coolingCommand'): string {
  const values = series.value.map((sample) => sample[key]);
  if (values.length < 2) return '';
  const min = Math.min(...values); const max = Math.max(...values); const span = max - min || 1;
  return values.map((value, index) => `${(index / (values.length - 1)) * 100},${95 - ((value - min) / span) * 85}`).join(' ');
}
function traceRange(key: 'supplyAirC' | 'waterCoilC' | 'coolingCommand'): string {
  const values = series.value.map(sample => sample[key]);
  return values.length ? `${Math.min(...values).toFixed(3)} to ${Math.max(...values).toFixed(3)}` : 'No samples';
}
const traceLabels = computed(() => [
  { label: result.value?.airSummaryLabel ?? 'Supply air', available: result.value?.airSummaryLabel !== null, key: 'supplyAirC' as const, unit: '°C', color: '#adddfc' },
  { label: result.value?.waterSummaryLabel ?? 'Coil water', available: result.value?.waterSummaryLabel !== null, key: 'waterCoilC' as const, unit: '°C', color: '#bdd301' },
  { label: result.value?.controlSummaryLabel ?? 'Cooling command', available: result.value?.controlSummaryLabel !== null, key: 'coolingCommand' as const, unit: 'fraction', color: '#ffbc79' },
] .filter(trace => trace.available));
</script>

<template>
  <article class="panel output-panel artifact-panel simulation-panel">
    <div class="panel-heading"><div><span class="eyebrow">EDUCATIONAL SIMULATION</span><h2>Air and water network run</h2></div><span class="status-pill" role="status">{{ status || 'Ready' }}</span></div>
    <p class="artifact-provenance">The model runs this project’s resolved air and water network. Values below are explicit teaching assumptions, not inferred equipment calibration.</p>
    <form class="simulation-form" @submit.prevent="emit('run', { ...request })">
      <fieldset><legend>Run interval</legend><label>Duration (s)<input v-model.number="request.durationSeconds" type="number" min="15" step="15" required></label><label>Time step (s)<input v-model.number="request.timestepSeconds" type="number" min="15" max="300" step="15" required></label></fieldset>
      <fieldset><legend>Air boundary and path assumptions</legend><label>Outdoor air (°C)<input v-model.number="request.outdoorAirC" type="number" step="0.1" required></label><label>Outdoor air fraction<input v-model.number="request.outdoorAirFraction" type="number" min="0" max="1" step="0.01" required></label><label>Prescribed return air (°C)<input v-model.number="request.returnAirC" type="number" step="0.1" required></label><small>The return-air temperature is a prescribed boundary; the zone itself is not dynamic.</small><label>Initial supply air (°C)<input v-model.number="request.initialSupplyAirC" type="number" step="0.1" required></label><label>Air mass flow (kg/s)<input v-model.number="request.airMassFlowKgS" type="number" min="0.01" step="0.01" required></label><label>AHU air volume (m³)<input v-model.number="request.airVolumeM3" type="number" min="0.01" step="0.01" required></label></fieldset>
      <fieldset><legend>Water loop and coil assumptions</legend><label>Chilled water (°C)<input v-model.number="request.chilledWaterC" type="number" step="0.1" required></label><label>Initial water (°C)<input v-model.number="request.initialWaterC" type="number" step="0.1" required></label><label>Rated water flow (kg/s)<input v-model.number="request.waterMassFlowKgS" type="number" min="0.01" step="0.01" required></label><label>Water loop volume (m³)<input v-model.number="request.waterVolumeM3" type="number" min="0.01" step="0.01" required></label><label>Coil conductance ratio<input v-model.number="request.coilConductanceRatio" type="number" min="0" step="0.05" required></label><small>Dimensionless UA divided by the lower air or water heat capacity rate; it is not heat-exchanger effectiveness.</small></fieldset>
      <NetworkAssumptionsEditor v-model="request.network" />
      <div class="actions simulation-actions"><button class="button primary" type="submit" :disabled="status === 'Running simulation'">{{ status === 'Running simulation' ? 'Running…' : 'Run simulation' }}</button><button class="button secondary" type="button" :disabled="status !== 'Running simulation'" @click="emit('stop')">Stop</button><button class="button secondary" type="button" @click="emit('reset')">Reset</button></div>
    </form>
    <ul v-if="simulation?.diagnostics.length" class="artifact-diagnostics"><li v-for="(item, index) in simulation.diagnostics" :key="`${item.code}-${index}`"><strong>{{ item.code }}</strong><span>{{ item.message }}</span></li></ul>
    <section v-if="result" class="simulation-results"><h3>Trends from {{ series.length }} reported samples</h3><div v-for="trace in traceLabels" :key="trace.key" class="trend-row"><div class="trend-heading"><strong>{{ trace.label }}</strong><span>{{ series.at(-1)?.[trace.key].toFixed(2) }} {{ trace.unit }}</span></div><svg viewBox="0 0 100 100" preserveAspectRatio="none" role="img" :aria-label="`${trace.label} trend over simulation time`"><polyline :points="polyline(trace.key)" fill="none" :stroke="trace.color" stroke-width="2" vector-effect="non-scaling-stroke" /></svg><small>t = 0 to {{ series.at(-1)?.timeSeconds }} s · range {{ traceRange(trace.key) }} {{ trace.unit }}</small></div>
      <dl class="balance-grid"><div><dt>Air energy balance residual</dt><dd>{{ result.energyBalanceResidualJ.toExponential(3) }} J</dd></div><div><dt>Water balance residual</dt><dd>{{ result.waterEnergyBalanceResidualJ.toExponential(3) }} J</dd></div><div><dt>Combined energy residual</dt><dd>{{ result.combinedEnergyBalanceResidualJ.toExponential(3) }} J</dd></div><div><dt>Total cooling energy</dt><dd>{{ result.totalCoolingEnergyJ.toLocaleString() }} J</dd></div></dl>
      <NetworkResults :result="result" />
    </section>
  </article>
</template>
