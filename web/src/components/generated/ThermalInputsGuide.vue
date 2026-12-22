<script setup lang="ts">
import {computed,ref} from 'vue';
import {AceBadge,AceButton,AceField} from '../../vendor/ace';
import type {NetworkParameters} from '../../../../contracts/simulation-generated';
const props=defineProps<{modelValue:NetworkParameters|undefined|null}>();
const emit=defineEmits<{'update:modelValue':[value:NetworkParameters]}>();
type Context=Required<Pick<NetworkParameters,'dynamicZoneIds'|'nodeVolumesM3'|'thermalEnvelope'>>;
const draft=ref<Context|null>(null),message=ref(''),filename=ref(''),error=ref('');
const base=import.meta.env.BASE_URL;
const source=computed(()=>props.modelValue?.thermalEnvelope?.network.parameterSource);
const exportUrl=computed(()=>'data:application/json;charset=utf-8,'+encodeURIComponent(JSON.stringify({dynamicZoneIds:props.modelValue?.dynamicZoneIds??[],nodeVolumesM3:props.modelValue?.nodeVolumesM3??{},thermalEnvelope:props.modelValue?.thermalEnvelope},null,2)+'\n'));
async function readFile(event:Event){
 draft.value=null;error.value='';message.value='';const file=(event.target as HTMLInputElement).files?.[0];if(!file)return;
 try{
  if(file.size>262144)throw Error('Choose a thermal-context JSON file smaller than 256 KiB.');
  const value=JSON.parse(await file.text());
  if(!value||Object.keys(value).some(key=>!['dynamicZoneIds','nodeVolumesM3','thermalEnvelope'].includes(key))||!Array.isArray(value.dynamicZoneIds)||value.dynamicZoneIds.some((id:unknown)=>typeof id!=='string')||!value.nodeVolumesM3||typeof value.nodeVolumesM3!=='object'||Array.isArray(value.nodeVolumesM3)||!value.thermalEnvelope?.network||typeof value.thermalEnvelope.network.parameterSource!=='string'||!Array.isArray(value.thermalEnvelope.network.nodes)||!Array.isArray(value.thermalEnvelope.network.links)||!value.thermalEnvelope.airNodeBindings)throw Error('Expected dynamicZoneIds, nodeVolumesM3 and thermalEnvelope with a sourced network and airNodeBindings. Download the worked example for the exact format.');
  filename.value=file.name;draft.value=value;
 }catch(reason){error.value=reason instanceof SyntaxError?'This is not valid thermal-context JSON. Use the downloaded example format; IFC and gbXML source files require conversion first.':String(reason instanceof Error?reason.message:reason)}finally{(event.target as HTMLInputElement).value=''}
}
function apply(){
 if(!draft.value)return;
 const next=structuredClone(props.modelValue?JSON.parse(JSON.stringify(props.modelValue)):{boundaryTemperaturesC:{},boundaryFlowsKgS:{},splitWeights:{},nodeVolumesM3:{},coilConductanceRatios:{},defaultFlowKgS:null,pumpRatedFlowsKgS:{},edgeResistances:{},pumpHeads:{},nodeThroughflowsKgS:{},fanRatedPressuresPa:{}}) as NetworkParameters;
 next.dynamicZoneIds=[...new Set([...(next.dynamicZoneIds??[]),...draft.value.dynamicZoneIds])];
 next.nodeVolumesM3={...next.nodeVolumesM3,...draft.value.nodeVolumesM3};
 next.thermalEnvelope=draft.value.thermalEnvelope;
 emit('update:modelValue',next);draft.value=null;message.value='Thermal context applied. Rust checks space bindings, capacities, temperatures and timing when the simulation runs.';
}
</script>
<template>
 <details class="thermal-inputs" id="thermal-building-inputs">
  <summary>Where do building thermal properties come from?</summary>
  <h3>Add building physics to the same model</h3>
  <p>S223 describes the HVAC connections and served spaces. To calculate room temperatures, supply a separate thermal context referencing those same space identifiers. This adds simulation inputs without changing the authored S223 graph.</p>
  <ol>
   <li><strong>Collect the building data.</strong> Use as-built drawings, a checked BIM/energy model, construction specifications and manufacturer data for room volumes, surface areas and material layers. IFC or gbXML can carry construction data. Measurements can support calibrated effective parameters when the fitting period, method and independent checks are recorded.</li>
   <li><strong>Derive the thermal network.</strong> For a uniform material layer, resistance R = thickness / (conductivity × area), conductance G = 1/R, and heat capacity C = density × specific heat × area × thickness. Use metres, m², W/(m·K), kg/m³ and J/(kg·K) for those source quantities. Keep wall/internal mass separate from room air. A U-value alone does not determine thermal mass or dynamic response; reduced-order networks require an explicit derivation or calibration method.</li>
   <li><strong>Prepare the thermal-context JSON.</strong> Map each air state to an existing dynamic DomainSpace. Enter the actual air volume, initial temperatures, wall capacities, exchange paths and gain/boundary schedules. Shared air capacity must equal the solver's declared air density × specific heat × room volume. Put the source document/model revision, element identifiers, derivation method and any assumptions in <code>parameterSource</code>, or link a retained provenance document there.</li>
   <li><strong>Review, apply and check.</strong> Preview the room-volume and envelope changes below, then apply the context. Match its duration and output interval to the run settings. Read the Rust diagnostics and conservation results; compare against independent measurements or references before relying on the predictions.</li>
  </ol>
  <h3>What to provide, and in which units</h3>
  <div class="thermal-table"><table><caption>Required physical inputs and traceable sources</caption><thead><tr><th scope="col">Input</th><th scope="col">Units / JSON field</th><th scope="col">Typical source</th></tr></thead><tbody>
   <tr><th scope="row">Room air volume and identity</th><td>m³ · <code>nodeVolumesM3</code>, <code>airNodeBindings</code></td><td>Checked geometry/BIM and existing S223 DomainSpace IRI</td></tr>
   <tr><th scope="row">Wall and internal thermal storage</th><td>J/K · <code>capacityJPerK</code></td><td>Layer dimensions, density and specific heat; published benchmark or documented calibration</td></tr>
   <tr><th scope="row">Conduction and surface exchange</th><td>W/K · <code>conductanceWPerK</code></td><td>Construction-derived resistance; explicit convection and linearized radiation model</td></tr>
   <tr><th scope="row">Initial / prescribed temperatures</th><td>°C · <code>initialTemperatureC</code>, <code>prescribedTemperatureC</code></td><td>Measured initial condition or declared boundary scenario</td></tr>
   <tr><th scope="row">Convective and radiant gains</th><td>W and s · <code>heatInputW</code></td><td>Declared loads and schedules; radiant power goes to receiving surfaces</td></tr>
   <tr><th scope="row">Parameter provenance</th><td>Text or document URI · <code>parameterSource</code></td><td>Source/revision, element IDs, conversion/calibration method, uncertainty and assumptions</td></tr>
  </tbody></table></div>
  <p><strong>Accepted today:</strong> ACE thermal-context JSON, containing <code>dynamicZoneIds</code>, <code>nodeVolumesM3</code> and <code>thermalEnvelope</code>. This is the portal's input contract, not an IFC, gbXML, REC or Brick standard. IFC/gbXML conversion is a preparation step; automatic import of those formats is not implemented.</p>
  <p>Exchange paths use W/K, with area already included. Shared room-air capacity uses the current sensible solver's declared constants: 1.2 kg/m³ × 1006 J/(kg·K) × room volume.</p>
  <p>REC can identify rooms and building elements; Brick entity properties can carry unit-bearing static metadata and documented extensions. Keep construction/material information linked to those identities and preserve its original source. The numerical network is a simulation representation, not a new S223 equipment hierarchy.</p>
  <p class="thermal-links"><a href="https://standards.buildingsmart.org/IFC/RELEASE/IFC4_3/HTML/lexical/Pset_MaterialThermal.htm" target="_blank" rel="noopener">IFC thermal material properties</a> · <a href="https://www.gbxml.org/schema_doc/7.03/GreenBuildingXML_Ver7.03.html" target="_blank" rel="noopener">gbXML constructions and materials</a> · <a href="https://docs.brickschema.org/metadata/entity-properties.html" target="_blank" rel="noopener">Brick entity properties</a> · <a href="https://dev.realestatecore.io/ontology/BuildingElement/Wall/Wall" target="_blank" rel="noopener">REC building elements</a></p>
  <h3>Worked example and source limits</h3>
  <p>The downloadable example is an <strong>illustrative two-room model</strong> with declared volumes and an internal thermal mass. It is not a surveyed building or a material-library default. The separate VDI 6007 validation fixtures use published benchmark parameters directly. Neither supplies the properties of your building.</p>
  <p>Opening the worked example replaces the current workspace model and loads its matching run settings. Export your current model first if you want to keep it.</p>
  <div class="thermal-actions"><AceButton href="#workspace/example/thermal-room?layer=simulation" variant="secondary">Open worked thermal example</AceButton><AceButton :href="`${base}thermal-inputs/thermal-context.json`" download="thermal-context.json" variant="secondary">Download thermal-context example</AceButton><AceButton :href="`${base}thermal-inputs/model.json`" download="thermal-example-model.json" variant="ghost">Download matching S223 model</AceButton><AceButton :href="`${base}thermal-inputs/README.md`" download="thermal-input-format.md" variant="ghost">Download format and source notes</AceButton></div>
  <p><a href="#validation">See exactly what has been validated</a></p>
  <AceField for="thermal-context-file" label="Preview thermal-context JSON"><input id="thermal-context-file" type="file" accept=".json,application/json" @change="readFile" /></AceField>
  <p v-if="error" role="alert">{{error}}</p>
  <section v-if="draft" aria-label="Thermal context preview">
   <h4>{{filename}}</h4><p><strong>Source:</strong> {{draft.thermalEnvelope.network.parameterSource}}</p>
   <p>Applying updates the listed room volumes, adds their dynamic-room membership and replaces the thermal envelope. Other network settings stay as entered. The preview has not passed the Rust physical-model checks.</p>
   <ul><li v-for="(volume,id) in draft.nodeVolumesM3" :key="id"><code>{{id}}</code>: {{volume}} m³</li></ul>
   <p>{{draft.thermalEnvelope.network.nodes.length}} thermal states · {{draft.thermalEnvelope.network.links.length}} exchange paths · {{draft.thermalEnvelope.network.durationSeconds}} s duration · {{draft.thermalEnvelope.network.outputIntervalSeconds}} s output interval.</p>
   <details><summary>Preview full thermal input JSON</summary><pre>{{JSON.stringify(draft,null,2)}}</pre></details>
   <AceButton type="button" @click="apply">Apply thermal context</AceButton><AceButton type="button" variant="ghost" @click="draft=null">Cancel preview</AceButton>
  </section>
  <p v-if="source"><AceBadge tone="info">Thermal context supplied</AceBadge> {{source}}</p><AceButton v-if="source" :href="exportUrl" download="thermal-context.json" variant="secondary">Download current thermal context</AceButton><p v-if="message" role="status">{{message}}</p>
 </details>
</template>
<style scoped>
.thermal-inputs{padding:1rem 0;line-height:1.6}.thermal-inputs summary{font-weight:600;cursor:pointer}.thermal-inputs h3{margin:1.25rem 0 .5rem}.thermal-inputs li+li{margin-top:.75rem}.thermal-table{overflow-x:auto}table{border-collapse:collapse;width:100%;min-width:36rem}caption{text-align:left;font-weight:600;padding:.5rem 0}th,td{padding:.65rem;text-align:left;vertical-align:top;border-bottom:1px solid var(--ace-border)}code{overflow-wrap:anywhere}.thermal-actions{display:flex;gap:.75rem;flex-wrap:wrap}.thermal-inputs section{border:1px solid var(--ace-border);border-radius:var(--ace-radius-md);padding:1rem;margin:1rem 0}.thermal-links{overflow-wrap:anywhere}pre{max-height:20rem;max-width:100%;overflow:auto;font-size:.85rem}
</style>
