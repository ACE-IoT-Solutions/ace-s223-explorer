<script setup lang="ts">
import { computed } from 'vue'
import type { Equipment, EquipmentTemplate, Endpoint, ProjectDocument } from '../../types/project'
import { compatibleParentPorts, containmentParentCandidates, directChildCandidates, updateContainment, updateDirectChild, updatePortMapping } from '../../lib/physicalEditing'

const props = defineProps<{ document: ProjectDocument; equipment: Equipment; catalog: EquipmentTemplate[] }>()
const emit = defineEmits<{ update: [document: ProjectDocument]; select: [id: string] }>()
const parentChoices = computed(() => containmentParentCandidates(props.document, props.equipment, props.catalog))
const childChoices = computed(() => directChildCandidates(props.document, props.equipment, props.catalog))
function typeLabel(item: Equipment) { return props.catalog.find(template => template.id === item.template)?.s223_class ?? item.template }
function mappedLabel(point: Endpoint) { return `${props.document.equipment.find(item => item.id === point.equipment)?.name ?? point.equipment} · ${point.port}` }
function setParent(value: string) { emit('update', updateContainment(props.document, props.equipment.id, value || null)) }
function toggleChild(id: string, checked: boolean) { emit('update', updateDirectChild(props.document, props.equipment.id, id, checked)) }
function setMapping(portId: string, value: string) {
  const [equipment, port] = value.split('\u0000')
  emit('update', updatePortMapping(props.document, props.equipment.id, portId, equipment && port ? { equipment, port } : null))
}
</script>

<template>
  <section class="physical-editor" aria-label="Physical containment and port mapping">
    <h4>Physical containment</h4>
    <label>Contained in
      <select :value="equipment.containedIn ?? ''" @change="setParent(($event.target as HTMLSelectElement).value)">
        <option value="">None</option>
        <option v-if="equipment.containedIn && !parentChoices.some(item => item.id === equipment.containedIn)" :value="equipment.containedIn">{{ equipment.containedIn }} · unavailable parent</option>
        <option v-for="item in parentChoices" :key="item.id" :value="item.id">{{ item.name }} · {{ typeLabel(item) }} ({{ item.id }})</option>
      </select>
    </label>
    <p class="note">Changing the containing equipment clears this item's port mappings that no longer match its new parent. Other project data is preserved.</p>
    <div class="children"><h5>Directly contains</h5>
      <label v-for="item in childChoices" :key="item.id" class="check-row"><input type="checkbox" :checked="item.containedIn === equipment.id" @change="toggleChild(item.id, ($event.target as HTMLInputElement).checked)" />{{ item.name }} · {{ typeLabel(item) }} ({{ item.id }})</label>
      <p v-if="!childChoices.length" class="empty">No eligible equipment to add.</p>
      <button v-for="item in childChoices.filter(item => item.containedIn === equipment.id)" :key="`select-${item.id}`" type="button" class="select-link" @click="emit('select', item.id)">Open {{ item.name }} inspector</button>
    </div>
    <div class="ports"><h5>Port mappings</h5>
      <label v-for="port in equipment.ports" :key="port.id">{{ port.id }} · {{ port.medium }} · {{ port.role }}
        <select :aria-label="`Map ${equipment.name} port ${port.id} · ${port.medium} · ${port.role}`" :value="port.mapsTo ? `${port.mapsTo.equipment}\u0000${port.mapsTo.port}` : ''" @change="setMapping(port.id, ($event.target as HTMLSelectElement).value)">
          <option value="">No mapping</option>
          <option v-for="target in compatibleParentPorts(document, equipment, port)" :key="target.id" :value="`${equipment.containedIn}\u0000${target.id}`">{{ mappedLabel({ equipment: equipment.containedIn!, port: target.id }) }} · {{ target.medium }} {{ target.role }}</option>
          <option v-if="port.mapsTo && !compatibleParentPorts(document, equipment, port).some(target => target.id === port.mapsTo?.port && port.mapsTo?.equipment === equipment.containedIn)" :value="`${port.mapsTo.equipment}\u0000${port.mapsTo.port}`">{{ mappedLabel(port.mapsTo) }} · unavailable mapping</option>
        </select>
      </label>
      <p v-if="!equipment.ports.length" class="empty">This equipment has no declared ports.</p>
    </div>
  </section>
</template>

<style scoped>
.physical-editor{display:grid;gap:10px;font-size:16px;min-width:0}.physical-editor h4,.physical-editor h5{margin:0;font-size:16px}.physical-editor label{display:grid;gap:5px;font-size:14px;font-weight:600;min-width:0}.physical-editor select{width:100%;min-height:38px;padding:6px 8px;font:inherit;color:var(--ace-text);background:var(--ace-bg);border:1px solid var(--ace-border);border-radius:6px}.children,.ports{display:grid;gap:8px;padding-top:8px;border-top:1px solid var(--ace-border)}.check-row{display:flex!important;align-items:center;gap:8px;font-weight:400!important}.check-row input{width:16px;height:16px}.note,.empty{margin:0;color:var(--ace-text-subtle);font-size:14px;line-height:1.4}.select-link{justify-self:start;padding:4px 0;border:0;background:none;color:var(--ace-secondary);font:inherit;cursor:pointer;text-align:left}
.physical-editor,.physical-editor label,.children,.ports{grid-template-columns:minmax(0,1fr);min-width:0}.physical-editor label,.select-link{overflow-wrap:anywhere}.physical-editor select{min-width:0;max-width:100%}
</style>
