<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import type { ControlImplementation, Endpoint, ProjectDocument, System } from '../../types/project'
import { makeLocalId } from '../../lib/editor'
import { createSystem, deleteSystem, systemBoundaryCandidates, systemCandidates } from '../../lib/systemEditing'
import DraftInput from './DraftInput.vue'

const props = defineProps<{ document: ProjectDocument; system: System | null; equipmentCatalog: import('../../types/project').EquipmentTemplate[]; controlCatalog: ControlImplementation[] }>()
const emit = defineEmits<{ update: [document: ProjectDocument]; select: [id: string]; close: [] }>()
const newId = ref('ahu'), newName = ref('AHU')
const newMembers = ref<string[]>([]), newBoundaries = ref<string[]>([]), newAssembly = ref('')
const deletionError = ref('')
const confirmingDelete = ref(false)
const members = computed(() => props.system?.members ?? [])
const boundaryOptions = computed(() => {
  const options = systemBoundaryCandidates(props.document, members.value)
  for (const endpoint of props.system?.boundaryConnectionPoints ?? []) if (!options.some(item => endpointKey(item) === endpointKey(endpoint))) options.push({ ...endpoint })
  return options
})
const ownedProperties = computed(() => props.document.properties.filter(item => item.owner === props.system?.id))
const hostedFunctions = computed(() => props.document.functionBlocks.filter(item => item.equipment === props.system?.id))
const ownerChoices = computed(() => [
  ...(props.document.systems ?? []).map(item => ({ id: item.id, label: `System · ${item.name} (${item.id})` })),
  ...props.document.equipment.map(item => ({ id: item.id, label: `${memberType(item.id)} · ${item.name} (${item.id})` })),
])
const assemblyChoices = computed(() => props.document.equipment.filter(item => props.system?.members.includes(item.id)))
const availableControls = computed(() => props.controlCatalog.filter(control => control.ports.every(port => !port.actuationTargetTemplate || props.document.equipment.some(item => item.template === port.actuationTargetTemplate))))
const newBoundaryOptions = computed(() => systemBoundaryCandidates(props.document, newMembers.value))
const choiceOptions = computed(() => {
  const options = systemCandidates(props.document, props.system?.id)
  for (const id of props.system?.members ?? []) if (!options.some(item => item.id === id)) options.push({ id, name: `${id} · unavailable`, kind: 'equipment' as const })
  return options
})
const suggestedId = computed(() => makeLocalId('ahu', new Set([
  ...props.document.equipment.map(item => item.id), ...(props.document.systems ?? []).map(item => item.id),
  ...props.document.properties.map(item => item.id), ...props.document.functionBlocks.map(item => item.id),
  ...props.document.sensors.map(item => item.id), ...props.document.connections.map(item => item.id),
  ...props.document.zones.map(item => item.id), ...props.document.brickContainers.map(item => item.id),
])))
const duplicateId = computed(() => {
  const id = newId.value.trim()
  return !id || props.document.equipment.some(item => item.id === id) || (props.document.systems ?? []).some(item => item.id === id)
    || props.document.properties.some(item => item.id === id) || props.document.functionBlocks.some(item => item.id === id)
    || props.document.sensors.some(item => item.id === id) || props.document.connections.some(item => item.id === id)
    || props.document.zones.some(item => item.id === id) || props.document.brickContainers.some(item => item.id === id)
})
watch(suggestedId, value => { if (newId.value === 'ahu') newId.value = value }, { immediate: true })
watch(() => [props.document, props.system?.id] as const, () => {
  newMembers.value = newMembers.value.filter(id => choiceOptions.value.some(option => option.id === id))
  newBoundaries.value = newBoundaries.value.filter(key => newBoundaryOptions.value.some(endpoint => endpointKey(endpoint) === key))
})
function endpointKey(endpoint: Endpoint) { return `${endpoint.equipment}\u0000${endpoint.port}` }
function memberType(id: string) {
  if ((props.document.systems ?? []).some(system => system.id === id)) return 'System'
  const item = props.document.equipment.find(item => item.id === id)
  return props.equipmentCatalog.find(template => template.id === item?.template)?.s223_class ?? 'Unavailable'
}
function allIds(document: ProjectDocument) { return new Set([...document.equipment, ...(document.systems ?? []), ...document.properties, ...document.functionBlocks, ...document.sensors, ...document.connections, ...document.zones, ...document.brickContainers].map(item => item.id)) }
function endpointLabel(endpoint: Endpoint) { return `${props.document.equipment.find(item => item.id === endpoint.equipment)?.name ?? endpoint.equipment} · ${endpoint.port}` }
function updateSystem(transform: (current: System) => System) {
  const current = props.system
  if (!current) return
  const updated = transform(current)
  emit('update', { ...props.document, systems: (props.document.systems ?? []).map(item => item.id === current.id ? updated : item) })
}
function updateMembers(next: string[]) {
  const unique = [...new Set(next)]
  const boundaries = new Set(systemBoundaryCandidates(props.document, unique).map(endpointKey))
  updateSystem(system => ({ ...system, members: unique, boundaryConnectionPoints: system.boundaryConnectionPoints.filter(endpoint => boundaries.has(endpointKey(endpoint))), assemblyEquipmentId: system.assemblyEquipmentId && unique.includes(system.assemblyEquipmentId) ? system.assemblyEquipmentId : null }))
}
function toggleMember(id: string, checked: boolean, creation = false) {
  const list = creation ? newMembers : ref(members.value)
  const values = checked ? [...list.value, id] : list.value.filter(item => item !== id)
  if (creation) { newMembers.value = values; newBoundaries.value = newBoundaries.value.filter(key => newBoundaryOptions.value.some(endpoint => endpointKey(endpoint) === key)) }
  else updateMembers(values)
}
function toggleBoundary(endpoint: Endpoint, checked: boolean) {
  updateSystem(system => ({ ...system, boundaryConnectionPoints: checked ? [...system.boundaryConnectionPoints.filter(item => endpointKey(item) !== endpointKey(endpoint)), { ...endpoint }] : system.boundaryConnectionPoints.filter(item => endpointKey(item) !== endpointKey(endpoint)) }))
}
function makeSystem() {
  const boundaries = newBoundaryOptions.value.filter(endpoint => newBoundaries.value.includes(endpointKey(endpoint)))
  const doc = createSystem(props.document, newId.value, newName.value, newMembers.value, boundaries, newAssembly.value || null)
  if (doc === props.document) return
  emit('update', doc); emit('select', newId.value.trim())
}
function removeSystem() {
  const result = deleteSystem(props.document, props.system!.id)
  deletionError.value = result.reason ?? ''
  if (result.reason) return
  emit('update', result.document); emit('close')
}
function addProperty() {
  const system = props.system; if (!system) return
  const id = makeLocalId(`${system.id}-property`, allIds(props.document))
  emit('update', { ...props.document, properties: [...props.document.properties, { id, owner: system.id, name: 'New property', quantityKind: '', unit: '', value: null }] })
}
function changeProperty(id: string, field: 'name' | 'value' | 'quantityKind' | 'unit' | 'owner', value: string) {
  emit('update', { ...props.document, properties: props.document.properties.map(item => item.id === id ? { ...item, [field]: field === 'value' ? (value || null) : value } : item) })
}
function removeProperty(id: string) {
  if (props.document.sensors.some(sensor => sensor.observes === id || sensor.property === id)) { deletionError.value = 'A sensor references this property. Rebind it before removing the property.'; return }
  emit('update', { ...props.document, properties: props.document.properties.filter(item => item.id !== id), functionBlocks: props.document.functionBlocks.map(block => ({ ...block, bindings: block.bindings.filter(binding => binding.property !== id) })) })
}
function addControl(classIri: string) {
  const system = props.system, spec = props.controlCatalog.find(item => item.classIri === classIri)
  if (!system || !spec) return
  const doc = { ...props.document, properties: [...props.document.properties], functionBlocks: [...props.document.functionBlocks] }
  const used = allIds(doc)
  const id = makeLocalId(`${system.id}-${spec.label}`, used)
  used.add(id)
  const bindings: { port: string; property: string }[] = []
  for (const port of spec.ports) {
    if (!port.required && port.direction === 'input') continue
    const actuator = port.direction === 'output' && port.actuationTargetTemplate
      ? props.document.equipment.find(item => item.template === port.actuationTargetTemplate) : null
    const owner = actuator?.id ?? system.id
    const propertyId = makeLocalId(`${owner}-${port.name}`, used)
    used.add(propertyId)
    doc.properties.push({ id: propertyId, owner, name: port.name, quantityKind: port.quantityKind, unit: port.unit, value: null })
    bindings.push({ port: port.name, property: propertyId })
  }
  doc.functionBlocks.push({ id, equipment: system.id, classIri: spec.classIri, bindings })
  emit('update', doc)
}
function removeFunction(id: string) { emit('update', { ...props.document, functionBlocks: props.document.functionBlocks.filter(item => item.id !== id) }) }
function changeFunctionHost(id: string, equipment: string) { emit('update', { ...props.document, functionBlocks: props.document.functionBlocks.map(item => item.id === id ? { ...item, equipment } : item) }) }
function changeBinding(id: string, port: string, property: string) { emit('update', { ...props.document, functionBlocks: props.document.functionBlocks.map(item => item.id === id ? { ...item, bindings: item.bindings.some(binding => binding.port === port) ? item.bindings.map(binding => binding.port === port ? { ...binding, property } : binding) : [...item.bindings, { port, property }] } : item) }) }
function boundActuator(propertyId: string | undefined) { const owner = props.document.properties.find(item => item.id === propertyId)?.owner; return props.document.equipment.find(item => item.id === owner)?.name }
</script>

<template>
  <div class="system-inspector">
    <template v-if="system">
      <header><div><span class="eyebrow">S223 SYSTEM</span><h3>{{ system.name }}</h3><small>{{ system.id }}</small></div><button class="text-button" aria-label="Close System inspector" @click="emit('close')">Close</button></header>
      <label>System name<DraftInput :model-value="system.name" @commit="updateSystem(item => ({ ...item, name: $event }))" /></label>
      <section><h4>Direct members</h4><p>Logical membership leaves physical connections and equipment semantics unchanged.</p>
        <label v-for="option in choiceOptions" :key="option.id" class="check-row"><input type="checkbox" :checked="system.members.includes(option.id)" @change="toggleMember(option.id, ($event.target as HTMLInputElement).checked)" />{{ option.name }} · {{ memberType(option.id) }}</label>
        <button v-for="member in system.members" :key="`select-${member}`" class="text-button member-link" @click="emit('select', member)">{{ document.equipment.find(item => item.id === member)?.name ?? document.systems?.find(item => item.id === member)?.name ?? member }}</button>
      </section>
      <section><h4>Boundary connection points</h4><p>These retain the identity of ports on member equipment.</p>
        <label v-for="endpoint in boundaryOptions" :key="endpointKey(endpoint)" class="check-row"><input type="checkbox" :checked="system.boundaryConnectionPoints.some(item => endpointKey(item) === endpointKey(endpoint))" @change="toggleBoundary(endpoint, ($event.target as HTMLInputElement).checked)" />{{ endpointLabel(endpoint) }}</label>
        <p v-if="!boundaryOptions.length" class="empty">No physical ports are available on the selected members.</p>
      </section>
      <label>Legacy physical assembly equipment<select :value="system.assemblyEquipmentId ?? ''" @change="updateSystem(item => ({ ...item, assemblyEquipmentId: ($event.target as HTMLSelectElement).value || null }))"><option value="">None</option><option v-for="item in assemblyChoices" :key="item.id" :value="item.id">{{ item.name }} · {{ item.id }}</option></select></label>
      <section><div class="section-title"><h4>System properties</h4><button class="text-button" @click="addProperty">Add property</button></div>
        <article v-for="property in ownedProperties" :key="property.id" class="record"><div class="record-title"><strong>{{ property.id }}</strong><button class="text-button" @click="removeProperty(property.id)">Remove</button></div>
          <label>Name<DraftInput :model-value="property.name" @commit="changeProperty(property.id, 'name', $event)" /></label><label>Value<DraftInput :model-value="property.value ?? ''" @commit="changeProperty(property.id, 'value', $event)" /></label>
          <label>Quantity kind<DraftInput :model-value="property.quantityKind" @commit="changeProperty(property.id, 'quantityKind', $event)" /></label><label>Unit<DraftInput :model-value="property.unit" @commit="changeProperty(property.id, 'unit', $event)" /></label>
          <label>Property owner<select :value="property.owner" @change="changeProperty(property.id, 'owner', ($event.target as HTMLSelectElement).value)"><option v-for="owner in ownerChoices" :key="owner.id" :value="owner.id">{{ owner.label }}</option></select></label>
        </article><p v-if="!ownedProperties.length" class="empty">No System-owned properties.</p>
      </section>
      <section><div class="section-title"><h4>Control functions</h4><select aria-label="Add control function" value="" @change="addControl(($event.target as HTMLSelectElement).value); ($event.target as HTMLSelectElement).value = ''"><option value="">Add control</option><option v-for="control in availableControls" :key="control.classIri" :value="control.classIri">{{ control.label }}</option></select></div>
        <article v-for="block in hostedFunctions" :key="block.id" class="record"><div class="record-title"><strong>{{ block.id }}</strong><button class="text-button" @click="removeFunction(block.id)">Remove</button></div><small>{{ block.classIri }}</small>
          <label>Function host<select :value="block.equipment" @change="changeFunctionHost(block.id, ($event.target as HTMLSelectElement).value)"><option v-for="owner in ownerChoices" :key="owner.id" :value="owner.id">{{ owner.label }}</option></select></label>
          <label v-for="port in (controlCatalog.find(item => item.classIri === block.classIri)?.ports ?? [])" :key="port.name">{{ port.name }} · {{ port.direction }} · {{ port.quantityKind }} · {{ port.unit }} · {{ port.required ? 'required' : 'optional' }}
            <select :value="block.bindings.find(binding => binding.port === port.name)?.property ?? ''" @change="changeBinding(block.id, port.name, ($event.target as HTMLSelectElement).value)"><option value="">Unbound</option><option v-for="property in document.properties" :key="property.id" :value="property.id">{{ property.id }} · {{ property.unit || 'unit not set' }}</option></select>
            <small v-if="port.direction === 'output' && port.actuationTargetTemplate">Actuation target: {{ boundActuator(block.bindings.find(binding => binding.port === port.name)?.property) ?? 'select a property owned by the matching actuator' }} · {{ port.actuationTargetTemplate }}</small>
          </label>
        </article><p v-if="!hostedFunctions.length" class="empty">No control functions hosted by this System.</p>
      </section>
      <p v-if="deletionError" role="alert" class="error">{{ deletionError }}</p>
      <template v-if="confirmingDelete"><p role="alert">Delete {{ system.name }} and its System-owned properties and hosted functions?</p><button class="danger" @click="removeSystem">Confirm delete</button><button class="text-button" @click="confirmingDelete = false">Cancel</button></template>
      <button v-else class="danger" @click="confirmingDelete = true">Delete System</button>
    </template>
    <template v-else>
      <header><div><span class="eyebrow">NEW LOGICAL GROUP</span><h3>Create System</h3></div><button class="text-button" @click="emit('close')">Close</button></header>
      <label>Identifier<DraftInput :model-value="newId" @commit="newId = $event" /></label><label>Name<DraftInput :model-value="newName" @commit="newName = $event" /></label>
      <section><h4>Choose direct members</h4><p>Membership does not alter physical connections or mapsTo mappings.</p><label v-for="option in choiceOptions" :key="option.id" class="check-row"><input type="checkbox" :aria-label="`Member ${option.name} · ${memberType(option.id)}`" :checked="newMembers.includes(option.id)" @change="toggleMember(option.id, ($event.target as HTMLInputElement).checked, true)" />{{ option.name }} · {{ memberType(option.id) }}</label></section>
      <section><h4>Boundary connection points</h4><label v-for="endpoint in newBoundaryOptions" :key="endpointKey(endpoint)" class="check-row"><input type="checkbox" :aria-label="`Boundary point ${endpointLabel(endpoint)}`" :checked="newBoundaries.includes(endpointKey(endpoint))" @change="newBoundaries = ($event.target as HTMLInputElement).checked ? [...newBoundaries, endpointKey(endpoint)] : newBoundaries.filter(key => key !== endpointKey(endpoint))" />{{ endpointLabel(endpoint) }}</label><p v-if="!newBoundaryOptions.length" class="empty">Select members with physical ports to expose at the System boundary.</p></section>
      <label>Legacy physical assembly equipment<select v-model="newAssembly"><option value="">None</option><option v-for="item in document.equipment.filter(item => newMembers.includes(item.id))" :key="item.id" :value="item.id">{{ item.name }} · {{ item.id }}</option></select></label>
      <p v-if="duplicateId" role="alert" class="error">That identifier is already in use. Choose a unique identifier.</p><button class="primary" :disabled="duplicateId || !newMembers.length" @click="makeSystem">Create System</button>
    </template>
  </div>
</template>

<style scoped>
.system-inspector{display:grid;grid-template-columns:minmax(0,1fr);min-width:0;gap:12px;font-size:16px}.system-inspector header,.section-title,.record-title{display:flex;align-items:center;justify-content:space-between;gap:8px}.system-inspector h3,.system-inspector h4{margin:0}.system-inspector h3{font-size:20px}.system-inspector h4{font-size:16px}.eyebrow,.system-inspector small{font-size:14px}.eyebrow{letter-spacing:.06em;color:var(--ace-text-subtle)}.system-inspector label{display:grid;gap:5px;font-size:14px;font-weight:600}.system-inspector input:not([type=checkbox]),.system-inspector select{width:100%;min-height:36px;padding:6px 8px;font:inherit;color:var(--ace-text);background:var(--ace-bg);border:1px solid var(--ace-border);border-radius:6px}.system-inspector section{display:grid;gap:8px;padding-top:8px;border-top:1px solid var(--ace-border)}.system-inspector section p,.empty{margin:0;color:var(--ace-text-subtle);font-size:14px;line-height:1.4}.check-row{display:flex!important;align-items:center;gap:8px;font-weight:400!important}.check-row input{width:16px;height:16px}.member-link{text-align:left}.record{display:grid;gap:8px;padding:10px;border:1px solid var(--ace-border);border-radius:8px}.record-title{font-size:14px}.text-button,.danger,.primary{font:inherit;cursor:pointer}.text-button{border:0;background:none;color:var(--ace-secondary);padding:5px}.danger,.primary{padding:9px 12px;border:0;border-radius:6px}.danger{color:#8a2828;background:#f8e7e7}.primary{color:var(--ace-on-primary);background:var(--ace-primary)}.primary:disabled{opacity:.5;cursor:not-allowed}.error{color:var(--ace-danger-text);font-size:14px}
.system-inspector section,.system-inspector label,.record{min-width:0;grid-template-columns:minmax(0,1fr)}.system-inspector input:not([type=checkbox]),.system-inspector select{min-width:0;max-width:100%}.system-inspector label,.system-inspector small,.record-title strong{overflow-wrap:anywhere}
.section-title,.record-title{flex-wrap:wrap}.system-inspector header>div{min-width:0}.system-inspector h3{overflow-wrap:anywhere}
</style>
