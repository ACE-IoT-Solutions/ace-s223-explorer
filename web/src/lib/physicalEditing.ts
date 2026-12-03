import type { Equipment, EquipmentTemplate, Endpoint, Port, ProjectDocument } from '../types/project'

const forbiddenParent = (item: Equipment, catalog: EquipmentTemplate[]) => ['junction', 'zone-air-space'].includes(item.template) || catalog.find(entry => entry.id === item.template)?.s223_class === 'DomainSpace'

export function containmentAncestorIds(document: ProjectDocument, equipmentId: string): Set<string> {
  const ancestors = new Set<string>()
  let current = document.equipment.find(item => item.id === equipmentId)?.containedIn ?? null
  while (current && !ancestors.has(current)) {
    ancestors.add(current)
    current = document.equipment.find(item => item.id === current)?.containedIn ?? null
  }
  return ancestors
}

export function containmentParentCandidates(document: ProjectDocument, equipment: Equipment, catalog: EquipmentTemplate[]): Equipment[] {
  const excluded = new Set([equipment.id, ...containmentDescendantIds(document, equipment.id)])
  const options = document.equipment.filter(item => !excluded.has(item.id) && !forbiddenParent(item, catalog))
  const current = document.equipment.find(item => item.id === equipment.containedIn)
  if (current && !options.some(item => item.id === current.id)) options.push(current)
  return options
}

export function containmentDescendantIds(document: ProjectDocument, equipmentId: string): Set<string> {
  const descendants = new Set<string>()
  let changed = true
  while (changed) {
    changed = false
    for (const item of document.equipment) {
      if (item.id !== equipmentId && !descendants.has(item.id) && (item.containedIn === equipmentId || (item.containedIn && descendants.has(item.containedIn)))) {
        descendants.add(item.id); changed = true
      }
    }
  }
  return descendants
}

export function directChildCandidates(document: ProjectDocument, equipment: Equipment, catalog: EquipmentTemplate[]): Equipment[] {
  const ancestors = containmentAncestorIds(document, equipment.id)
  if (forbiddenParent(equipment, catalog)) return document.equipment.filter(item => item.id !== equipment.id && item.containedIn === equipment.id)
  const options = document.equipment.filter(item => item.id !== equipment.id && !ancestors.has(item.id) && item.template !== 'zone-air-space' && catalog.find(entry => entry.id === item.template)?.s223_class !== 'DomainSpace')
  for (const child of document.equipment.filter(item => item.containedIn === equipment.id)) {
    if (!options.some(item => item.id === child.id)) options.push(child)
  }
  return options
}

export function compatibleParentPorts(document: ProjectDocument, equipment: Equipment, port: Port): Port[] {
  const parent = document.equipment.find(item => item.id === equipment.containedIn)
  return parent?.ports.filter(candidate => candidate.medium === port.medium && candidate.role === port.role) ?? []
}

export function updateContainment(document: ProjectDocument, equipmentId: string, parentId: string | null): ProjectDocument {
  const equipment = document.equipment.find(item => item.id === equipmentId)
  if (!equipment || parentId === equipmentId || (parentId && containmentDescendantIds(document, equipmentId).has(parentId))) return document
  if (equipment.containedIn === parentId) return document
  return { ...document, equipment: document.equipment.map(item => item.id === equipmentId ? {
    ...item,
    containedIn: parentId,
    ports: item.ports.map(port => port.mapsTo && (port.mapsTo.equipment !== parentId || !document.equipment.find(candidate => candidate.id === parentId)?.ports.some(target => target.id === port.mapsTo!.port && target.medium === port.medium && target.role === port.role))
      ? withoutMapping(port) : port),
  } : item) }
}

export function updateDirectChild(document: ProjectDocument, parentId: string, childId: string, checked: boolean): ProjectDocument {
  const child = document.equipment.find(item => item.id === childId)
  if (!child || childId === parentId) return document
  if (checked) return updateContainment(document, childId, parentId)
  if (child.containedIn !== parentId) return document
  return updateContainment(document, childId, null)
}

export function updatePortMapping(document: ProjectDocument, equipmentId: string, portId: string, mapping: Endpoint | null): ProjectDocument {
  return { ...document, equipment: document.equipment.map(item => item.id === equipmentId ? { ...item, ports: item.ports.map(port => port.id === portId ? { ...port, ...(mapping ? { mapsTo: { ...mapping } } : { mapsTo: null }) } : port) } : item) }
}

function withoutMapping(port: Port): Port { const { mapsTo: _mapsTo, ...rest } = port; return rest }
