<script setup lang="ts">
import CxfDiagram from './CxfDiagram.vue';
import {computed,ref} from 'vue';
import {displayName} from '../../lib/presentation-labels';
import {layerManifests,selectSource,sourceLabel} from '../../lib/layers';
import { AceButton } from '../../vendor/ace';
import type { CdlArtifact } from '../../types/artifacts';
const props=defineProps<{ cdl: CdlArtifact }>();
const showInternals=ref(false),diagramOpen=ref(false);
const required=computed(()=>new Set(layerManifests.value.find(layer=>layer.id==='control')?.consumed.map(item=>item.iri)??[]));
const pointBindings=computed(()=>props.cdl.bindings.filter(binding=>required.value.has(binding.propertyId)));
const visibleBindings=computed(()=>showInternals.value?props.cdl.bindings:pointBindings.value);

function download(name: string, content: string, type: string) {
  const url = URL.createObjectURL(new Blob([content], { type }));
  const anchor = document.createElement('a'); anchor.href = url; anchor.download = name; anchor.click(); URL.revokeObjectURL(url);
}
</script>

<template>
  <article class="panel output-panel artifact-panel">
    <div class="panel-heading"><div><span class="eyebrow">CONTROL EXPORT</span><h2>CDL artifacts</h2></div></div>
    <p class="artifact-provenance">Generated from the model’s control function and exact source-property bindings.</p>
    <div class="actions export-actions"><AceButton variant="secondary" type="button" @click="download('control.cxf.jsonld', cdl.cxfJson, 'application/ld+json')">Download CXF JSON-LD</AceButton><AceButton variant="secondary" type="button" @click="download('control.mo', cdl.modelica, 'text/plain')">Download Modelica</AceButton></div>
    <details @toggle="diagramOpen=($event.target as HTMLDetailsElement).open"><summary>Inspect exported CXF block diagram</summary><CxfDiagram v-if="diagramOpen" :source="cdl.cxfJson"/></details>
    <section class="binding-section"><h3>Required model points</h3><p>{{pointBindings.length}} required point bindings. Internal block connections are available on request.</p><AceButton variant="ghost" :aria-pressed="showInternals" @click="showInternals=!showInternals">{{showInternals?'Hide internal block bindings':`Inspect ${cdl.bindings.length} implementation bindings`}}</AceButton><div v-if="!cdl.bindings.length" class="artifact-empty">No control connector bindings were generated.</div><div v-else class="binding-table-wrap"><table class="binding-table"><thead><tr><th>Source property</th><th>Function</th><th>Connector</th><th>Direction</th></tr></thead><tbody><tr v-for="binding in visibleBindings" :key="`${binding.propertyId}-${binding.functionId}-${binding.portName}-${binding.direction}`"><td><AceButton variant="link" :data-property-id="binding.propertyId" @click="selectSource(binding.propertyId)">{{sourceLabel(binding.propertyId)}}</AceButton></td><td><span :title="binding.functionId">{{sourceLabel(binding.functionId)}}</span></td><td><code>{{displayName(binding.portName)}}</code></td><td>{{ binding.direction }}</td></tr></tbody></table></div></section>
  </article>
</template>
