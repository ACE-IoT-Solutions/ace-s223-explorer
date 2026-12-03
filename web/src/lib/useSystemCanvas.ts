import { computed, ref, type Ref } from 'vue'
import type { Endpoint, Equipment, Point, ProjectDocument } from '../types/project'
import { moveEquipment } from './editor'
import { systemBoundaryPaths, translateSystem, type DraftSystemFrame } from './systemGeometry'
import { draftModelFrames, modelEndpointPosition, translatePhysical } from './physicalGeometry'

/** One draft coordinate model for cards, System frames, ports, and connection routes. */
export function useSystemCanvas(
  document: Ref<ProjectDocument>,
  commit: (document: ProjectDocument) => void,
  worldPoint: (event: PointerEvent) => Point,
  selectEquipment: (id: string) => void,
  selectSystem: (id: string) => void,
) {
  const nodeDrag = ref<{ id: string; dx: number; dy: number; x: number; y: number } | null>(null)
  const systemDrag = ref<{ id: string; physical: boolean; start: Point; delta: Point } | null>(null)
  const draft = computed(() => nodeDrag.value
    ? moveEquipment(document.value, nodeDrag.value.id, nodeDrag.value.x, nodeDrag.value.y)
    : systemDrag.value ? (systemDrag.value.physical ? translatePhysical : translateSystem)(document.value, systemDrag.value.id, systemDrag.value.delta) : document.value)
  const frames = computed(() => draftModelFrames(draft.value))
  const hiddenAssemblies = computed(() => new Set(frames.value.flatMap(frame => frame.assemblyEquipmentId ? [frame.assemblyEquipmentId] : [])))
  const equipment = computed(() => document.value.equipment.filter(item => !hiddenAssemblies.value.has(item.id)))
  const layoutOf = (item: Equipment) => draft.value.equipment.find(candidate => candidate.id === item.id)?.layout ?? item.layout

  function beginDrag(event: PointerEvent, item: Equipment) {
    if ((event.target as Element).closest('.port-hit')) return
    event.stopPropagation(); selectEquipment(item.id)
    const point = worldPoint(event)
    nodeDrag.value = { id: item.id, dx: point.x - item.layout.x, dy: point.y - item.layout.y, x: item.layout.x, y: item.layout.y }
    ;(event.currentTarget as Element).setPointerCapture(event.pointerId)
  }
  function beginSystemDrag(event: PointerEvent, id: string) {
    event.stopPropagation()
    const physical = frames.value.some(frame => frame.id === id && frame.kind === 'physicalAssembly')
    physical ? selectEquipment(id) : selectSystem(id)
    systemDrag.value = { id, physical, start: worldPoint(event), delta: { x: 0, y: 0 } }
    ;(event.currentTarget as Element).setPointerCapture(event.pointerId)
  }
  function move(event: PointerEvent): boolean {
    if (!nodeDrag.value && !systemDrag.value) return false
    const point = worldPoint(event)
    if (nodeDrag.value) {
      const { dx, dy } = nodeDrag.value
      nodeDrag.value = { ...nodeDrag.value, x: Math.round((point.x - dx) / 10) * 10, y: Math.round((point.y - dy) / 10) * 10 }
      return true
    }
    if (systemDrag.value) {
      const { start } = systemDrag.value
      systemDrag.value = { ...systemDrag.value, delta: { x: Math.round((point.x - start.x) / 10) * 10, y: Math.round((point.y - start.y) / 10) * 10 } }
      return true
    }
    return false
  }
  function finish(): boolean {
    if (!nodeDrag.value && !systemDrag.value) return false
    const updated = draft.value
    nodeDrag.value = null; systemDrag.value = null
    commit(updated)
    return true
  }
  const endpointPosition = (endpoint: Endpoint, opposite: Endpoint) => modelEndpointPosition(draft.value, endpoint, opposite, frames.value)
  const continuations = (frame: DraftSystemFrame) => systemBoundaryPaths(draft.value, frame, frames.value)
  return { draft, frames, equipment, layoutOf, beginDrag, beginSystemDrag, move, finish, endpointPosition, continuations }
}
