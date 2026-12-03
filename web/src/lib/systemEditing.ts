import type { Endpoint, ProjectDocument, System } from '../types/project'
import { makeLocalId } from './editor'

export function systemCandidates(document: ProjectDocument, systemId?: string) {
  const systems = document.systems ?? []
  const contains = (root: string, target: string, path = new Set<string>()): boolean => {
    if (root === target) return true
    if (path.has(root)) return false
    const system = systems.find(item => item.id === root)
    if (!system) return false
    const next = new Set(path).add(root)
    return system.members.some(member => contains(member, target, next))
  }
  return [...document.equipment.filter(item => item.template !== 'zone-air-space').map(item => ({ id: item.id, name: item.name, kind: 'equipment' as const })),
    ...systems.filter(item => item.id !== systemId && !(systemId && contains(item.id, systemId))).map(item => ({ id: item.id, name: item.name, kind: 'system' as const }))]
}

export function memberEquipmentIds(document: ProjectDocument, members: string[]): string[] {
  const ids = new Set<string>()
  const visit = (id: string, path = new Set<string>()) => {
    if (path.has(id)) return
    const equipment = document.equipment.find(item => item.id === id)
    if (equipment) { ids.add(id); return }
    const child = document.systems?.find(item => item.id === id)
    if (!child) return
    const next = new Set(path).add(id)
    child.members.forEach(member => visit(member, next))
  }
  members.forEach(id => visit(id))
  return [...ids].sort()
}

export function systemBoundaryCandidates(document: ProjectDocument, members: string[]): Endpoint[] {
  const equipmentIds = new Set(memberEquipmentIds(document, members))
  return document.equipment.filter(item => equipmentIds.has(item.id)).flatMap(item => item.ports
    .map(port => ({ equipment: item.id, port: port.id })))
}

export function createSystem(document: ProjectDocument, id: string, name: string, members: string[], boundaries: Endpoint[], assemblyEquipmentId: string | null): ProjectDocument {
  const systems = document.systems ?? []
  const safeId = id.trim()
  if (!safeId || systems.some(item => item.id === safeId) || document.equipment.some(item => item.id === safeId)) return document
  const directIds = new Set(members)
  const system: System = { id: safeId, name: name.trim() || safeId, members: [...new Set(members)], boundaryConnectionPoints: boundaries.map(point => ({ ...point })), assemblyEquipmentId: assemblyEquipmentId && directIds.has(assemblyEquipmentId) ? assemblyEquipmentId : null }
  return { ...document, systems: [...systems, system] }
}

export function deleteSystem(document: ProjectDocument, id: string): { document: ProjectDocument; reason: string | null } {
  const system = document.systems?.find(item => item.id === id)
  if (!system) return { document, reason: 'This System is no longer in the project.' }
  const parent = document.systems?.find(item => item.id !== id && item.members.includes(id))
  if (parent) return { document, reason: `Remove it from containing System “${parent.name}” before deleting it.` }
  const ownedPropertyIds = new Set(document.properties.filter(item => item.owner === id).map(item => item.id))
  const sensor = document.sensors.find(item => ownedPropertyIds.has(item.observes) || ownedPropertyIds.has(item.property))
  if (sensor) return { document, reason: `Sensor “${sensor.id}” references a System-owned property. Rebind it before deleting the System.` }
  const externalBinding = document.functionBlocks.find(block => block.equipment !== id && block.bindings.some(binding => ownedPropertyIds.has(binding.property)))
  if (externalBinding) return { document, reason: `Function “${externalBinding.id}” uses a property owned by this System. Remove or rebind that function first.` }
  const ownedBlockIds = new Set(document.functionBlocks.filter(block => block.equipment === id).map(block => block.id))
  return { document: {
    ...document,
    systems: document.systems?.filter(item => item.id !== id),
    properties: document.properties.filter(item => item.owner !== id),
    functionBlocks: document.functionBlocks.filter(item => !ownedBlockIds.has(item.id)),
  }, reason: null }
}
