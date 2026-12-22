<script setup lang="ts">
import { AceBadge, AceButton, AceField, AceNumberInput } from '../../vendor/ace';
import {simulationStale} from '../../lib/project';
import { computed, ref, watch, onUnmounted } from 'vue';
import example from '../../../../examples/guideline36-two-zone-plant-request.json';
import type { SimulationEnvelope, SimulationRequest } from '../../types/artifacts';
import SharedModelValues from '../workspace/SharedModelValues.vue';
import NetworkAssumptionsEditor from './NetworkAssumptionsEditor.vue';
import ThermalInputsGuide from './ThermalInputsGuide.vue';
import NetworkResults from './NetworkResults.vue';
import LoopTrends from './LoopTrends.vue';
import FaultExperiment from './FaultExperiment.vue';
import TrendChart from './TrendChart.vue';
import type {SimulationInputs} from '../../../../contracts/simulation-generated';
const props = defineProps<{ simulation: SimulationEnvelope | null; status: string; preset?: SimulationRequest;inputs?:SimulationInputs|null }>();
const emit = defineEmits<{ run: [request: SimulationRequest]; stop: []; reset: [] }>();
const numericKeys = ["durationSeconds", "timestepSeconds", "outdoorAirC", "outdoorAirFraction", "returnAirC", "initialSupplyAirC", "airMassFlowKgS", "airVolumeM3", "chilledWaterC", "initialWaterC", "waterMassFlowKgS", "waterVolumeM3", "coilConductanceRatio"] as const;
type NumericKey = typeof numericKeys[number];
type SimulationDraft = Omit<SimulationRequest, NumericKey> & Record<NumericKey, number | null>;
const request = ref<SimulationDraft>({ ...example });
const numericReady = computed(() => numericKeys.every(key => typeof request.value[key] === 'number' && Number.isFinite(request.value[key])));
function run() {
  if (numericReady.value) emit('run', { ...request.value } as SimulationRequest);
}
watch(() => props.preset, value => { request.value = JSON.parse(JSON.stringify(value ?? example)); }, { immediate: true });
let contextTimer:ReturnType<typeof setTimeout>|undefined;
watch(request,value=>{clearTimeout(contextTimer);if(numericReady.value&&JSON.stringify(value)!==JSON.stringify(props.preset??example)){simulationStale.value=!!props.simulation;emit('stop');contextTimer=setTimeout(run,400)}},{deep:true});
onUnmounted(()=>clearTimeout(contextTimer));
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
  { label: result.value?.airSummaryLabel ?? 'Supply air', available: result.value?.airSummaryLabel !== null, key: 'supplyAirC' as const, unit: '°C', color: 'var(--ace-secondary)' },
  { label: result.value?.waterSummaryLabel ?? 'Coil water', available: result.value?.waterSummaryLabel !== null, key: 'waterCoilC' as const, unit: '°C', color: 'var(--ace-primary-text)' },
  { label: result.value?.controlSummaryLabel ?? 'Cooling command', available: result.value?.controlSummaryLabel !== null, key: 'coolingCommand' as const, unit: 'fraction', color: 'var(--ace-warning-text)' },
] .filter(trace => trace.available));
</script>

<template>
  <article class="panel output-panel artifact-panel simulation-panel">
    <div class="panel-heading"><div><span class="eyebrow">EDUCATIONAL SIMULATION</span><h2>Air and water network run</h2></div><AceBadge tone="info" role="status">{{ status || 'Ready' }}</AceBadge></div>
    <p class="artifact-provenance">The run uses the resolved S223 fluid network and any explicitly attached building thermal context. Supply parameters separately and retain their source and derivation. Worked-example values are illustrative.</p>
    <SharedModelValues/><form class="simulation-form" @submit.prevent="run">
      <fieldset><legend>Run interval</legend><AceField for="simulation-durationSeconds" label="Duration (s)"><AceNumberInput id="simulation-durationSeconds" v-model="request.durationSeconds"  :min="15" :step="15" required increment-label="Increase Duration (s)" decrement-label="Decrease Duration (s)" /></AceField><AceField for="simulation-timestepSeconds" label="Time step (s)"><AceNumberInput id="simulation-timestepSeconds" v-model="request.timestepSeconds"  :min="15" :max="300" :step="15" required increment-label="Increase Time step (s)" decrement-label="Decrease Time step (s)" /></AceField></fieldset>
      <details><summary>Air boundary and path assumptions</summary><fieldset><legend>Air boundary and path assumptions</legend><AceField for="simulation-outdoorAirC" label="Outdoor air (°C)"><AceNumberInput id="simulation-outdoorAirC" v-model="request.outdoorAirC"  :step="0.1" required increment-label="Increase Outdoor air (°C)" decrement-label="Decrease Outdoor air (°C)" /></AceField><AceField v-if="!request.network?.mixingDamper&&!request.network?.airDuctModel" for="simulation-outdoorAirFraction" label="Outdoor air fraction"><AceNumberInput id="simulation-outdoorAirFraction" v-model="request.outdoorAirFraction"  :min="0" :max="1" :step="0.01" required increment-label="Increase Outdoor air fraction" decrement-label="Decrease Outdoor air fraction" /></AceField><AceField for="simulation-returnAirC" :label="request.network?.dynamicZoneIds?.length?'Initial room air (°C)':'Prescribed return air (°C)'"><AceNumberInput id="simulation-returnAirC" v-model="request.returnAirC"  :step="0.1" required :increment-label="request.network?.dynamicZoneIds?.length?'Increase Initial room air (°C)':'Increase Prescribed return air (°C)'" :decrement-label="request.network?.dynamicZoneIds?.length?'Decrease Initial room air (°C)':'Decrease Prescribed return air (°C)'" /></AceField><small v-if="request.network?.mixingDamper||request.network?.airDuctModel">Outdoor-air intake follows the model’s executed damper command. Fixed outdoor-air fraction is inactive in this run.</small><small>{{request.network?.dynamicZoneIds?.length?'Room temperatures are solved dynamically from their thermal loads.':'Return-air temperature is a prescribed boundary.'}}</small><AceField for="simulation-initialSupplyAirC" label="Initial supply air (°C)"><AceNumberInput id="simulation-initialSupplyAirC" v-model="request.initialSupplyAirC"  :step="0.1" required increment-label="Increase Initial supply air (°C)" decrement-label="Decrease Initial supply air (°C)" /></AceField><AceField for="simulation-airMassFlowKgS" label="Air mass flow (kg/s)"><AceNumberInput id="simulation-airMassFlowKgS" v-model="request.airMassFlowKgS"  :min="0.01" :step="0.01" required increment-label="Increase Air mass flow (kg/s)" decrement-label="Decrease Air mass flow (kg/s)" /></AceField><AceField for="simulation-airVolumeM3" label="AHU air volume (m³)"><AceNumberInput id="simulation-airVolumeM3" v-model="request.airVolumeM3"  :min="0.01" :step="0.01" required increment-label="Increase AHU air volume (m³)" decrement-label="Decrease AHU air volume (m³)" /></AceField></fieldset></details>
      <details><summary>Water loop and coil assumptions</summary><fieldset><legend>Water loop and coil assumptions</legend><AceField for="simulation-chilledWaterC" label="Chilled water (°C)"><AceNumberInput id="simulation-chilledWaterC" v-model="request.chilledWaterC"  :step="0.1" required increment-label="Increase Chilled water (°C)" decrement-label="Decrease Chilled water (°C)" /></AceField><AceField for="simulation-initialWaterC" label="Initial water (°C)"><AceNumberInput id="simulation-initialWaterC" v-model="request.initialWaterC"  :step="0.1" required increment-label="Increase Initial water (°C)" decrement-label="Decrease Initial water (°C)" /></AceField><AceField for="simulation-waterMassFlowKgS" label="Rated water flow (kg/s)"><AceNumberInput id="simulation-waterMassFlowKgS" v-model="request.waterMassFlowKgS"  :min="0.01" :step="0.01" required increment-label="Increase Rated water flow (kg/s)" decrement-label="Decrease Rated water flow (kg/s)" /></AceField><AceField for="simulation-waterVolumeM3" label="Water loop volume (m³)"><AceNumberInput id="simulation-waterVolumeM3" v-model="request.waterVolumeM3"  :min="0.01" :step="0.01" required increment-label="Increase Water loop volume (m³)" decrement-label="Decrease Water loop volume (m³)" /></AceField><AceField for="simulation-coilConductanceRatio" label="Coil conductance ratio"><AceNumberInput id="simulation-coilConductanceRatio" v-model="request.coilConductanceRatio"  :min="0" :step="0.05" required increment-label="Increase Coil conductance ratio" decrement-label="Decrease Coil conductance ratio" /></AceField><small>Dimensionless UA divided by the lower air or water heat capacity rate; it is not heat-exchanger effectiveness.</small></fieldset></details>
      <ThermalInputsGuide v-model="request.network" />
      <NetworkAssumptionsEditor v-model="request.network" />
      <p v-if="inputs&&!inputs.supported" role="status">Physical simulation is unavailable for this model. Read the named equipment diagnostics below; authoring and generated views remain available.</p>
      <div class="actions simulation-actions"><AceButton type="submit" :loading="status === 'Running simulation'" :disabled="!numericReady||!!inputs&&!inputs.supported">{{ status === 'Running simulation' ? 'Running…' : 'Run simulation' }}</AceButton><AceButton variant="secondary" :disabled="status !== 'Running simulation'" @click="emit('stop')">Stop</AceButton><AceButton variant="secondary" @click="emit('reset')">Reset</AceButton></div>
    </form>
    <FaultExperiment :inputs="inputs??null" :request="request as SimulationRequest" :busy="status==='Running simulation'" @run="emit('run',$event)" />

    <ul v-if="simulation?.diagnostics.length" class="artifact-diagnostics"><li v-for="(item, index) in simulation.diagnostics" :key="`${item.code}-${index}`"><strong>{{ item.code }}</strong><span>{{ item.message }}</span></li></ul>
    <section v-if="result" class="simulation-results"><section v-if="result.thermalEnvelope" aria-label="Building thermal context results"><h3>Building thermal context</h3><p>{{result.thermalEnvelope.network.parameterSource}}</p><p>Joint fluid/envelope energy residual: {{result.thermalEnvelope.combinedEnergyResidualJ.toExponential(3)}} J. Shared room-air storage is counted once.</p></section><h3>Trends from {{ series.length }} reported samples</h3><div v-for="trace in traceLabels" :key="trace.key" class="trend-row"><div class="trend-heading"><strong>{{ trace.label }}</strong><span>{{ series.at(-1)?.[trace.key].toFixed(2) }} {{ trace.unit }}</span></div><TrendChart :label="trace.label" :unit="trace.unit" :color="trace.color" :samples="series.map(sample=>({timeSeconds:sample.timeSeconds,value:sample[trace.key]}))"/><small>t = 0 to {{ series.at(-1)?.timeSeconds }} s · range {{ traceRange(trace.key) }} {{ trace.unit }}</small></div>
      <dl class="balance-grid"><div><dt>Air energy balance residual</dt><dd>{{ result.energyBalanceResidualJ.toExponential(3) }} J</dd></div><div><dt>Water balance residual</dt><dd>{{ result.waterEnergyBalanceResidualJ.toExponential(3) }} J</dd></div><div><dt>Combined energy residual</dt><dd>{{ result.combinedEnergyBalanceResidualJ.toExponential(3) }} J</dd></div><div><dt>Total cooling energy</dt><dd>{{ result.totalCoolingEnergyJ.toLocaleString() }} J</dd></div></dl>
      <LoopTrends :result="result"/><details><summary>All property traces and conservation balances</summary><NetworkResults :result="result" /></details>
    </section>
  </article>
</template>
