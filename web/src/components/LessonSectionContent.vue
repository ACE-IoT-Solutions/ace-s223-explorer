<script setup lang="ts">
import type { LessonSection } from '../data/content';
import ContentText from './ContentText.vue';
import LessonValidationDemo from './LessonValidationDemo.vue';
import LayerReadsAdds from './LayerReadsAdds.vue';
import OneSensorTrace from './OneSensorTrace.vue';
import G36SourceScope from './G36SourceScope.vue';
import LessonInferenceDemo from './LessonInferenceDemo.vue';
import LessonLayerDemo from './LessonLayerDemo.vue';
defineProps<{ section: LessonSection; lessonId: string }>();
const publicAsset = (src: string) => `${import.meta.env.BASE_URL}${src.replace(/^\/+/, '')}`;
</script>
<template>
  <section :id="section.id" class="lesson-block">
    <h4><a class="section-anchor" :href="`#learn/${lessonId}/${section.id}`">{{ section.heading }}</a></h4>
    <LayerReadsAdds v-if="section.layerTable||section.layer" :layer="section.layer" />
    <OneSensorTrace v-if="section.sensorTrace" />
    <G36SourceScope v-if="section.g36Source" />
    <p v-for="(paragraph, p) in section.body" :key="p"><ContentText :text="paragraph" :term-ids="section.termIds" /></p>
    <details v-if="section.deeper?.length"><summary>Deeper: what the shapes do</summary><p v-for="(paragraph,i) in section.deeper" :key="i"><ContentText :text="paragraph" /></p></details>
    <figure v-if="section.figure" class="lesson-figure">
      <img :src="publicAsset(section.figure.src)" :alt="section.figure.alt" loading="lazy" />
      <figcaption>{{ section.figure.caption }}</figcaption>
    </figure>
    <figure v-for="(example,index) in [section.turtleExample,...(section.additionalExamples??[])].filter(Boolean)" :key="index" class="turtle-example">
      <figcaption><span class="example-format">{{example!.format==='trig'?'TriG dataset':example!.format==='sparql'?'SPARQL query':'Turtle graph'}}</span> · {{ example!.caption }}</figcaption>
      <pre tabindex="0" :aria-label="example!.caption"><code>{{ example!.code }}</code></pre>
      <details class="example-source"><summary>Inspect source graph</summary><a :href="publicAsset(example!.sourcePath.replace(/^web\/public\//,''))" target="_blank" rel="noopener">Open the source graph for this excerpt</a></details>
    </figure>
    <aside v-if="section.workedExample" class="worked-example" :aria-label="`Worked example: ${section.heading}`">
      <h5>Worked example</h5>
      <p><ContentText :text="section.workedExample.prompt" :term-ids="section.termIds" /></p>
      <details><summary>Show answer</summary><ol><li v-for="(step, i) in section.workedExample.reasoning" :key="i"><ContentText :text="step" :term-ids="section.termIds" /></li></ol>
      <p class="worked-answer"><strong>Answer:</strong> <ContentText :text="section.workedExample.answer" :term-ids="section.termIds" /></p></details>
    </aside>
    <LessonInferenceDemo v-if="section.interactive==='inference'" />
    <LessonLayerDemo v-if="section.interactive==='layers'" />
    <LessonValidationDemo v-if="section.demo" :demo="section.demo" />
  </section>
</template>
<style scoped>
.lesson-block{scroll-margin-top:92px;min-width:0}.section-anchor{color:inherit;text-decoration:none}.section-anchor:hover,.section-anchor:focus{text-decoration:underline;text-underline-offset:4px}.lesson-figure,.turtle-example{margin:20px 0;min-width:0}.lesson-figure img{display:block;width:100%;height:auto;max-height:500px;object-fit:contain;border-radius:var(--ace-radius-lg)}.lesson-figure figcaption,.turtle-example figcaption,.example-source{font-size:14px;color:var(--ace-text-subtle);line-height:1.5}.turtle-example figcaption{margin-bottom:8px;font-weight:600}.turtle-example pre{max-width:100%;overflow:auto;padding:16px;border:1px solid var(--ace-border);border-radius:var(--ace-radius-lg);background:var(--ace-bg);font:14px/1.6 var(--ace-font-mono,monospace);white-space:pre}.turtle-example pre:focus{outline:2px solid var(--ace-focus-border);outline-offset:3px}.example-source{overflow-wrap:anywhere}.worked-example{margin:20px 0;padding:18px;border-left:3px solid var(--ace-secondary);background:var(--ace-bg-soft);border-radius:0 var(--ace-radius-lg) var(--ace-radius-lg) 0;font-size:16px;line-height:1.65}.worked-example h5{margin:0 0 10px;font-size:16px}.worked-example p{margin:8px 0}.worked-example ol{padding-left:24px}.worked-example li{margin:8px 0}.worked-answer{padding-top:8px;border-top:1px solid var(--ace-border)}
</style>
