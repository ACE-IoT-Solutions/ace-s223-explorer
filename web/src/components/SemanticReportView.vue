<script setup lang="ts">
import { AceBadge, AceButton } from '../vendor/ace';
import { computed } from 'vue';
import {selectSource,sourceLabel,modelSourceExists} from '../lib/layers';
import {focusTarget} from '../lib/project';
import RdfView from './RdfView.vue';
import type { CompileResult } from '../types/project';
const props = defineProps<{ result: CompileResult | null }>();
const report = computed(() => props.result?.semantic);
const node=(value:string)=>value.replace(/^<|>$/g,'');
const termLabel = (iri: string) => node(iri).split(/[#/:]/).at(-1) || iri;
function focus(value:string){const iri=node(value);selectSource(iri);focusTarget.value=iri}
function findingMessage(issue:NonNullable<CompileResult['semantic']>['issues'][number]){return props.result?.diagnostics.find(d=>d.targets.includes(node(issue.focus))&&d.code===issue.code)?.message??issue.message}
const status = computed(() => {
  if (!report.value) return 'Semantic validation unavailable';
  if (!report.value.complete) return 'Validation incomplete';
  if (!report.value.conforms) return 'Validation findings';
  if (!report.value.applicable) return 'No supported S223 model found';
  return 'Conforms to checked shapes';
});
function download(name: string, text: string) {
  const url = URL.createObjectURL(new Blob([text], { type: 'text/turtle' }));
  const anchor = document.createElement('a');
  anchor.href = url; anchor.download = name; anchor.click();
  URL.revokeObjectURL(url);
}
</script>

<template>
  <section v-if="result" class="semantic-report panel" aria-label="Semantic validation report">
    <span class="eyebrow">MODEL FACTS · CHECKED ONTOLOGY PROFILE</span>
    <h2>{{ status }}</h2>
    <template v-if="report">
      <p>{{ report.scope }}</p>
      <dl class="semantic-flags" aria-label="Validation evaluation states">
        <div><dt>Evaluation complete</dt><dd><AceBadge tone="info">{{ report.complete ? 'Yes' : 'No' }}</AceBadge></dd></div>
        <div><dt>Profile applicable</dt><dd><AceBadge tone="info">{{ report.applicable ? 'Yes' : 'No' }}</AceBadge></dd></div>
        <div><dt>Conforms</dt><dd><AceBadge :tone="report.complete && report.applicable && report.conforms ? 'success' : report.conforms ? 'info' : 'warning'">{{ report.conforms ? 'Yes' : 'No' }}</AceBadge></dd></div>
      </dl>
      <p>{{ report.issues.length }} findings · Inference and authored statements are available separately. Passing these checks does not verify the installed building or physical performance.</p>
      <div class="actions">
        <AceButton variant="ghost" size="sm" @click="download('asserted-model.ttl', report.assertedTurtle)">Authored RDF</AceButton>
        <AceButton variant="ghost" size="sm" @click="download('inferred-model.ttl', report.inferredTurtle)">Inferred RDF</AceButton>
        <AceButton variant="ghost" size="sm" @click="download('validation-report.ttl', report.reportTurtle)">SHACL report</AceButton>
      </div>
      <details class="rdf-source-view"><summary>View authored RDF</summary><RdfView :text="report.assertedTurtle" label="Authored RDF graph" /></details>
      <details class="rdf-source-view"><summary>View inferred RDF</summary><RdfView :text="report.inferredTurtle" label="Inferred RDF graph" /></details>
      <details class="rdf-source-view"><summary>View SHACL report</summary><RdfView :text="report.reportTurtle" label="SHACL validation report" /></details>
      <details v-if="report.issues.length"><summary>Report details</summary><ul><li v-for="(issue, index) in report.issues" :key="index"><strong>{{ termLabel(issue.severity) }} · {{ termLabel(issue.code) }}</strong><p>{{ findingMessage(issue) }}</p><strong>{{issue.focusLabel??(sourceLabel(node(issue.focus))==='Model item'?termLabel(issue.focus):sourceLabel(node(issue.focus)))}}</strong> <AceButton v-if="issue.focusExists||modelSourceExists(node(issue.focus))" variant="secondary" size="sm" :aria-label="`Focus ${issue.focusLabel??sourceLabel(node(issue.focus))}`" @click="focus(issue.focus)">Focus</AceButton><details><summary>Resource identity</summary><code>{{ issue.focus }}</code></details><p v-if="issue.path">Relationship: <strong>{{termLabel(issue.path)}}</strong></p><details v-if="issue.path"><summary>Relationship IRI</summary><code>{{ issue.path }}</code></details><p v-if="issue.value">Value: <code>{{ issue.value }}</code></p></li></ul></details>
    </template>
    <p v-else>Compilation or runtime diagnostics prevented semantic validation.</p>
  </section>
</template>

<style scoped>
.semantic-report { padding:1.2rem;margin:1rem 0; }
.semantic-flags { display:flex;gap:1rem 2rem;flex-wrap:wrap; }.semantic-flags>div { display:grid;gap:.35rem; }.semantic-flags dt { font-size:.8rem; }.semantic-flags dd { margin:0; }
h2 { margin:.4rem 0; }
p { margin:.6rem 0; }
code,strong { overflow-wrap:anywhere; }
code { font-size:12px; }
ul { padding-left:1.3rem; }
li { margin:.8rem 0; }
summary { cursor:pointer;margin-top:1rem; }
</style>
