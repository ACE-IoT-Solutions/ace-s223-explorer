<script setup lang="ts">
import {layerDescriptions} from '../../data/layer-learning';
import LayerContextValue from './LayerContextValue.vue';
import {displayName} from '../../lib/presentation-labels';
import {computed,ref} from 'vue';
import {AceBadge,AceButton} from '../../vendor/ace';
import type {MissingLayerResource} from '../../../../contracts/artifacts-generated';
import type {LayerManifest} from '../../lib/layers';
import {focusTarget,readOnlyMode} from '../../lib/project';
import {selectSource,sourceLabel} from '../../lib/layers';
const readsOpen=ref(false),contextOpen=ref(false),implementationOpen=ref(false);
const props=defineProps<{manifest:LayerManifest|null}>();
const inputDescription=computed(()=>layerDescriptions.find(item=>item.id===props.manifest?.id)?.adds??'Inspect the source model directly.');
const failed=computed(()=>props.manifest?.diagnostics.some(item=>item.severity==='error')??false);
const designerInputs=computed(()=>props.manifest?.designerInputs??[]);
const implementation=computed(()=>props.manifest?.implementation??[]);
const emptyNeeds:Record<string,{text:string;action:string;kind:string}>={hmi:{text:'HMI needs connected equipment and observation locations for readings.',action:'Add equipment',kind:'palette'},brick:{text:'Brick reads equipment and its model relationships. Add equipment to begin its projection.',action:'Add equipment',kind:'palette'},analytics:{text:'Analytics needs an air handler and its required observation points.',action:'Add observation',kind:'add-sensor'},simulation:{text:'Simulation needs connected air or water equipment and physical design values.',action:'Add equipment',kind:'palette'},control:{text:'Control needs an execution host and required model points or a supported equipment configuration.',action:'Add control host',kind:'palette'},guideline36:{text:'Guideline 36 needs a supported equipment configuration and its required observations.',action:'Add equipment',kind:'palette'},rdf:{text:'RDF describes the authored model. Add a model resource to begin.',action:'Add equipment',kind:'palette'}};
const empty=computed(()=>emptyNeeds[props.manifest?.id??'hmi']!);
function contextSource(value:string){return /^(urn:|https?:)/.test(value)?sourceLabel(value):displayName(value)}
function recipeFor(item:MissingLayerResource){return item.observationRecipe}
function repair(item:MissingLayerResource){const recipe=recipeFor(item);if(recipe)window.dispatchEvent(new CustomEvent('workspace-model-action',{detail:{kind:'observe-recipe',recipe}}))}
function inspect(iri:string){selectSource(iri);focusTarget.value=iri}
function add(iri:string,kind='palette'){window.dispatchEvent(new CustomEvent('workspace-model-action',{detail:{kind,iri}}))}
</script>
<template>
 <section class="layer-header" aria-label="Layer model and context">
  <p v-if="manifest?.pending" role="status">{{manifest.label}} has not been evaluated for this model yet. Coverage and uses appear after its checks finish.</p>
  <template v-else-if="manifest">
   <div class="layer-summary"><strong class="manifest-label">{{manifest.label}}</strong>
    <details @toggle="readsOpen=($event.target as HTMLDetailsElement).open"><summary>Reads: {{manifest.consumed.length}} resources</summary><ul v-if="readsOpen"><li v-for="item in manifest.consumed" :key="item.iri+'-'+item.role"><AceButton variant="link" :data-source-id="item.iri" @click="inspect(item.iri)">{{item.label}}</AceButton><small v-if="item.role">{{item.role}}</small></li></ul></details>
    <details @toggle="contextOpen=($event.target as HTMLDetailsElement).open"><summary>You add: {{designerInputs.length}} required inputs</summary><p v-if="contextOpen">{{inputDescription}} The count identifies required designer values beyond model facts and supplied defaults. Entering a value in Layer settings satisfies its requirement without changing the model. Optional overrides and model relationship repairs are separate.</p><ul v-if="contextOpen&&designerInputs.length" class="designer-inputs"><li v-for="input in designerInputs" :key="input.owner+input.key"><strong>{{input.label}}</strong><small>{{input.source}}</small><AceButton variant="link" @click="inspect(input.owner)">Inspect requirement</AceButton></li></ul><p v-else-if="contextOpen">No additional designer values are required beyond the supplied model and defaults. Review these settings for your own building.</p><details v-if="contextOpen&&manifest.addedContext.length"><summary>Supplied layer settings and model facts</summary><ul><li v-for="item in manifest.addedContext" :key="item.key"><strong>{{item.label}}</strong><small>Source: {{contextSource(item.source)}}</small><LayerContextValue :value="item.value"/></li></ul></details><p v-if="!manifest.addedContext.length">The model provides this view without separate configuration. Live readings use simulation or telemetry samples. Required model facts are listed separately.</p></details>
    <AceBadge :tone="failed||manifest.coverage.missing.length?'warning':manifest.coverage.total?'success':'neutral'">{{failed?'Needs model · ':''}}{{manifest.coverage.supported}} / {{manifest.coverage.total}} required items available</AceBadge>
   </div>
   <div v-if="!manifest.consumed.length" class="model-content-actions"><p>{{empty.text}}</p><AceButton variant="secondary" :disabled="readOnlyMode" @click="add('',empty.kind)">{{empty.action}}</AceButton></div>
   <details v-if="manifest.coverage.missing.length" class="coverage-needs"><summary>{{manifest.coverage.missing.length}} model or projection requirements to review</summary><ul><li v-for="(item,index) in manifest.coverage.missing" :key="item.iri+index"><strong>{{sourceLabel(item.iri)}}</strong><p>{{item.reason}}</p><div class="actions"><AceButton variant="link" @click="inspect(item.iri)">Inspect model</AceButton><AceButton v-if="recipeFor(item)" variant="secondary" :disabled="readOnlyMode" @click="repair(item)">Add required observation</AceButton></div></li></ul></details>
   <details v-if="implementation.length" class="implementation" @toggle="implementationOpen=($event.target as HTMLDetailsElement).open"><summary>{{implementation.length}} internal implementation items</summary><ul v-if="implementationOpen"><li v-for="item in implementation" :key="item.iri+'-'+item.role"><AceButton variant="link" @click="inspect(item.iri)">{{item.label}}</AceButton><small>{{item.role}}</small></li></ul></details>
   <details v-if="manifest.diagnostics.length" class="layer-diagnostics" :open="failed"><summary>{{manifest.diagnostics.length}} layer diagnostics</summary><ul><li v-for="(item,index) in manifest.diagnostics" :key="index">{{item.message}} <AceButton v-if="item.targets[0]" variant="link" @click="inspect(item.targets[0])">Inspect source</AceButton></li></ul></details>
  </template><p v-else role="status">Preparing this layer’s model and context manifest…</p>
 </section>
</template>
<style scoped>
.layer-header{padding:8px 12px;border-bottom:1px solid var(--ace-border);background:var(--ace-bg-panel)}.layer-summary{display:flex;align-items:start;gap:8px;flex-wrap:wrap}.manifest-label{font-size:12px;color:var(--ace-secondary);flex-shrink:0}.layer-summary>details{flex:1;min-width:140px}summary{font-size:12px;font-weight:600;cursor:pointer}ul{padding:0;list-style:none;max-height:220px;overflow:auto}li{padding:8px 0;border-top:1px solid var(--ace-border);font-size:13px}li>small,li>span{display:block;font-size:12px;overflow-wrap:anywhere;color:var(--ace-text-muted)}li p{font-size:13px}.layer-diagnostics{border-left:3px solid var(--ace-warning-text);padding-left:10px}.coverage-needs,.implementation{margin-top:6px}.actions{display:flex;gap:10px}.model-content-actions p{font-size:13px}
</style>
