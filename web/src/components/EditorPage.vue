<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import type { Connection, Endpoint, Equipment, ProjectDocument, Point } from '../types/project'
import { artifacts, artifactState, canRedo, canUndo, compileResult, controlCatalog, diagnostics, engineState, equipmentCatalog, exitReadOnlyGraph, focusTarget, generateArtifacts, graphValidation, graphValidationState, validateReadOnlyGraph, importDiagnostics, importProject, importTurtleProject, loadReference, loadBranched, project, readOnlyGraph, redo, resetProject, runCompile, saveStatus, undo, updateProject } from '../lib/project'
import { equipmentLabel, equipmentPorts, makeLocalId, moveEquipment, replaceRoutePoint } from '../lib/editor'
import DraftInput from './editor/DraftInput.vue'
import SemanticReportView from './SemanticReportView.vue'
import CanvasGrid from './editor/CanvasGrid.vue'
import { cardPortOffset, translateSystem } from '../lib/systemGeometry'
import { draftModelFrames, translatePhysical } from '../lib/physicalGeometry'
import { useSystemCanvas } from '../lib/useSystemCanvas'
import SystemFrame from './editor/SystemFrame.vue'
import SystemInspector from './editor/SystemInspector.vue'
import PhysicalContainmentEditor from './editor/PhysicalContainmentEditor.vue'
import BrickCanvasOverlay from './editor/BrickCanvasOverlay.vue'
import { useBrickOverlay } from '../lib/useBrickOverlay'

const selectedId = ref<string | null>(null)
const creatingSystem = ref(false)
const selectedKind = ref<'equipment' | 'connection' | 'zone' | 'container' | 'system'>('equipment')
const brickView = ref(false)
const { brick: brickProjection, updating: brickUpdating, status: brickStatus } = useBrickOverlay(project, artifacts, brickView, generateArtifacts, artifactState)
const zoom = ref(1)
const pan = ref({ x: 0, y: 0 })
const svg = ref<SVGSVGElement | null>(null)
const linking = ref<{ equipment: string; port: string } | null>(null)
const notice = ref('')
const catalogSearch = ref('')
const filteredCatalog = computed(() => equipmentCatalog.value.filter(item => `${item.s223_class} ${item.id}`.toLowerCase().includes(catalogSearch.value.toLowerCase())))
const jsonOpen = ref(false)
const turtleText = ref('')
const turtleOpen = ref(false)
const turtleTrigger = ref<HTMLElement | null>(null)
const turtleArea = ref<HTMLTextAreaElement | null>(null)
const brickSourceFocus = ref<string | null>(null)
const sensorObservedProperty = ref('')
const layoutDraft = ref<{ id: string; x: string; y: string } | null>(null)
const jsonText = ref('')
const jsonTextarea = ref<HTMLTextAreaElement | null>(null)
const modalTrigger = ref<HTMLElement | null>(null)
const outputOpen = ref(false)
const outputTrigger = ref<HTMLElement | null>(null)
const cloneDocument = (): ProjectDocument => JSON.parse(JSON.stringify(project.value))
const panning = ref<{ x: number; y: number; startX: number; startY: number } | null>(null)
const fileInput = ref<HTMLInputElement | null>(null)
const selectedEquipment = computed(() => selectedKind.value === 'equipment' ? project.value.equipment.find(item => item.id === selectedId.value) ?? null : null)
const selectedConnection = computed(() => selectedKind.value === 'connection' ? project.value.connections.find(item => item.id === selectedId.value) ?? null : null)
const selectedZone = computed(() => selectedKind.value === 'zone' ? project.value.zones.find(item => item.id === selectedId.value) ?? null : null)
const selectedContainer = computed(() => selectedKind.value === 'container' ? project.value.brickContainers.find(item => item.id === selectedId.value) ?? null : null)
const selectedSystem = computed(() => selectedKind.value === 'system' ? project.value.systems?.find(item => item.id === selectedId.value) ?? null : null)
const ownedProperties = computed(() => selectedEquipment.value ? project.value.properties.filter(item => item.owner === selectedEquipment.value!.id) : [])
const hostedBlocks = computed(() => selectedEquipment.value ? project.value.functionBlocks.filter(item => item.equipment === selectedEquipment.value!.id) : [])
const hostedSensors = computed(() => selectedEquipment.value ? project.value.sensors.filter(item => item.equipment === selectedEquipment.value!.id) : [])
const outputCount = computed(() => project.value.equipment.length + project.value.connections.length)
const canvas = useSystemCanvas(project, updateProject, screenPoint, id => choose('equipment', id), id => choose('system', id))
const systemFrames = canvas.frames, visibleEquipment = canvas.equipment, layoutOf = canvas.layoutOf
const diagramBounds = computed(() => {
  const frames = draftModelFrames(project.value)
  const hidden = new Set(frames.flatMap(frame => frame.assemblyEquipmentId ? [frame.assemblyEquipmentId] : []))
  const points = [...project.value.equipment.filter(item => !hidden.has(item.id)).map(item => item.layout), ...project.value.connections.flatMap(item => item.route)]
  const minX = Math.min(0, ...points.map(point => point.x - 50))
  const minY = Math.min(0, ...points.map(point => point.y - 50))
  const maxX = Math.max(1120, ...points.map(point => point.x + 220))
  const maxY = Math.max(720, ...points.map(point => point.y + 150))
  const left = Math.min(minX, ...frames.map(frame => frame.x - 220)), top = Math.min(minY, ...frames.map(frame => frame.y - 50))
  const right = Math.max(maxX, ...frames.map(frame => frame.x + frame.width + 220)), bottom = Math.max(maxY, ...frames.map(frame => frame.y + frame.height + 50))
  return `${left} ${top} ${right - left} ${bottom - top}`
})

const fixedViewBox = ref<string | null>(null)
const diagramViewBox = computed(() => fixedViewBox.value ?? diagramBounds.value)
function keepCamera() { fixedViewBox.value ??= diagramBounds.value }
function fitDiagram() { fixedViewBox.value = diagramBounds.value; pan.value = { x: 0, y: 0 }; zoom.value = 1 }
watch(() => project.value.project.id, () => { fixedViewBox.value = null })

function patch(fn: (doc: ProjectDocument) => ProjectDocument) { updateProject(fn(cloneDocument())) }
function choose(kind: typeof selectedKind.value, id: string) { creatingSystem.value = false; selectedKind.value = kind; selectedId.value = id }
function chooseEntity(id: string) { choose(project.value.systems?.some(item => item.id === id) ? 'system' : 'equipment', id) }
function addSystem() { creatingSystem.value = true; selectedKind.value = 'system'; selectedId.value = null }
function closeSystem() { creatingSystem.value = false; selectedId.value = null }
function addEquipment(template: string) {
  const entry = equipmentCatalog.value.find(item => item.id === template)
  if (!entry) return
  const doc = cloneDocument()
  const id = makeLocalId(template, new Set(doc.equipment.map(item => item.id)))
  const name = entry.s223_class
  doc.equipment.push({ id, template, name, layout: { x: 160 + (doc.equipment.length % 4) * 190, y: 110 + Math.floor(doc.equipment.length / 4) * 140 }, brickContainer: null, ports: equipmentPorts(entry) })
  updateProject(doc); choose('equipment', id)
}
function portLocalPosition(item: Equipment, portId: string): Point {
  return cardPortOffset(item, portId)
}
function connectionMedium(connection: Connection): string {
  return project.value.equipment.find(item => item.id === connection.from.equipment)?.ports.find(port => port.id === connection.from.port)?.medium ?? 'unknown'
}
function connectionPath(connection: Connection): string {
  const effective = canvas.draft.value.connections.find(item => item.id === connection.id) ?? connection
  const a = canvas.endpointPosition(effective.from, effective.to), b = canvas.endpointPosition(effective.to, effective.from)
  if (!a || !b) return ''
  const points = [a, ...effective.route, b]
  return points.map((point, index) => `${index ? 'L' : 'M'} ${point.x} ${point.y}`).join(' ')
}
function endpointClick(equipment: Equipment, port: string) {
  const endpoint = { equipment: equipment.id, port }
  if (!linking.value) { linking.value = endpoint; notice.value = `Start selected: ${equipment.name} · ${port}. Choose a destination port.`; return }
  if (linking.value.equipment === equipment.id && linking.value.port === port) { linking.value = null; return }
  const doc = cloneDocument()
  const id = makeLocalId(`connection-${linking.value.equipment}-${equipment.id}`, new Set(doc.connections.map(item => item.id)))
  doc.connections.push({ id, from: linking.value, to: endpoint, route: [] })
  updateProject(doc); choose('connection', id); linking.value = null; notice.value = 'Connection added. Rust validation reports any incompatible endpoints.'
}
function connectBoundary(endpoint: Endpoint) { const equipment = project.value.equipment.find(item => item.id === endpoint.equipment); if (equipment) endpointClick(equipment, endpoint.port) }
function screenPoint(event: PointerEvent): Point {
  keepCamera()
  const point = svg.value!.createSVGPoint(); point.x = event.clientX; point.y = event.clientY
  const matrix = svg.value!.getScreenCTM()?.inverse()
  const local = matrix ? point.matrixTransform(matrix) : point
  return { x: (local.x - pan.value.x) / zoom.value, y: (local.y - pan.value.y) / zoom.value }
}
function pointerMove(event: PointerEvent) {
  if (canvas.move(event)) return
  if (panning.value) {
    pan.value = { x: panning.value.x + event.clientX - panning.value.startX, y: panning.value.y + event.clientY - panning.value.startY }
  }
}
function pointerUp() {
  canvas.finish()
  panning.value = null
}
function beginPan(event: PointerEvent) {
  if ((event.target as Element).closest('.equipment-card, .port-hit, .system-frame-handle, .system-boundary-port, .assembly-inspect')) return
  keepCamera()
  panning.value = { ...pan.value, startX: event.clientX, startY: event.clientY }
  ;(event.currentTarget as Element).setPointerCapture(event.pointerId)
}
function wheel(event: WheelEvent) { keepCamera(); zoom.value = Math.min(1.8, Math.max(.45, zoom.value * (event.deltaY < 0 ? 1.08 : .92))) }
function renameEquipment(item: Equipment, name: string) { patch(doc => ({ ...doc, equipment: doc.equipment.map(e => e.id === item.id ? { ...e, name } : e) })) }
function editPort(item: Equipment, index: number, field: 'id' | 'medium' | 'role', value: string) {
  patch(doc => ({ ...doc, equipment: doc.equipment.map(e => e.id === item.id ? { ...e, ports: e.ports.map((p, i) => i === index ? { ...p, [field]: value } : p) } : e) }))
}
function removeEquipment(id: string) {
  patch(doc => {
    const removedProperties = new Set(doc.properties.filter(item => item.owner === id).map(item => item.id))
    const removedSensors = doc.sensors.filter(item => item.equipment === id || removedProperties.has(item.observes) || removedProperties.has(item.property))
    const propertyIds = new Set([...removedProperties, ...removedSensors.map(item => item.property)])
    return {
      ...doc,
      equipment: doc.equipment.filter(e => e.id !== id).map(item => ({ ...item, containedIn: item.containedIn === id ? null : item.containedIn, ports: item.ports.map(port => port.mapsTo?.equipment === id ? { ...port, mapsTo: null } : port) })),
      systems: doc.systems?.map(system => ({ ...system, members: system.members.filter(member => member !== id), boundaryConnectionPoints: system.boundaryConnectionPoints.filter(point => point.equipment !== id), assemblyEquipmentId: system.assemblyEquipmentId === id ? null : system.assemblyEquipmentId })),
      connections: doc.connections.filter(c => c.from.equipment !== id && c.to.equipment !== id),
      properties: doc.properties.filter(item => item.owner !== id && !propertyIds.has(item.id)),
      sensors: doc.sensors.filter(item => !removedSensors.some(removed => removed.id === item.id)),
      functionBlocks: doc.functionBlocks.filter(block => block.equipment !== id && !block.bindings.some(binding => propertyIds.has(binding.property))),
      zones: doc.zones.map(zone => zone.airSpace === id ? { ...zone, airSpace: null } : zone),
      brickContainers: doc.brickContainers.map(b => ({ ...b, members: b.members.filter(member => member !== id) })),
    }
  })
  selectedId.value = null
}
function deleteConnection(id: string) { patch(doc => ({ ...doc, connections: doc.connections.filter(c => c.id !== id) })); selectedId.value = null }
function setField(field: 'name' | 'id', value: string) {
  const item = selectedEquipment.value
  if (item) patch(doc => ({ ...doc, equipment: doc.equipment.map(e => e.id === item.id ? { ...e, [field]: value } : e) }))
}
function displayedLayout(item: Equipment) { return systemFrames.value.find(frame => frame.kind === 'physicalAssembly' && frame.id === item.id) ?? item.layout }
function layoutValue(item: Equipment, axis: 'x' | 'y') {
  return layoutDraft.value?.id === item.id ? layoutDraft.value[axis] : displayedLayout(item)[axis]
}
function setLayoutDraft(item: Equipment, axis: 'x' | 'y', value: string) {
  const current = layoutDraft.value?.id === item.id ? layoutDraft.value : { id: item.id, x: String(displayedLayout(item).x), y: String(displayedLayout(item).y) }
  layoutDraft.value = { ...current, [axis]: value }
}
function commitLayout(item: Equipment) {
  if (layoutDraft.value?.id !== item.id) return
  const { x, y } = layoutDraft.value
  const origin = displayedLayout(item)
  keepCamera()
  layoutDraft.value = null
  patch(doc => systemFrames.value.some(frame => frame.kind === 'physicalAssembly' && frame.id === item.id) ? translatePhysical(doc, item.id, { x: Number(x) - origin.x, y: Number(y) - origin.y }) : moveEquipment(doc, item.id, Number(x), Number(y)))
}
function focusTargetId(target: string) {
  const owner = project.value.properties.find(item => item.id === target)?.owner
    ?? project.value.sensors.find(item => item.id === target)?.equipment
    ?? project.value.functionBlocks.find(item => item.id === target)?.equipment
    ?? target
  const equipment = project.value.equipment.find(item => item.id === owner || item.ports.some(port => port.id === target))
  if (equipment) { choose('equipment', equipment.id); return }
  if (project.value.systems?.some(item => item.id === owner)) { choose('system', owner); return }
  if (project.value.connections.some(item => item.id === owner)) choose('connection', owner)
  else if (project.value.zones.some(item => item.id === owner)) choose('zone', owner)
  else if (project.value.brickContainers.some(item => item.id === owner)) choose('container', owner)
}
watch(focusTarget, target => { if (target) { focusTargetId(target); nextTick(() => document.querySelector(`[data-target="${CSS.escape(target)}"]`)?.scrollIntoView({ block: 'nearest', inline: 'nearest' })) } }, { immediate: true })
function addPort() {
  const item = selectedEquipment.value; if (!item) return
  const portId = makeLocalId('port', new Set(item.ports.map(port => port.id)))
  patch(doc => ({ ...doc, equipment: doc.equipment.map(e => e.id === item.id ? { ...e, ports: [...e.ports, { id: portId, medium: 'air', role: 'bidirectional' }] } : e) }))
}
function addProperty(owner: string) {
  const doc = cloneDocument()
  const id = makeLocalId(`${owner}-property`, new Set(doc.properties.map(item => item.id)))
  doc.properties.push({ id, owner, name: 'New property', quantityKind: '', unit: '', value: null })
  updateProject(doc)
}
function addSensor(owner: string, observesId: string) {
  const doc = cloneDocument()
  const source = doc.properties.find(property => property.id === observesId)
  if (!source) return
  const propertyId = makeLocalId(`${owner}-${source.id}-reading`, new Set(doc.properties.map(item => item.id)))
  doc.properties.push({ id: propertyId, owner, name: `${source.name} reading`, quantityKind: source.quantityKind, unit: source.unit, value: null })
  const sensorId = makeLocalId(`${owner}-sensor`, new Set(doc.sensors.map(item => item.id)))
  doc.sensors.push({ id: sensorId, equipment: owner, observes: source.id, property: propertyId })
  updateProject(doc)
}
function changeSensor(sensorId: string, field: 'observes' | 'property', propertyId: string) {
  patch(doc => ({ ...doc, sensors: doc.sensors.map(item => item.id === sensorId ? { ...item, [field]: propertyId } : item) }))
}
function addControl(implementationIri: string) {
  const spec = controlCatalog.value.find(item => item.classIri === implementationIri)
  const host = selectedEquipment.value
  if (!spec || !host) return
  const doc = cloneDocument()
  const blockId = makeLocalId(`${host.id}-${spec.label}`, new Set(doc.functionBlocks.map(item => item.id)))
  const bindings: { port: string; property: string }[] = []
  const boundProperties = new Set<string>()
  for (const port of spec.ports) {
    if (!port.required && port.direction === 'input') continue
    let target = port.direction === 'output' && port.actuationTargetTemplate
      ? doc.equipment.find(item => item.template === port.actuationTargetTemplate)
      : host
    if (!target && port.direction === 'output' && port.actuationTargetTemplate) {
      const template = equipmentCatalog.value.find(item => item.id === port.actuationTargetTemplate)
      if (template) {
        const targetId = makeLocalId(template.id, new Set(doc.equipment.map(item => item.id)))
        target = { id: targetId, template: template.id, name: template.s223_class, layout: { x: host.layout.x + 210, y: host.layout.y }, brickContainer: null, ports: equipmentPorts(template) }
        doc.equipment.push(target)
      }
    }
    if (!target) continue
    let property = doc.properties.find(item => item.owner === target.id && item.quantityKind === port.quantityKind && item.unit === port.unit && !boundProperties.has(item.id))
    if (!property) {
      const id = makeLocalId(`${target.id}-${port.name}`, new Set(doc.properties.map(item => item.id)))
      property = { id, owner: target.id, name: port.name, quantityKind: port.quantityKind, unit: port.unit, value: null }
      doc.properties.push(property)
    }
    bindings.push({ port: port.name, property: property.id })
    boundProperties.add(property.id)
  }
  doc.functionBlocks.push({ id: blockId, equipment: host.id, classIri: spec.classIri, bindings })
  updateProject(doc)
}
function addZone() {
  const doc = cloneDocument()
  const id = makeLocalId('zone', new Set(doc.zones.map(item => item.id)))
  const template = equipmentCatalog.value.find(item => item.id === 'zone-air-space')
  const airSpace = makeLocalId('zone-air-space', new Set(doc.equipment.map(item => item.id)))
  if (template) doc.equipment.push({ id: airSpace, template: template.id, name: 'Zone air space', layout: { x: 610, y: 330 + doc.zones.length * 150 }, brickContainer: null, ports: equipmentPorts(template) })
  doc.zones.push({ id, name: 'New zone', airSpace: template ? airSpace : null })
  updateProject(doc); choose('zone', id)
}
function addWaypoint(connection: Connection) {
  const route = [...connection.route, { x: 280, y: 260 }]
  patch(doc => ({ ...doc, connections: doc.connections.map(item => item.id === connection.id ? { ...item, route } : item) }))
}
function changeWaypoint(connection: Connection, index: number, axis: 'x' | 'y', value: number) {
  const route = replaceRoutePoint(connection.route, index, { ...connection.route[index], [axis]: value })
  patch(doc => ({ ...doc, connections: doc.connections.map(item => item.id === connection.id ? { ...item, route } : item) }))
}
function removeWaypoint(connection: Connection, index: number) {
  patch(doc => ({ ...doc, connections: doc.connections.map(item => item.id === connection.id ? { ...item, route: item.route.filter((_, i) => i !== index) } : item) }))
}
function equipmentForSource(sourceId: string) {
  const base = `urn:pid:${project.value.project.id}:entity:`
  return project.value.equipment.find(item => sourceId === item.id || sourceId === `${base}${item.id}` || sourceId.endsWith(`/${item.id}`) || sourceId.endsWith(`#${item.id}`))
}
function focusBrickSource(sourceId: string) {
  brickSourceFocus.value = sourceId
  const equipment = equipmentForSource(sourceId)
  if (equipment) { brickView.value = false; choose('equipment', equipment.id); return }
  const system = project.value.systems?.find(item => sourceId === item.id || sourceId === `urn:pid:${project.value.project.id}:entity:${item.id}`)
  if (system) { brickView.value = false; choose('system', system.id) }
}
function openBrickView() { brickView.value = true }

function exportFile(name: string, content: string, type: string) {
  const url = URL.createObjectURL(new Blob([content], { type })); const anchor = document.createElement('a'); anchor.href = url; anchor.download = name; anchor.click(); URL.revokeObjectURL(url)
}
function exportJson() { exportFile(`${project.value.project.id}.json`, JSON.stringify(project.value, null, 2), 'application/json'); notice.value = 'Project JSON exported.' }
function exportTurtle() { if (compileResult.value?.turtle) { exportFile(`${project.value.project.id}.ttl`, compileResult.value.turtle, 'text/turtle'); notice.value = 'Compiled Turtle exported.' } }
function exportImportedTurtle() { if (readOnlyGraph.value) exportFile('imported-graph.ttl', readOnlyGraph.value, 'text/turtle') }
function openTurtle(event?: MouseEvent) { turtleTrigger.value = event?.currentTarget as HTMLElement ?? null; turtleText.value = ''; turtleOpen.value = true; nextTick(() => turtleArea.value?.focus()) }
function closeTurtle() { turtleOpen.value = false; nextTick(() => turtleTrigger.value?.focus()) }
async function applyTurtle() {
  const result = await importTurtleProject(turtleText.value)
  notice.value = result === 'editable' ? 'Turtle imported as an editable project.' : result === 'readonly' ? 'Turtle preserved in read-only mode.' : 'Turtle import failed. Review import diagnostics.'
  if (result !== 'error') { closeTurtle(); fitDiagram() }
}
function openJson(event?: MouseEvent) { modalTrigger.value = event?.currentTarget as HTMLElement ?? null; jsonText.value = JSON.stringify(project.value, null, 2); jsonOpen.value = true; nextTick(() => jsonTextarea.value?.focus()) }
function closeJson() { jsonOpen.value = false; nextTick(() => modalTrigger.value?.focus()) }
function moveSelectedBy(dx: number, dy: number) { keepCamera(); if (selectedSystem.value) { updateProject(translateSystem(project.value, selectedSystem.value.id, { x: dx, y: dy })); return }; const item = selectedEquipment.value; if (item) patch(doc => systemFrames.value.some(frame => frame.kind === 'physicalAssembly' && frame.id === item.id) ? translatePhysical(doc, item.id, { x: dx, y: dy }) : moveEquipment(doc, item.id, item.layout.x + dx, item.layout.y + dy)) }
function changeProperty(propertyId: string, field: 'name' | 'value' | 'quantityKind' | 'unit', value: string) { patch(doc => ({ ...doc, properties: doc.properties.map(item => item.id === propertyId ? { ...item, [field]: value || (field === 'value' ? null : value) } : item) })) }
function removeProperty(propertyId: string) {
  patch(doc => ({
    ...doc,
    properties: doc.properties.filter(item => item.id !== propertyId),
    sensors: doc.sensors.filter(item => item.property !== propertyId && item.observes !== propertyId),
    functionBlocks: doc.functionBlocks.filter(block => !block.bindings.some(binding => binding.property === propertyId)),
  }))
}
function removeSensor(sensorId: string) { patch(doc => ({ ...doc, sensors: doc.sensors.filter(item => item.id !== sensorId) })) }
function removeControl(blockId: string) { patch(doc => ({ ...doc, functionBlocks: doc.functionBlocks.filter(item => item.id !== blockId) })) }
function controlPortSpec(blockIri: string, port: string) { return controlCatalog.value.find(item => item.classIri === blockIri)?.ports.find(item => item.name === port) }
function changeBinding(blockId: string, port: string, property: string) { patch(doc => ({ ...doc, functionBlocks: doc.functionBlocks.map(block => block.id === blockId ? { ...block, bindings: block.bindings.map(binding => binding.port === port ? { ...binding, property } : binding) } : block) })) }
async function applyJson() { const ok = await importProject(jsonText.value); notice.value = ok ? 'Project imported.' : 'Import failed. Review diagnostics.'; if (ok) { jsonOpen.value = false; fitDiagram() } }
async function importFile(event: Event) {
  const file = (event.target as HTMLInputElement).files?.[0]; if (!file) return
  const text = await file.text()
  const turtle = /\.(ttl|nt|n3|trig)$/i.test(file.name) || file.type === 'text/turtle'
  const result = turtle ? await importTurtleProject(text) : await importProject(text)
  notice.value = turtle ? `Turtle import: ${result}.` : result ? `Imported ${file.name}.` : `Could not import ${file.name}.`
  if (result && result !== 'error') fitDiagram()
  ;(event.target as HTMLInputElement).value = ''
}
function keydown(event: KeyboardEvent) {
  if (event.key === 'Escape' && (jsonOpen.value || outputOpen.value || turtleOpen.value)) { event.preventDefault(); if (jsonOpen.value) closeJson(); else if (turtleOpen.value) closeTurtle(); else { outputOpen.value = false; nextTick(() => outputTrigger.value?.focus()) }; return }
  if (event.key === 'Tab' && (jsonOpen.value || outputOpen.value || turtleOpen.value)) {
    const dialog = document.querySelector<HTMLElement>('.modal[role="dialog"]')
    const focusable = dialog ? [...dialog.querySelectorAll<HTMLElement>('button:not([disabled]), textarea:not([disabled]), input:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"])')] : []
    if (focusable.length) {
      const first = focusable[0], last = focusable[focusable.length - 1]
      if (!dialog?.contains(document.activeElement)) { event.preventDefault(); (event.shiftKey ? last : first).focus() }
      else if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus() }
      else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus() }
    }
    return
  }
  const target = event.target as HTMLElement
  if (target.matches('input, textarea, select') || event.metaKey || event.ctrlKey || event.altKey) {
    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'z') { event.preventDefault(); event.shiftKey ? redo() : undo() }
    return
  }
  if (event.key === 'Delete' && selectedEquipment.value) removeEquipment(selectedEquipment.value.id)
  if (['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(event.key) && (selectedEquipment.value || selectedSystem.value)) { event.preventDefault(); moveSelectedBy(event.key === 'ArrowLeft' ? -10 : event.key === 'ArrowRight' ? 10 : 0, event.key === 'ArrowUp' ? -10 : event.key === 'ArrowDown' ? 10 : 0) }
  if (event.key === 'Escape') { linking.value = null; selectedId.value = null }
}
onMounted(() => window.addEventListener('keydown', keydown))
onUnmounted(() => window.removeEventListener('keydown', keydown))
</script>

<template>
  <section class="editor-page">
    <header class="topbar">
      <div class="project-title"><DraftInput aria-label="Project name" :model-value="project.project.name" :readonly="!!readOnlyGraph" @commit="patch(doc => ({ ...doc, project: { ...doc.project, name: $event } }))" /><span class="save-state">{{ readOnlyGraph ? 'Read-only RDF graph' : saveStatus }}</span></div>
      <div class="toolbar" aria-label="Project actions">
        <button class="quiet" :disabled="!!readOnlyGraph || !canUndo" title="Undo (Ctrl/Cmd+Z)" @click="undo"><span>Undo</span></button>
        <button class="quiet" :disabled="!!readOnlyGraph || !canRedo" title="Redo (Ctrl/Cmd+Shift+Z)" @click="redo"><span>Redo</span></button>
        <button class="quiet" :disabled="!!readOnlyGraph" @click="openJson($event)">Project JSON</button>
        <button class="quiet" @click="fileInput?.click()">Import file</button><input ref="fileInput" class="sr-only" type="file" aria-label="Import project file" accept="application/json,.json,.ttl,.nt,.n3,.trig,text/turtle" @change="importFile" />
        <button class="quiet" @click="openTurtle($event)">Import Turtle</button>
        <button class="compile-button" :disabled="!!readOnlyGraph" @click="runCompile">Compile model</button>
      </div>
    </header>
    <section v-if="readOnlyGraph !== null" class="readonly-graph panel" aria-label="Preserved RDF graph">
      <div class="section-heading"><div><span class="eyebrow">READ-ONLY TURTLE</span><h1>Imported RDF graph preserved</h1></div><button class="quiet" @click="exportImportedTurtle">Download Turtle</button></div>
      <p>This graph could not be represented by the editable project model. Its normalized Turtle is preserved in full; model editing is paused while this graph is active.</p>
      <div v-if="importDiagnostics.length" class="import-diagnostics"><h2>Import information</h2><p v-for="(item, index) in importDiagnostics" :key="`${item.code}-${index}`"><strong>{{ item.code }}</strong> — {{ item.message }}</p></div>
      <textarea aria-label="Preserved Turtle graph" readonly :value="readOnlyGraph" spellcheck="false"></textarea>
      <div class="modal-actions"><button class="quiet" :disabled="graphValidationState === 'Validating RDF'" @click="validateReadOnlyGraph">{{ graphValidationState === 'Validating RDF' ? 'Validating…' : 'Validate RDF' }}</button><button class="compile-button" @click="exitReadOnlyGraph">Return to editor</button></div>
      <SemanticReportView :result="graphValidation" />
      <ul v-if="graphValidation?.diagnostics.length" class="import-diagnostics"><li v-for="(item, index) in graphValidation.diagnostics" :key="index">{{ item.code }} — {{ item.message }}</li></ul>
    </section>
    <section v-else class="workspace">
      <aside class="palette panel">
        <div class="section-heading"><div><span class="eyebrow">BUILDING SYSTEM</span><h1>Equipment</h1></div><span class="count">{{ project.equipment.length }}</span></div>
        <label class="search-label"><span class="sr-only">Search equipment</span><input placeholder="Search equipment" @input="catalogSearch = ($event.target as HTMLInputElement).value" /></label>
        <div class="catalog-list">
          <button v-for="item in filteredCatalog" :key="item.id" class="catalog-item" @click="addEquipment(item.id)"><span class="catalog-icon">▤</span><span><strong>{{ item.s223_class }}</strong><small>{{ item.ports.length }} ports · {{ item.id }}</small></span><span class="add-mark">+</span></button>
        </div>
        <div class="palette-footer"><span class="status-dot"></span>Equipment catalog</div><button class="quiet palette-action" @click="addSystem">Add System</button><button v-for="system in project.systems" :key="system.id" class="catalog-item system-choice" @click="choose('system', system.id)">{{ system.name }} · System</button><button class="quiet palette-action" @click="addZone">+ Add zone</button><button v-for="zone in project.zones" :key="zone.id" class="catalog-item zone-item" @click="choose('zone', zone.id)">⌂ <span>{{ zone.name }}</span></button>
      </aside>
      <section class="canvas-panel panel" aria-label="System diagram editor">
        <div class="canvas-toolbar">
          <div class="view-tabs"><button :class="{ active: !brickView }" @click="brickView = false">System diagram</button><button :class="{ active: brickView }" @click="openBrickView">Brick view</button></div>
          <div class="canvas-actions"><span v-if="linking" class="link-hint">Choose destination port</span><button class="icon-button" aria-label="Pan left" @click="keepCamera(); pan = { ...pan, x: pan.x + 36 }">Pan left</button><button class="icon-button" aria-label="Pan right" @click="keepCamera(); pan = { ...pan, x: pan.x - 36 }">Pan right</button><button class="icon-button" aria-label="Zoom out" @click="keepCamera(); zoom = Math.max(.45, zoom - .1)">−</button><span class="zoom-value">{{ Math.round(zoom * 100) }}%</span><button class="icon-button" aria-label="Zoom in" @click="keepCamera(); zoom = Math.min(1.8, zoom + .1)">+</button><button class="icon-button" aria-label="Fit diagram" @click="fitDiagram">⌗</button></div>
        </div>
        <svg ref="svg" class="diagram" :viewBox="diagramViewBox" role="application" aria-label="Equipment diagram. Drag equipment to move it. Click two ports to connect them." @pointerdown="beginPan" @pointermove="pointerMove" @pointerup="pointerUp" @pointercancel="pointerUp" @wheel.prevent="wheel">
          <CanvasGrid :view-box="diagramViewBox" :pan="pan" :zoom="zoom" />
          <defs><marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="5" markerHeight="5" orient="auto-start-reverse"><path d="M 0 0 L 10 5 L 0 10 z" fill="currentColor" /></marker></defs>
          <g class="diagram-world" :transform="`translate(${pan.x} ${pan.y}) scale(${zoom})`">
            <SystemFrame v-for="frame in systemFrames" :key="frame.id" :frame="frame" :selected="selectedId === frame.id && selectedKind === (frame.kind === 'physicalAssembly' ? 'equipment' : 'system')" :type-label="frame.kind === 'physicalAssembly' ? equipmentLabel(project.equipment.find(item => item.id === frame.id)!, equipmentCatalog) : frame.typeLabel" :continuations="canvas.continuations(frame)" @select="chooseEntity" @drag="canvas.beginSystemDrag" @connect="connectBoundary" @inspect-assembly="choose('equipment', $event)" />
            <BrickCanvasOverlay v-if="brickView && brickProjection" :brick="brickProjection" :document="canvas.draft.value" :frames="systemFrames" @select="focusBrickSource" />
            <g v-for="connection in project.connections" :key="connection.id" class="connection" :class="{ selected: selectedId === connection.id && selectedKind === 'connection' }" :data-target="connection.id" :data-medium="connectionMedium(connection)" role="button" tabindex="0" :aria-label="`Connection ${connection.id}, ${connection.from.equipment} to ${connection.to.equipment}`" @keydown.enter.stop="choose('connection', connection.id)" @click.stop="choose('connection', connection.id)"><path class="connection-hit" :d="connectionPath(connection)" /><path class="connection-line" :d="connectionPath(connection)" marker-end="url(#arrow)" /><title>{{ connection.from.equipment }}.{{ connection.from.port }} → {{ connection.to.equipment }}.{{ connection.to.port }}</title></g>
            <g v-for="item in visibleEquipment" :key="item.id" class="equipment-card" :class="{ selected: selectedId === item.id && selectedKind === 'equipment', focused: focusTarget === item.id }" :transform="`translate(${layoutOf(item).x} ${layoutOf(item).y})`" :data-target="item.id" @pointerdown="canvas.beginDrag($event, item)" @click.stop="choose('equipment', item.id)">
              <g class="equipment-card-button" tabindex="0" role="button" @click.stop="choose('equipment', item.id)" @keydown.enter.stop="choose('equipment', item.id)"><rect class="card-shell" width="154" height="94" rx="9" /><rect class="card-accent" width="3" height="94" rx="2" /><text :id="`equipment-type-${item.id}`" class="equipment-type" x="14" y="24">{{ equipmentLabel(item, equipmentCatalog).toUpperCase() }}</text><text :id="`equipment-name-${item.id}`" class="equipment-name" x="14" y="48">{{ item.name.length > 19 ? item.name.slice(0, 18) + '…' : item.name }}</text><text :id="`equipment-id-${item.id}`" class="equipment-id" x="14" y="69">{{ item.id }}</text></g>
              <g v-for="port in item.ports" :key="port.id" class="port-hit" :class="{ linking: linking?.equipment === item.id && linking.port === port.id }" :transform="`translate(${portLocalPosition(item, port.id).x}, ${portLocalPosition(item, port.id).y})`" tabindex="0" role="button" :aria-label="`${item.name} ${port.id}, ${port.medium} ${port.role}`" @pointerdown.stop @click.stop="endpointClick(item, port.id)" @keydown.enter.stop="endpointClick(item, port.id)"><circle r="7" /><circle class="port-dot" r="3" /><text :x="port.role === 'outlet' ? 10 : -10" y="3" :text-anchor="port.role === 'outlet' ? 'start' : 'end'">{{ port.id }}</text><title>{{ port.medium }} · {{ port.role }} — click to connect</title></g>
            </g>
          </g>
          <g v-if="project.equipment.length === 0" class="empty-canvas"><rect x="300" y="245" width="520" height="190" rx="14"/><text x="560" y="315" text-anchor="middle" class="empty-title">Start with a piece of equipment</text><text x="560" y="350" text-anchor="middle">Choose a catalog item to place it on this canvas.</text></g>
        </svg>
        <div v-if="brickView" class="brick-artifact-list">
          <template v-if="brickProjection"><p class="artifact-provenance">{{ brickProjection.sourceOntology }} · {{ brickProjection.sourceVersion }} · generated Brick projection</p><p v-if="brickUpdating" class="artifact-provenance" role="status">{{ brickStatus }}. The previous Brick projection remains visible until refreshed.</p>
            <button v-for="entity in brickProjection.entities" :key="entity.sourceId" class="brick-source" @click="focusBrickSource(entity.sourceId)"><strong>{{ entity.label }}</strong><span>{{ entity.classIri }}</span><code>{{ entity.sourceId }}</code></button>
            <div v-for="(relationship, index) in brickProjection.relationships" :key="`${relationship.sourceId}-${index}`" class="brick-relationship"><button @click="focusBrickSource(relationship.sourceId)"><code>{{ relationship.sourceId }}</code></button><span>{{ relationship.predicateIri }}</span><button @click="focusBrickSource(relationship.targetId)"><code>{{ relationship.targetId }}</code></button><small v-for="source in relationship.sourceIds" :key="source">Source: {{ source }}</small></div>
          </template><p v-else class="artifact-provenance">Generating the Rust Brick projection…</p>
        </div>
        <div class="canvas-status"><span>{{ outputCount }} diagram items</span><span>{{ engineState }}</span><span class="legend"><i></i> Air <i class="water"></i> Water</span></div>
      </section>
      <aside class="inspector panel">
        <div class="inspector-heading"><div><span class="eyebrow">MODEL DETAILS</span><h2>Inspector</h2></div><span class="selection-badge">{{ selectedId ? selectedKind : '—' }}</span></div>
        <div v-if="selectedEquipment" class="inspector-content">
          <div class="equipment-summary"><span class="summary-icon">▤</span><div><strong>{{ equipmentLabel(selectedEquipment, equipmentCatalog) }}</strong><small>{{ selectedEquipment.template }}</small></div></div>
          <label>Display name<DraftInput :model-value="selectedEquipment.name" @commit="setField('name', $event)" /></label>
          <label>Local identifier<input :value="selectedEquipment.id" readonly /></label>
          <div class="position-editor"><label>Layout X<input type="number" :value="layoutValue(selectedEquipment, 'x')" @input="setLayoutDraft(selectedEquipment!, 'x', ($event.target as HTMLInputElement).value)" @change="commitLayout(selectedEquipment!)" /></label><label>Layout Y<input type="number" :value="layoutValue(selectedEquipment, 'y')" @input="setLayoutDraft(selectedEquipment!, 'y', ($event.target as HTMLInputElement).value)" @change="commitLayout(selectedEquipment!)" /></label></div>
          <PhysicalContainmentEditor :document="project" :equipment="selectedEquipment" :catalog="equipmentCatalog" @update="updateProject" @select="choose('equipment', $event)" />
          <label>Brick container<select :value="selectedEquipment.brickContainer ?? ''" @change="patch(doc => ({ ...doc, equipment: doc.equipment.map(e => e.id === selectedEquipment!.id ? { ...e, brickContainer: ($event.target as HTMLSelectElement).value || null } : e), brickContainers: doc.brickContainers.map(b => ({ ...b, members: ($event.target as HTMLSelectElement).value === b.id ? [...new Set([...b.members, selectedEquipment!.id])] : b.members.filter(member => member !== selectedEquipment!.id) })) }))"><option value="">No container</option><option v-for="container in project.brickContainers" :key="container.id" :value="container.id">{{ container.name }}</option></select></label>
          <div class="subheading"><div><strong>Ports</strong><small>{{ selectedEquipment.ports.length }} declared</small></div><button class="text-button" @click="addPort">+ Add port</button></div>
          <div v-if="selectedEquipment.ports.length" class="port-editor"><div v-for="(port, index) in selectedEquipment.ports" :key="index" class="port-row"><DraftInput :model-value="port.id" :aria-label="`Port ${index + 1} identifier`" @commit="editPort(selectedEquipment!, index, 'id', $event)" /><select :value="port.medium" :aria-label="`Port ${index + 1} medium`" @change="editPort(selectedEquipment!, index, 'medium', ($event.target as HTMLSelectElement).value)"><option>air</option><option>water</option><option>electricity</option><option>control</option></select><select :value="port.role" :aria-label="`Port ${index + 1} role`" @change="editPort(selectedEquipment!, index, 'role', ($event.target as HTMLSelectElement).value)"><option>inlet</option><option>outlet</option><option>bidirectional</option></select></div></div><p v-else class="empty-hint">This catalog item has no physical connection ports.</p>
          <div class="semantic-editor"><div class="subheading"><div><strong>Owned properties</strong><small>Project semantic data</small></div><button class="text-button" @click="addProperty(selectedEquipment!.id)">+ Add property</button></div><div v-for="property in ownedProperties" :key="property.id" class="property-card" :data-target="property.id"><div class="property-heading"><strong>{{ property.id }}</strong><button class="text-button" :aria-label="`Remove property ${property.id}`" @click="removeProperty(property.id)">Remove</button></div><label>Name<DraftInput :model-value="property.name" @commit="changeProperty(property.id, 'name', $event)" /></label><label>Value<DraftInput :model-value="property.value ?? ''" @commit="changeProperty(property.id, 'value', $event)" /></label><label>Quantity kind<DraftInput :model-value="property.quantityKind" @commit="changeProperty(property.id, 'quantityKind', $event)" /></label><label>Unit<DraftInput :model-value="property.unit" @commit="changeProperty(property.id, 'unit', $event)" /></label></div></div>
          <div class="semantic-editor"><div class="subheading"><div><strong>Sensors</strong><small>Observation bindings</small></div></div><label>Observed property<select v-model="sensorObservedProperty"><option value="">Choose property</option><option v-for="property in project.properties" :key="property.id" :value="property.id">{{ property.name }} · {{ property.unit || 'unit not set' }}</option></select></label><button class="text-button" :disabled="!sensorObservedProperty" @click="addSensor(selectedEquipment!.id, sensorObservedProperty)">+ Add sensor binding</button><div v-for="sensor in hostedSensors" :key="sensor.id" class="property-card" :data-target="sensor.id"><div class="property-heading"><strong>{{ sensor.id }}</strong><button class="text-button" :aria-label="`Remove sensor ${sensor.id}`" @click="removeSensor(sensor.id)">Remove</button></div><label>Observes<select :value="sensor.observes" @change="changeSensor(sensor.id, 'observes', ($event.target as HTMLSelectElement).value)"><option v-for="property in project.properties" :key="property.id" :value="property.id">{{ property.id }}</option></select></label><label>Output property<select :value="sensor.property" @change="changeSensor(sensor.id, 'property', ($event.target as HTMLSelectElement).value)"><option v-for="property in project.properties" :key="property.id" :value="property.id">{{ property.id }}</option></select></label></div></div>
          <div class="semantic-editor"><div class="subheading"><div><strong>Control functions</strong><small>Catalog implementations</small></div><select aria-label="Add control function" value="" @change="addControl(($event.target as HTMLSelectElement).value); ($event.target as HTMLSelectElement).value = ''"><option value="">+ Add control</option><option v-for="control in controlCatalog" :key="control.classIri" :value="control.classIri">{{ control.label }}</option></select></div><div v-for="block in hostedBlocks" :key="block.id" class="property-card" :data-target="block.id"><div class="property-heading"><strong>{{ block.id }}</strong><button class="text-button" :aria-label="`Remove control function ${block.id}`" @click="removeControl(block.id)">Remove</button></div><small class="class-iri">{{ block.classIri }}</small><label v-for="binding in block.bindings" :key="binding.port">{{ binding.port }} · {{ controlPortSpec(block.classIri, binding.port)?.direction }} · {{ controlPortSpec(block.classIri, binding.port)?.quantityKind }} · {{ controlPortSpec(block.classIri, binding.port)?.unit }} · {{ controlPortSpec(block.classIri, binding.port)?.required ? 'required' : 'optional' }}<select :value="binding.property" @change="changeBinding(block.id, binding.port, ($event.target as HTMLSelectElement).value)"><option v-for="property in project.properties" :key="property.id" :value="property.id">{{ property.id }} · {{ property.unit || 'unit not set' }}</option></select></label></div></div>
          <div class="inspector-note"><span>↗</span><p>Connection compatibility and model rules are reported in Model checks.</p></div>
          <button class="danger-button" @click="removeEquipment(selectedEquipment!.id)">Remove equipment</button>
        </div>
        <SystemInspector v-else-if="selectedSystem || creatingSystem" class="inspector-content" :document="project" :system="creatingSystem ? null : selectedSystem" :equipment-catalog="equipmentCatalog" :control-catalog="controlCatalog" @update="updateProject" @select="chooseEntity" @close="closeSystem" />
        <div v-else-if="selectedConnection" class="inspector-content"><div class="equipment-summary"><span class="summary-icon">⤳</span><div><strong>Directed connection</strong><small>{{ selectedConnection.id }}</small></div></div><dl><dt>From</dt><dd>{{ selectedConnection.from.equipment }} · {{ selectedConnection.from.port }}</dd><dt>To</dt><dd>{{ selectedConnection.to.equipment }} · {{ selectedConnection.to.port }}</dd></dl><p class="empty-hint">Connection direction follows the selected source and destination ports.</p><div class="subheading"><div><strong>Route waypoints</strong><small>{{ selectedConnection.route.length }} intermediate points</small></div><button class="text-button" @click="addWaypoint(selectedConnection!)">+ Add waypoint</button></div><div v-for="(point, index) in selectedConnection.route" :key="index" class="waypoint-row"><label>Point {{ index + 1 }} X<DraftInput type="number" :model-value="point.x" @commit="changeWaypoint(selectedConnection!, index, 'x', Number($event))" /></label><label>Y<DraftInput type="number" :model-value="point.y" @commit="changeWaypoint(selectedConnection!, index, 'y', Number($event))" /></label><button class="text-button" :aria-label="`Remove waypoint ${index + 1}`" @click="removeWaypoint(selectedConnection!, index)">Remove</button></div><button class="danger-button" @click="deleteConnection(selectedConnection!.id)">Remove connection</button></div>
        <div v-else-if="selectedContainer" class="inspector-content"><div class="equipment-summary"><span class="summary-icon">▦</span><div><strong>{{ selectedContainer.name }}</strong><small>Brick presentation grouping</small></div></div><label>Brick class IRI<input :value="selectedContainer.brickClassIri" readonly /></label><div class="subheading"><div><strong>Members</strong><small>{{ selectedContainer.members.length }} equipment items</small></div></div><p v-for="member in selectedContainer.members" :key="member" class="member-row">{{ project.equipment.find(item => item.id === member)?.name ?? member }}</p><p class="empty-hint">This is the Brick grouping stored in the project. It does not infer classifications.</p></div>
        <div v-else-if="selectedZone" class="inspector-content"><div class="equipment-summary"><span class="summary-icon">⌂</span><div><strong>Served zone</strong><small>{{ selectedZone.id }}</small></div></div><label>Zone name<DraftInput :model-value="selectedZone.name" @commit="patch(doc => ({ ...doc, zones: doc.zones.map(zone => zone.id === selectedZone!.id ? { ...zone, name: $event } : zone) }))" /></label><label>Enclosed DomainSpace<select :value="selectedZone.airSpace ?? ''" @change="patch(doc => ({ ...doc, zones: doc.zones.map(zone => zone.id === selectedZone!.id ? { ...zone, airSpace: ($event.target as HTMLSelectElement).value || null } : zone) }))"><option value="">None</option><option v-for="space in project.equipment.filter(item => item.template === 'zone-air-space')" :key="space.id" :value="space.id">{{ space.name }} · {{ space.id }}</option></select></label></div>
        <div v-else class="inspector-empty"><span class="empty-orbit">⌖</span><strong>Nothing selected</strong><p>Select a System, equipment, or a connection to inspect its project data.</p><div class="shortcut"><kbd>Click port</kbd><span>then another port to connect</span></div></div>
      </aside>
    </section>
    <SemanticReportView v-if="!readOnlyGraph" :result="compileResult" />
    <section v-if="!readOnlyGraph" class="bottom-area">
      <div class="diagnostics-panel panel"><div class="bottom-heading"><div><span class="eyebrow">MODEL CHECKS</span><h2>Model checks <span>{{ diagnostics.length }}</span></h2></div><span class="engine-pill" :class="{ ready: engineState.includes('ready') }"><i></i>{{ engineState }}</span></div><div v-if="diagnostics.length" class="diagnostic-list"><button v-for="(item, index) in diagnostics" :key="`${item.code}-${index}`" class="diagnostic" :class="item.severity" :data-target="item.targets[0]" @click="item.targets[0] && focusTargetId(item.targets[0])"><span class="severity-mark">{{ item.severity === 'error' ? '!' : item.severity === 'warning' ? '△' : 'i' }}</span><span><strong>{{ item.code }}</strong><small>{{ item.message }}</small></span><span v-if="item.targets.length" class="target-id">{{ item.targets.join(', ') }}</span></button></div><div v-else class="no-diagnostics"><span>✓</span><div><strong>No diagnostics</strong><small>No structural diagnostics were returned for this project.</small></div></div></div>
      <div class="export-panel panel"><div class="bottom-heading"><div><span class="eyebrow">COMPILED OUTPUT</span><h2>S223 Turtle</h2></div><span class="output-state" :class="{ available: !!compileResult?.turtle }">{{ compileResult?.turtle ? 'Available' : 'Unavailable' }}</span></div><p>Deterministic output from the Rust compiler.</p><div class="export-actions"><button class="quiet" :disabled="!compileResult?.turtle" @click="outputTrigger = $event.currentTarget as HTMLElement; outputOpen = true">View output</button><button class="quiet" :disabled="!compileResult?.turtle" @click="exportTurtle">Export .ttl</button><button class="quiet" :disabled="!!readOnlyGraph" @click="exportJson">Export JSON</button></div></div>
    </section>
    <footer v-if="!readOnlyGraph" class="page-footer"><span><span class="status-dot"></span>{{ saveStatus }}</span><span>Project model is the source · S223 is compiled output</span><div><button @click="loadReference(); fitDiagram()">Load reference</button><button @click="loadBranched(); fitDiagram()">Load branched example</button><button @click="resetProject(); fitDiagram()">New project</button></div></footer>
    <p class="sr-only" aria-live="polite">{{ notice }}</p>
    <div v-if="jsonOpen" class="modal-backdrop" @click.self="closeJson"><section class="modal" role="dialog" aria-modal="true" aria-labelledby="json-title"><div class="modal-heading"><div><span class="eyebrow">PROJECT DATA</span><h2 id="json-title">Import or inspect JSON</h2></div><button class="icon-button" aria-label="Close" @click="closeJson">×</button></div><p>Import runs the Rust migration and validation path before replacing this project.</p><textarea ref="jsonTextarea" v-model="jsonText" spellcheck="false" aria-label="Project JSON"></textarea><div class="modal-actions"><button class="quiet" @click="jsonText = JSON.stringify(project, null, 2)">Refresh from project</button><button class="compile-button" @click="applyJson">Import JSON</button></div></section></div>
    <div v-if="turtleOpen" class="modal-backdrop" @click.self="closeTurtle"><section class="modal" role="dialog" aria-modal="true" aria-labelledby="turtle-title"><div class="modal-heading"><div><span class="eyebrow">RDF IMPORT</span><h2 id="turtle-title">Import Turtle</h2></div><button class="icon-button" aria-label="Close" @click="closeTurtle">Close</button></div><p>Rust will import a losslessly editable model when possible. Otherwise the complete normalized graph stays available in read-only mode.</p><textarea ref="turtleArea" v-model="turtleText" spellcheck="false" aria-label="Turtle source" placeholder="Paste Turtle RDF here"></textarea><div v-if="importDiagnostics.length" class="import-diagnostics"><p v-for="(item, index) in importDiagnostics" :key="`${item.code}-${index}`">{{ item.code }} — {{ item.message }}</p></div><div class="modal-actions"><button class="quiet" @click="closeTurtle">Cancel</button><button class="compile-button" @click="applyTurtle">Import graph</button></div></section></div>
    <div v-if="outputOpen" class="modal-backdrop" @click.self="outputOpen = false; nextTick(() => outputTrigger?.focus())"><section class="modal output-modal" role="dialog" aria-modal="true" aria-labelledby="output-title"><div class="modal-heading"><div><span class="eyebrow">COMPILED OUTPUT</span><h2 id="output-title">S223 Turtle</h2></div><button class="icon-button" aria-label="Close" @click="outputOpen = false; nextTick(() => outputTrigger?.focus())">×</button></div><pre tabindex="0" aria-label="Compiled Turtle output">{{ compileResult?.turtle }}</pre><div class="modal-actions"><button class="compile-button" @click="exportTurtle">Export Turtle</button></div></section></div>
  </section>
</template>

<style scoped>
.editor-page{min-height:100vh;padding:18px 22px 12px;color:var(--ace-text);font-size:16px}.topbar{height:68px;display:flex;align-items:center;gap:26px;padding:0 18px;background:var(--ace-bg-elevated);border:1px solid var(--ace-border);border-radius:var(--ace-radius-lg);box-shadow:var(--ace-shadow)}.brand{display:flex;align-items:center;gap:11px;text-decoration:none;font:700 17px var(--ace-font-heading);white-space:nowrap}.brand img{width:32px;height:32px}.project-title{display:flex;flex-direction:column;flex:1;min-width:180px}.project-title input{padding:2px 0;border:0;background:transparent;color:var(--ace-text);font:700 16px var(--ace-font-heading);outline:none}.save-state{color:var(--ace-text-subtle);font-size:13px}.toolbar{display:flex;align-items:center;gap:7px}.toolbar button,.quiet,.compile-button,.icon-button,.text-button,.danger-button{min-height:34px;padding:0 11px;border:1px solid var(--ace-border);border-radius:5px;background:var(--ace-bg-panel);color:var(--ace-text);font-size:14px;font-weight:600;cursor:pointer}.toolbar button:hover,.quiet:hover,.icon-button:hover{border-color:var(--ace-border-strong);background:var(--ace-bg-soft)}button:disabled{opacity:.43;cursor:not-allowed}.toolbar .compile-button,.compile-button{background:var(--ace-primary);color:var(--ace-on-primary);border-color:var(--ace-primary);font-weight:700}.workspace{display:grid;grid-template-columns:225px minmax(400px,1fr) 280px;gap:12px;margin-top:12px;min-height:620px;height:calc(100vh - 300px);max-height:810px}.panel{border:1px solid var(--ace-border);border-radius:var(--ace-radius-lg);background:var(--ace-bg-elevated);overflow:hidden}.palette,.inspector{display:flex;flex-direction:column}.section-heading,.inspector-heading{display:flex;align-items:center;justify-content:space-between;padding:19px 16px 14px}.eyebrow{display:block;color:var(--ace-text-subtle);font-size:14px;font-weight:700;letter-spacing:.12em}.section-heading h1,.inspector-heading h2,.bottom-heading h2{margin:2px 0 0;font:700 18px var(--ace-font-heading)}.count,.selection-badge{padding:3px 8px;border:1px solid var(--ace-border);border-radius:20px;color:var(--ace-text-muted);font-size:13px}.search-label{padding:0 12px 12px}.search-label input{width:100%;height:34px;padding:0 10px;border:1px solid var(--ace-border);border-radius:5px;background:var(--ace-bg);color:var(--ace-text);font-size:14px}.catalog-list{overflow:auto;padding:0 8px}.catalog-item{width:100%;display:flex;align-items:center;gap:9px;padding:10px 7px;border:0;border-radius:6px;background:transparent;color:var(--ace-text);text-align:left;cursor:pointer}.catalog-item:hover{background:var(--ace-surface-hover)}.catalog-icon{display:grid;place-items:center;width:34px;height:34px;border:1px solid var(--ace-border);border-radius:6px;color:var(--ace-secondary);font-size:18px}.catalog-item strong,.catalog-item small,.equipment-summary strong,.equipment-summary small{display:block}.catalog-item strong{font-size:14px}.catalog-item small{margin-top:2px;color:var(--ace-text-subtle);font-size:14px}.add-mark{margin-left:auto;color:var(--ace-primary);font-size:19px}.palette-footer{margin-top:auto;padding:12px 15px;border-top:1px solid var(--ace-border);color:var(--ace-text-subtle);font-size:14px}.status-dot{display:inline-block;width:7px;height:7px;margin-right:6px;border-radius:50%;background:var(--ace-primary)}.canvas-panel{position:relative;display:flex;flex-direction:column;min-width:0}.canvas-toolbar{height:48px;display:flex;justify-content:space-between;align-items:center;padding:0 12px;border-bottom:1px solid var(--ace-border)}.view-tabs{display:flex;gap:3px}.view-tabs button{padding:7px 10px;border:0;border-radius:4px;background:transparent;color:var(--ace-text-subtle);font-size:13px;cursor:pointer}.view-tabs button.active{background:var(--ace-bg-soft);color:var(--ace-text)}.canvas-actions{display:flex;align-items:center;gap:7px}.icon-button{width:29px;min-height:29px;padding:0;font-size:17px}.zoom-value{min-width:38px;text-align:center;color:var(--ace-text-muted);font-size:14px}.link-hint{color:var(--ace-secondary);font-size:14px}.diagram{flex:1;width:100%;min-height:0;touch-action:none;color:var(--ace-secondary);cursor:grab;background-color:var(--ace-bg)}.diagram:active{cursor:grabbing}.equipment-card{cursor:move;outline:none}.equipment-card .card-shell{fill:var(--ace-bg-panel);stroke:var(--ace-border-strong);stroke-width:1.25}.equipment-card:hover .card-shell,.equipment-card.selected .card-shell,.equipment-card:focus .card-shell{stroke:var(--ace-secondary);stroke-width:2}.equipment-card .card-accent{fill:var(--ace-primary)}.equipment-type{fill:var(--ace-secondary);font:700 12px var(--ace-font-body);letter-spacing:.08em}.equipment-name{fill:var(--ace-text);font:600 14px var(--ace-font-body)}.equipment-id{fill:var(--ace-text-subtle);font:12px var(--ace-font-body)}.position-editor{display:grid;grid-template-columns:1fr 1fr;gap:8px}.position-editor label{min-width:0}.semantic-editor{padding-top:4px}.property-card{margin:8px 0;padding:9px;border:1px solid var(--ace-border);border-radius:5px}.property-card>strong{font-size:13px}.property-card label{font-size:13px}.property-card input,.property-card select{font-size:12px}.class-iri{display:block;margin:3px 0;overflow-wrap:anywhere;color:var(--ace-text-subtle);font-size:12px}.port-hit{cursor:crosshair}.port-hit circle:first-child{fill:var(--ace-bg-elevated);stroke:var(--ace-secondary);stroke-width:1.4}.port-hit .port-dot{fill:var(--ace-secondary)}.port-hit text{fill:var(--ace-text-muted);font:12px var(--ace-font-body);paint-order:stroke;stroke:var(--ace-bg);stroke-width:3px;stroke-linejoin:round}.port-hit:hover circle:first-child,.port-hit.linking circle:first-child{fill:var(--ace-primary);stroke:var(--ace-primary)}.port-hit:hover .port-dot,.port-hit.linking .port-dot{fill:var(--ace-on-primary)}.connection-line{fill:none;stroke:var(--ace-secondary);stroke-width:2;opacity:.76}.connection-hit{fill:none;stroke:transparent;stroke-width:15}.connection{cursor:pointer}.connection[data-medium="water"] .connection-line{stroke:#73a7ff}.connection[data-medium="electricity"] .connection-line{stroke:var(--ace-primary)}.connection.selected .connection-line{stroke:var(--ace-primary);stroke-width:3}.brick-group rect{fill:rgba(20,70,160,.08);stroke:var(--ace-secondary);stroke-width:1;stroke-dasharray:6 5}.brick-group text{fill:var(--ace-text-muted);font:12px var(--ace-font-body);transform:translate(0,0)}.empty-canvas rect{fill:var(--ace-bg-panel);stroke:var(--ace-border);stroke-dasharray:6 5}.empty-canvas text{fill:var(--ace-text-muted);font:14px var(--ace-font-body)}.empty-canvas .empty-title{fill:var(--ace-text);font:700 17px var(--ace-font-heading)}.canvas-status{height:31px;display:flex;align-items:center;gap:17px;padding:0 12px;border-top:1px solid var(--ace-border);color:var(--ace-text-subtle);font-size:14px}.legend{margin-left:auto}.legend i{display:inline-block;width:7px;height:7px;margin:0 4px 0 8px;border-radius:50%;background:var(--ace-secondary)}.legend i.water{background:#73a7ff}.inspector-content{overflow:auto;padding:0 14px 15px}.equipment-summary{display:flex;align-items:center;gap:10px;margin-bottom:17px;padding:11px;background:var(--ace-bg-panel);border-radius:6px}.summary-icon{display:grid;place-items:center;width:32px;height:32px;border:1px solid var(--ace-border);border-radius:5px;color:var(--ace-secondary);font-size:18px}.equipment-summary strong{font-size:14px}.equipment-summary small{margin-top:2px;color:var(--ace-text-subtle);font-size:14px}.inspector-content label{display:block;margin:10px 0;color:var(--ace-text-muted);font-size:14px;font-weight:600}.inspector-content input,.inspector-content select{display:block;width:100%;height:33px;margin-top:5px;padding:0 9px;border:1px solid var(--ace-border);border-radius:5px;background:var(--ace-bg);color:var(--ace-text);font-size:13px}.inspector-content input[readonly]{color:var(--ace-text-subtle)}.subheading{display:flex;align-items:center;justify-content:space-between;margin:18px 0 8px;padding-top:12px;border-top:1px solid var(--ace-border)}.subheading strong,.subheading small{display:block}.subheading strong{font-size:13px}.subheading small{color:var(--ace-text-subtle);font-size:14px}.text-button{min-height:27px;padding:0 7px;border-color:var(--ace-secondary-border);color:var(--ace-secondary);font-size:14px}.port-editor{display:flex;flex-direction:column;gap:6px}.port-row{display:grid;grid-template-columns:1fr 68px 80px;gap:4px}.port-row input,.port-row select{min-width:0;height:29px;margin:0;padding:0 5px;font-size:14px}.empty-hint{color:var(--ace-text-subtle);font-size:14px;line-height:1.5}.inspector-note{display:flex;gap:8px;margin:14px 0;padding:9px;border:1px solid var(--ace-secondary-border);border-radius:5px;background:var(--ace-secondary-soft);color:var(--ace-secondary)}.inspector-note p{margin:0;color:var(--ace-text-muted);font-size:14px;line-height:1.45}.danger-button{width:100%;margin-top:10px;border-color:var(--ace-danger-border);background:transparent;color:var(--ace-danger-text);font-size:13px}.danger-button:hover{background:var(--ace-danger-soft)}.inspector-content dl{display:grid;grid-template-columns:45px 1fr;gap:6px;font-size:14px}.inspector-content dt{color:var(--ace-text-subtle)}.inspector-content dd{margin:0;color:var(--ace-text-muted);overflow-wrap:anywhere}.member-row{margin:0;padding:7px 0;border-bottom:1px solid var(--ace-border);font-size:13px}.inspector-empty{display:flex;flex-direction:column;align-items:center;padding:70px 24px 0;text-align:center}.empty-orbit{display:grid;place-items:center;width:46px;height:46px;margin-bottom:16px;border:1px solid var(--ace-border);border-radius:50%;color:var(--ace-secondary);font-size:24px}.inspector-empty strong{font:700 14px var(--ace-font-heading)}.inspector-empty p{color:var(--ace-text-subtle);font-size:13px;line-height:1.55}.shortcut{margin-top:18px;padding:8px;border:1px solid var(--ace-border);border-radius:5px;color:var(--ace-text-subtle);font-size:14px}.shortcut kbd{display:block;margin-bottom:4px;color:var(--ace-text-muted)}.bottom-area{display:grid;grid-template-columns:minmax(0,1fr) 320px;gap:12px;margin-top:12px}.diagnostics-panel,.export-panel{padding:14px 16px}.bottom-heading{display:flex;align-items:center;justify-content:space-between}.bottom-heading h2{font-size:15px}.bottom-heading h2 span{margin-left:4px;color:var(--ace-text-subtle);font:11px var(--ace-font-body)}.engine-pill,.output-state{padding:4px 8px;border:1px solid var(--ace-border);border-radius:20px;color:var(--ace-text-subtle);font-size:14px}.engine-pill i{display:inline-block;width:6px;height:6px;margin-right:5px;border-radius:50%;background:var(--ace-text-subtle)}.engine-pill.ready i{background:var(--ace-primary)}.diagnostic-list{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:6px;margin-top:12px;max-height:95px;overflow:auto}.diagnostic{display:flex;align-items:center;gap:8px;padding:7px;border:1px solid var(--ace-border);border-radius:5px;background:var(--ace-bg);color:var(--ace-text);text-align:left;cursor:pointer}.severity-mark{display:grid;place-items:center;width:20px;height:20px;border-radius:50%;background:var(--ace-warning-soft);color:var(--ace-warning-text);font-weight:700}.diagnostic.error .severity-mark{background:var(--ace-danger-soft);color:var(--ace-danger-text)}.diagnostic.info .severity-mark{background:var(--ace-secondary-soft);color:var(--ace-secondary)}.diagnostic strong,.diagnostic small{display:block}.diagnostic strong{font-size:14px}.diagnostic small{max-width:330px;margin-top:2px;color:var(--ace-text-muted);font-size:14px;line-height:1.3}.target-id{margin-left:auto;color:var(--ace-text-subtle);font-size:14px}.no-diagnostics{display:flex;align-items:center;gap:10px;margin-top:13px;color:var(--ace-success-text)}.no-diagnostics>span{font-size:20px}.no-diagnostics strong,.no-diagnostics small{display:block}.no-diagnostics strong{font-size:13px}.no-diagnostics small{margin-top:2px;color:var(--ace-text-subtle);font-size:14px}.output-state.available{border-color:var(--ace-success-border);color:var(--ace-success-text)}.export-panel>p{margin:11px 0;color:var(--ace-text-subtle);font-size:14px}.export-actions{display:flex;gap:6px}.export-actions button{min-height:29px;padding:0 8px;font-size:14px}.page-footer{display:flex;align-items:center;gap:22px;padding:12px 4px 0;color:var(--ace-text-subtle);font-size:14px}.page-footer>span:nth-child(2){flex:1}.page-footer div{display:flex;gap:12px}.page-footer button{padding:0;border:0;background:transparent;color:var(--ace-text-muted);font-size:14px;cursor:pointer}.page-footer button:hover{color:var(--ace-secondary)}.modal-backdrop{position:fixed;z-index:10;inset:0;display:grid;place-items:center;padding:20px;background:var(--ace-overlay)}.modal{display:flex;flex-direction:column;width:min(760px,95vw);max-height:90vh;padding:18px;border:1px solid var(--ace-border-strong);border-radius:9px;background:var(--ace-bg-elevated);box-shadow:var(--ace-shadow)}.modal-heading{display:flex;justify-content:space-between;align-items:flex-start}.modal-heading h2{margin:3px 0;font:700 20px var(--ace-font-heading)}.modal>p{color:var(--ace-text-subtle);font-size:13px}.modal textarea,.output-modal pre{width:100%;min-height:300px;overflow:auto;padding:12px;border:1px solid var(--ace-border);border-radius:5px;background:var(--ace-bg);color:var(--ace-text-muted);font:12px/1.5 ui-monospace,SFMono-Regular,monospace;resize:vertical}.output-modal pre{white-space:pre-wrap}.canvas-actions .icon-button[aria-label^="Pan"]{width:auto;padding:0 7px;font-size:12px}.property-heading{display:flex;justify-content:space-between;align-items:center;gap:8px}.property-card>strong,.property-heading>strong,.property-card label,.property-card input,.property-card select,.class-iri,.waypoint-row label,.brick-source,.brick-relationship,.import-diagnostics{font-size:14px}.equipment-type{font-size:14px}.equipment-id{font-size:13px}.readonly-graph{margin-top:12px;padding:18px}.readonly-graph>p{font-size:16px;line-height:1.5}.readonly-graph textarea{width:100%;min-height:55vh;padding:14px;border:1px solid var(--ace-border);border-radius:6px;background:var(--ace-bg);color:var(--ace-text);font:14px/1.5 ui-monospace,monospace}.import-diagnostics{padding:10px;border:1px solid var(--ace-border);border-radius:6px}.import-diagnostics h2{font-size:16px}.palette-action{margin:8px}.zone-item{justify-content:flex-start}.waypoint-row{display:grid;grid-template-columns:1fr 1fr auto;align-items:end;gap:6px}.waypoint-row label{min-width:0}.waypoint-row input{display:block;width:100%;height:33px;margin-top:5px;padding:0 8px;border:1px solid var(--ace-border);border-radius:5px;background:var(--ace-bg);color:var(--ace-text)}.brick-artifact-list{max-height:190px;overflow:auto;padding:8px 12px;border-top:1px solid var(--ace-border);background:var(--ace-bg)}.brick-source{display:flex;flex-direction:column;align-items:flex-start;width:100%;padding:6px;border:0;border-bottom:1px solid var(--ace-border);background:transparent;color:var(--ace-text);text-align:left;cursor:pointer}.brick-source span,.brick-source code,.brick-relationship code,.brick-relationship span{overflow-wrap:anywhere;color:var(--ace-text-muted)}.brick-relationship{display:grid;grid-template-columns:1fr 1fr 1fr;gap:5px;padding:8px 0;border-bottom:1px solid var(--ace-border)}.brick-relationship button{padding:2px;border:0;background:transparent;text-align:left}.brick-relationship small{grid-column:1/-1}.artifact-provenance{color:var(--ace-text-subtle);font-size:14px}.modal-actions{display:flex;justify-content:flex-end;gap:8px;margin-top:12px}@media(max-width:1080px){.workspace{grid-template-columns:190px minmax(360px,1fr);height:auto;min-height:580px}.inspector{grid-column:1/-1;min-height:250px}.bottom-area{grid-template-columns:1fr 260px}.inspector-empty{padding-top:28px}}@media(max-width:720px){.editor-page{padding:8px}.topbar{height:auto;min-height:58px;flex-wrap:wrap;gap:10px;padding:10px}.project-title{min-width:120px}.toolbar{width:100%;overflow:auto}.workspace{grid-template-columns:1fr;height:auto}.palette{max-height:300px}.catalog-list{display:grid;grid-template-columns:1fr 1fr}.canvas-panel{min-height:490px}.inspector{grid-column:auto;min-height:320px}.bottom-area{grid-template-columns:1fr}.page-footer{flex-wrap:wrap}.page-footer>span:nth-child(2){flex-basis:100%;order:3}.toolbar button{white-space:nowrap}}
.port-hit text{pointer-events:none}
</style>
