<script setup lang="ts">
import type { CdlArtifact } from '../../types/artifacts';
defineProps<{ cdl: CdlArtifact }>();
function download(name: string, content: string, type: string) {
  const url = URL.createObjectURL(new Blob([content], { type }));
  const anchor = document.createElement('a'); anchor.href = url; anchor.download = name; anchor.click(); URL.revokeObjectURL(url);
}
</script>

<template>
  <article class="panel output-panel artifact-panel">
    <div class="panel-heading"><div><span class="eyebrow">CONTROL EXPORT</span><h2>CDL artifacts</h2></div></div>
    <p class="artifact-provenance">Generated from the model’s control function and exact source-property bindings.</p>
    <div class="actions export-actions"><button class="button secondary" type="button" @click="download('control.cxf.jsonld', cdl.cxfJson, 'application/ld+json')">Download CXF JSON-LD</button><button class="button secondary" type="button" @click="download('control.mo', cdl.modelica, 'text/plain')">Download Modelica</button></div>
    <section class="binding-section"><h3>Source property bindings</h3><div v-if="!cdl.bindings.length" class="artifact-empty">No control connector bindings were generated.</div><div v-else class="binding-table-wrap"><table class="binding-table"><thead><tr><th>Source property</th><th>Function</th><th>Connector</th><th>Direction</th></tr></thead><tbody><tr v-for="binding in cdl.bindings" :key="`${binding.propertyId}-${binding.portName}`"><td><code>{{ binding.propertyId }}</code></td><td><code>{{ binding.functionId }}</code></td><td><code>{{ binding.cdlPort }} · {{ binding.portName }}</code></td><td>{{ binding.direction }}</td></tr></tbody></table></div></section>
  </article>
</template>
