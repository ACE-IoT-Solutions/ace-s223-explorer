import type { Equipment, EquipmentTemplate, Port, ProjectDocument, Point } from '../types/project'

export function makeLocalId(base: string, used: Set<string>): string {
  const normalized = base.toLowerCase().replace(/[^a-z0-9._~-]+/g, '-') || 'item'
  const root = /^[a-z]/.test(normalized) ? normalized : `item-${normalized}`
  let id = root
  let suffix = 2
  while (used.has(id)) id = `${root}-${suffix++}`
  return id
}

export function equipmentPorts(template: EquipmentTemplate | undefined): Port[] {
  return template ? template.ports.map(port => ({
    id: port.id, medium: port.medium, role: port.role, boundaryRole: port.boundaryRole ?? null,
  })) : []
}

export function equipmentLabel(item: Equipment, catalog: EquipmentTemplate[]): string {
  return catalog.find(entry => entry.id === item.template)?.s223_class ?? item.template
}

export function moveEquipment(document: ProjectDocument, id: string, x: number, y: number): ProjectDocument {
  return { ...document, equipment: document.equipment.map(item => item.id === id ? { ...item, layout: { x, y } } : item) }
}

export function replaceRoutePoint(route: Point[], index: number, point: Point): Point[] {
  return route.map((item, i) => i === index ? { ...point } : item)
}
