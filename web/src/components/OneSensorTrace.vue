<script setup lang="ts">
import evidence from '../data/layer-learning-evidence.json' with {type:'json'};
const layerHref=(layer:string)=>`#workspace/example/${evidence.model}?layer=${layer}&select=${encodeURIComponent(evidence.propertyIri)}&return=learn/lesson-1`;
</script>
<template><aside class="sensor-trace" aria-label="One sensor, five uses"><h5>One sensor, five uses</h5><p><strong>{{evidence.label}}</strong> is one Property in the running two-zone system. Follow it from the sensor's <code>observes</code> relation and AHU supply outlet into each consumer.</p><code class="identity">{{evidence.propertyIri}}</code><ol><li v-for="item in evidence.trace" :key="item.layer"><a :href="layerHref(item.layer)">{{item.layer==='hmi'?'HMI':item.layer}}</a><span>{{item.use}}</span></li></ol><p>These links open that named teaching model. Each link selects this Property. Use “Where is this used” to follow the same identity.</p></aside></template>
<style scoped>
.sensor-trace{margin:24px 0;padding:20px;background:var(--ace-bg-soft);border:1px solid var(--ace-border);border-radius:var(--ace-radius-md);font-size:15px;line-height:1.6}.sensor-trace h5{font-size:18px;margin:0 0 12px}.identity{display:block;font-size:12px;overflow-wrap:anywhere}.sensor-trace ol{padding-left:24px}.sensor-trace li{padding:8px 0}.sensor-trace li a{display:inline-block;min-width:90px;text-transform:capitalize}
</style>
