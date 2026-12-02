<script setup lang="ts">
import { computed, onMounted } from 'vue';
import { artifacts, artifactState, capabilities, compileResult, diagnostics, focusTarget, generateArtifacts, project, runCompile, simulation, simulationState, runSimulation, simulationPreset, loadBranched, stopSimulation, resetSimulation, fddEvaluation, fddState, runFdd, readOnlyGraph } from '../lib/project';
import type { PointSeries, SimulationRequest } from '../types/artifacts';
import BrickView from './generated/BrickView.vue';
import GraphicsView from './generated/GraphicsView.vue';
import FddView from './generated/FddView.vue';
import SimulationView from './generated/SimulationView.vue';
import CdlView from './generated/CdlView.vue';
import SemanticReportView from './SemanticReportView.vue';

const generated = artifacts;
onMounted(() => { if (!artifacts.value && !readOnlyGraph.value) void generateArtifacts(); });
const combinedDiagnostics = computed(() => [
  ...diagnostics.value,
  ...(generated.value?.diagnostics ?? []),
  ...(generated.value?.brick?.diagnostics ?? []),
  ...(generated.value?.scene?.diagnostics ?? []),
  ...(generated.value?.fdd?.diagnostics ?? []),
]);
function focus(targets: string[]) {
  const id = targets[0];
  if (id) { focusTarget.value = id; location.hash = 'editor'; }
}
function run(request: SimulationRequest) { void runSimulation(request); }
function evaluate(series: PointSeries[]) { void runFdd(series); }
function copyTurtle() { if (compileResult.value?.turtle) void navigator.clipboard?.writeText(compileResult.value.turtle); }
</script>

<template>
  <section class="page-intro generated-intro">
    <span class="eyebrow">MODEL VIEWS</span>
    <h1>Generated views</h1>
    <p>Inspect views derived from the current model. Mappings and outputs keep their source identifiers so you can trace them back to the editor.</p>
    <div class="actions"><button class="button primary" :disabled="artifactState === 'Generating model views' || Boolean(readOnlyGraph)" @click="generateArtifacts">{{ artifactState === 'Generating model views' ? 'Compiling…' : 'Compile model' }}</button><button class="button secondary" :disabled="Boolean(readOnlyGraph)" @click="runCompile">Model checks</button><button class="button secondary" @click="loadBranched">Load branched example</button><a class="button secondary" href="#editor">Return to editor</a></div>
  </section>

  <section class="content-section generated-content">
    <div v-if="readOnlyGraph" class="empty-state panel"><span class="empty-icon">RDF</span><div><span class="eyebrow">READ-ONLY GRAPH</span><h2>Imported graph is read-only</h2><p>Generated model views require an editable project. Return to the editor to download the imported graph or continue with an editable project.</p></div></div>
    <div v-else class="engine-banner"><div><strong>Compiler status · {{ artifactState || 'Starting' }}</strong><p>{{ artifactState === 'Generated views ready' ? 'Generated views reflect the latest successful compilation.' : artifactState === 'Generating model views' ? 'Compiling the current model and preparing available views.' : 'Compile the model to inspect available views and diagnostics.' }}</p></div><span class="project-name">{{ project.project.name || 'Untitled project' }}</span></div>
    <SemanticReportView v-if="!readOnlyGraph" :result="compileResult" />
    <div v-if="!readOnlyGraph && combinedDiagnostics.length" class="panel diagnostics-panel"><div class="panel-heading"><div><span class="eyebrow">MODEL CHECKS</span><h2>Diagnostics <span class="count-badge">{{ combinedDiagnostics.length }}</span></h2></div></div><ul class="diagnostic-list"><li v-for="(item, index) in combinedDiagnostics" :key="`${item.code}-${index}`" :class="`severity-${item.severity}`"><span class="severity-label">{{ item.severity }}</span><div><strong>{{ item.code }}</strong><p>{{ item.message }}</p><button v-if="item.targets.length" class="text-link diagnostic-focus" type="button" @click="focus(item.targets)">Focus {{ item.targets[0] }}</button></div></li></ul></div>
    <div v-if="!readOnlyGraph && generated" class="artifact-grid">
      <BrickView v-if="generated.brick" :brick="generated.brick" />
      <GraphicsView v-if="generated.scene" :scene="generated.scene" :svg="generated.svg" :series="simulation?.series ?? []" />
      <FddView v-if="generated.fdd" :fdd="generated.fdd" :evaluation="fddEvaluation" :status="fddState" :series="simulation?.series ?? []" @evaluate="evaluate" />
      <CdlView v-if="generated.cdl" :cdl="generated.cdl" />
      <SimulationView :preset="simulationPreset" :simulation="simulation" :status="simulationState" @run="run" @stop="stopSimulation" @reset="resetSimulation" />
      <article v-if="compileResult?.turtle" class="panel output-panel artifact-panel turtle-panel"><div class="panel-heading"><div><span class="eyebrow">S223 GRAPH</span><h2>Generated Turtle</h2></div><button class="button small secondary" @click="copyTurtle">Copy</button></div><pre class="code-output" tabindex="0" aria-label="Compiled Turtle graph"><code>{{ compileResult.turtle }}</code></pre></article>
    </div>
    <div v-else-if="!readOnlyGraph" class="empty-state panel"><span class="empty-icon">{ }</span><div><span class="eyebrow">NO GENERATED VIEWS YET</span><h2>Compile to inspect available views</h2><p>Views are shown only after the supported model passes its required semantic checks and each generator’s prerequisites. Inspect the validation report for the declared shape scope.</p></div></div>
    <p v-if="capabilities" class="capabilities-row"><span>Validation scope: {{ capabilities.validation }}</span><span>Available generators: {{ capabilities.generators.join(', ') || 'none reported' }}</span></p>
  </section>
</template>

<style>
.artifact-grid { display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:1rem;align-items:start; }
.artifact-panel { min-width:0;padding:1.3rem; }
.diagnostics-panel { padding:1.3rem;margin-bottom:1rem; }
.artifact-provenance { font-size:14px;margin:1rem 0; }
.artifact-empty { color:var(--ace-text-subtle);font-size:14px;padding:1rem 0; }
.brick-tree,.relationship-list,.binding-section,.evaluation-results,.simulation-results { margin-top:1.2rem; }
.brick-container { border:1px solid var(--ace-border);border-radius:var(--ace-radius-md);padding:.85rem;margin:.55rem 0;background:rgba(17,19,26,.42); }
.brick-container h3,.relationship-list h3,.binding-section h3,.evaluation-results h3,.simulation-results h3 { font-size:1.1rem;margin-bottom:.7rem; }
.brick-row { display:grid;grid-template-columns:minmax(100px,1fr) minmax(110px,auto);gap:.35rem .8rem;align-items:center; }.brick-row strong { font-size:14px; }.brick-row span,.brick-container small { color:var(--ace-secondary);font-size:13px; }.brick-row code,.brick-members code,.binding-list code,.rule-list code,.relationship-list code,.binding-table code { color:var(--ace-text-subtle);font-size:12px;overflow-wrap:anywhere; }.brick-row code { grid-column:1/-1; }
.brick-members,.relationship-list ul,.artifact-diagnostics,.rule-list,.rule-results { list-style:none;padding:0;margin:.65rem 0 0; }.brick-members li,.relationship-list li { display:flex;justify-content:space-between;gap:.8rem;padding:.55rem 0;border-top:1px solid var(--ace-border);font-size:14px; }.relationship-list li { align-items:center;flex-wrap:wrap; }
.artifact-diagnostics { display:grid;gap:.45rem; }.artifact-diagnostics li { border-left:3px solid var(--ace-warning-text);padding:.55rem .7rem;background:var(--ace-warning-soft);display:grid;gap:.2rem;font-size:13px; }.artifact-diagnostics strong { font-size:12px; }
.generated-svg { overflow:auto;border:1px solid var(--ace-border);border-radius:var(--ace-radius-md);background:#f7f8fa;padding:1rem;min-height:220px; }.generated-svg :deep(svg) { display:block;width:100%;height:auto;max-height:560px; }.binding-list { list-style:none;padding:0;margin:.7rem 0;display:grid;gap:.5rem; }.binding-list li { display:flex;justify-content:space-between;align-items:center;gap:1rem;border:1px solid var(--ace-border);border-radius:var(--ace-radius-md);padding:.8rem; }.binding-list li>div:first-child { display:grid;gap:.25rem;min-width:0; }.binding-list strong { font-size:14px; }.binding-reading { display:grid;text-align:right;gap:.15rem; }.binding-reading>strong { color:var(--ace-primary);font-size:20px; }.binding-reading span,.binding-reading small { color:var(--ace-text-subtle);font-size:12px; }.sample-scrubber { display:grid;grid-template-columns:auto minmax(120px,1fr) auto;gap:.75rem;align-items:center;margin:.8rem 0;padding:.7rem;background:var(--ace-bg);border-radius:var(--ace-radius-md);font-size:14px; }.sample-scrubber input { accent-color:var(--ace-primary);width:100%; }
.rule-list li,.rule-results li { border:1px solid var(--ace-border);border-radius:var(--ace-radius-md);padding:.8rem;margin:.5rem 0; }.rule-list li>div { display:flex;justify-content:space-between;align-items:center;gap:.5rem; }.rule-list p,.rule-results p,.rule-results small { font-size:13px;margin-top:.35rem; }.rule-list p code { overflow-wrap:anywhere; }.series-editor { display:grid;gap:.5rem;font-size:14px;font-weight:700;margin:1.2rem 0; }.series-editor textarea { width:100%;resize:vertical;min-height:150px;padding:.8rem;border:1px solid var(--ace-border-strong);border-radius:var(--ace-radius-md);background:var(--ace-control-bg);color:var(--ace-text);font:13px/1.5 ui-monospace,monospace; }.series-editor small { color:var(--ace-text-subtle);font-size:12px;font-weight:400; }.form-error { color:var(--ace-danger-text);font-size:14px;margin:.7rem 0; }.rule-results li { display:flex;gap:.75rem; }.state-label { min-width:78px;text-align:center;text-transform:uppercase;font-size:12px;font-weight:700;padding:.25rem .5rem;border-radius:4px;height:max-content; }.state-healthy .state-label { color:var(--ace-success-text);background:var(--ace-success-soft); }.state-fault .state-label { color:var(--ace-danger-text);background:var(--ace-danger-soft); }.state-unknown .state-label { color:var(--ace-warning-text);background:var(--ace-warning-soft); }
.simulation-form { display:grid;gap:.75rem; }.simulation-form fieldset { display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:.7rem;padding:.85rem;border:1px solid var(--ace-border);border-radius:var(--ace-radius-md); }.simulation-form legend { color:var(--ace-secondary);font-weight:700;font-size:14px;padding:0 .3rem; }.simulation-form label { display:grid;gap:.35rem;font-size:14px;color:var(--ace-text-muted); }.simulation-form input { width:100%;border:1px solid var(--ace-border-strong);border-radius:var(--ace-radius-md);background:var(--ace-control-bg);color:var(--ace-text);padding:.55rem .65rem;font-size:14px; }.simulation-form fieldset>small { grid-column:1/-1;color:var(--ace-text-subtle);font-size:12px; }.simulation-actions { margin:.4rem 0; }.simulation-actions .button { font-size:14px; }.trend-row { padding:.75rem 0;border-top:1px solid var(--ace-border); }.trend-heading { display:flex;justify-content:space-between;font-size:14px; }.trend-row svg { width:100%;height:80px;margin:.45rem 0;background:var(--ace-bg);border-radius:4px; }.trend-row small { color:var(--ace-text-subtle);font-size:12px; }.balance-grid { display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:.6rem;margin:1rem 0; }.balance-grid div { padding:.7rem;border:1px solid var(--ace-border);border-radius:var(--ace-radius-md); }.balance-grid dt { color:var(--ace-text-subtle);font-size:12px; }.balance-grid dd { margin:.3rem 0 0;font-size:14px;font-variant-numeric:tabular-nums; }.binding-table-wrap { overflow:auto; }.binding-table { width:100%;border-collapse:collapse;text-align:left;font-size:13px; }.binding-table th,.binding-table td { padding:.6rem .45rem;border-bottom:1px solid var(--ace-border);vertical-align:top; }.binding-table th { color:var(--ace-secondary);font-size:12px; }.export-actions { margin:.8rem 0; }.diagnostic-focus { background:none;border:0;color:var(--ace-secondary);padding:.3rem 0;cursor:pointer;text-align:left;font-size:14px; }.turtle-panel { grid-column:1/-1; }
@media (max-width:850px) { .artifact-grid { grid-template-columns:1fr; } }
@media (max-width:560px) { .simulation-form fieldset,.balance-grid { grid-template-columns:1fr; }.brick-row { grid-template-columns:1fr; }.brick-row code { grid-column:1; }.sample-scrubber { grid-template-columns:1fr; }.binding-list li { align-items:flex-start;flex-direction:column; }.binding-reading { text-align:left; }.rule-list li>div { align-items:flex-start;flex-direction:column; } }
</style>
