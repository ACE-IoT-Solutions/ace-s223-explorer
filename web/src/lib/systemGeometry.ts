/** Draft-only presentation geometry. Rust remains the authority for System semantics. */
import type { Endpoint, Equipment, Point, ProjectDocument } from '../types/project'

export interface DraftBoundary {
  endpoint: Endpoint
  role: string
  x: number
  y: number
  memberEndpoints: Endpoint[]
}
export interface DraftSystemFrame {
  kind: 'logicalSystem' | 'physicalAssembly'
  typeLabel: string
  id: string
  name: string
  members: string[]
  equipmentIds: string[]
  nestedSystemIds: string[]
  assemblyEquipmentId: string | null
  x: number
  y: number
  width: number
  height: number
  boundaries: DraftBoundary[]
}
export type LayoutOverrides = Readonly<Record<string, Point>>
export const endpointKey = (endpoint: Endpoint) => `${endpoint.equipment}:${endpoint.port}`
const compareIds = (a: string, b: string) => a < b ? -1 : a > b ? 1 : 0

export function systemDescendants(document: ProjectDocument, systemId: string) {
  const systems = new Map((document.systems ?? []).map(system => [system.id, system]))
  const equipment = new Set(document.equipment.map(item => item.id))
  const visited = new Set<string>([systemId])
  const equipmentIds = new Set<string>()
  const nestedSystemIds = new Set<string>()
  const pending = [...(systems.get(systemId)?.members ?? [])]
  while (pending.length) {
    const id = pending.pop()!
    if (visited.has(id)) continue
    visited.add(id)
    if (equipment.has(id)) { equipmentIds.add(id); pending.push(...document.equipment.filter(item => item.containedIn === id).map(item => item.id)) }
    else if (systems.has(id)) {
      nestedSystemIds.add(id)
      pending.push(...systems.get(id)!.members)
    }
  }
  return { equipmentIds: [...equipmentIds].sort(), nestedSystemIds: [...nestedSystemIds].sort() }
}

/** Cards and connection paths share this one local port offset. */
export function cardPortOffset(item: Equipment, portId: string): Point {
  const index = item.ports.findIndex(port => port.id === portId)
  return { x: item.ports[index]?.role === 'outlet' ? 154 : 0, y: 40 + (index + 1) * 48 / (Math.max(1, item.ports.length) + 1) }
}
export function memberPortPosition(document: ProjectDocument, endpoint: Endpoint, overrides: LayoutOverrides = {}): Point | null {
  const item = document.equipment.find(item => item.id === endpoint.equipment)
  if (!item || !item.ports.some(port => port.id === endpoint.port)) return null
  const layout = overrides[item.id] ?? item.layout
  const offset = cardPortOffset(item, endpoint.port)
  return { x: layout.x + offset.x, y: layout.y + offset.y }
}

/** Follow authored mapsTo associations only, never invent a new semantic connection. */
export function boundaryMembers(document: ProjectDocument, endpoint: Endpoint, allowed: Set<string>, hidden: Set<string>): Endpoint[] {
  const ports = document.equipment.flatMap(item => item.ports.map(port => ({ endpoint: { equipment: item.id, port: port.id }, mapsTo: port.mapsTo })))
  const seen = new Set<string>()
  const leaves: Endpoint[] = []
  function visit(current: Endpoint) {
    const key = endpointKey(current)
    if (seen.has(key)) return
    seen.add(key)
    const mapped = ports.filter(port => port.mapsTo && endpointKey(port.mapsTo) === key && allowed.has(port.endpoint.equipment))
    if (mapped.length) mapped.forEach(port => visit(port.endpoint))
    else if (allowed.has(current.equipment) && !hidden.has(current.equipment)) leaves.push(current)
  }
  visit(endpoint)
  return leaves.sort((a, b) => compareIds(endpointKey(a), endpointKey(b)))
}

/** Same padding and direction/sort policy as native scenes, using editor card footprints. */
export function draftSystemFrames(document: ProjectDocument, overrides: LayoutOverrides = {}, physicalFrames: DraftSystemFrame[] = []): DraftSystemFrame[] {
  const systems = [...(document.systems ?? [])].sort((a, b) => compareIds(a.id, b.id))
  const hidden = new Set([...systems.flatMap(system => system.assemblyEquipmentId ? [system.assemblyEquipmentId] : []), ...physicalFrames.map(frame => frame.id)])
  const frames: DraftSystemFrame[] = []
  for (const system of systems) {
    const descendants = systemDescendants(document, system.id)
    const children = document.equipment.filter(item => descendants.equipmentIds.includes(item.id) && !hidden.has(item.id))
    if (!children.length) continue
    const positions = children.map(item => ({ item, layout: overrides[item.id] ?? item.layout }))
    const x = Math.min(...positions.map(({ layout }) => layout.x)) - 24
    const y = Math.min(...positions.map(({ layout }) => layout.y)) - 48
    const right = Math.max(x + 24 + [...system.name].length * 16, ...positions.map(({ layout }) => layout.x + 154 + 24))
    const bottom = Math.max(...positions.map(({ layout }) => layout.y + 94 + 24))
    const frame: DraftSystemFrame = {
      kind: 'logicalSystem', typeLabel: 'S223 System', id: system.id, name: system.name, members: [...system.members], ...descendants,
      assemblyEquipmentId: system.assemblyEquipmentId ?? null, x, y, width: right - x, height: bottom - y, boundaries: [],
    }
    const sides = new Map<string, Endpoint[]>()
    for (const endpoint of system.boundaryConnectionPoints ?? []) {
      const port = document.equipment.find(item => item.id === endpoint.equipment)?.ports.find(port => port.id === endpoint.port)
      if (!port || !descendants.equipmentIds.includes(endpoint.equipment)) continue
      const side = sides.get(port.role) ?? []
      if (!side.some(item => endpointKey(item) === endpointKey(endpoint))) side.push(endpoint)
      sides.set(port.role, side)
    }
    for (const [role, endpoints] of sides) {
      endpoints.sort((a, b) => compareIds(endpointKey(a), endpointKey(b)))
      endpoints.forEach(endpoint => {
        frame.boundaries.push({ endpoint: { ...endpoint }, role, x: 0, y: 0, memberEndpoints: boundaryMembers(document, endpoint, new Set(descendants.equipmentIds), hidden) })
      })
    }
    frame.boundaries.sort((a, b) => compareIds(endpointKey(a.endpoint), endpointKey(b.endpoint)))
    frames.push(frame)
  }
  const byId = new Map([...physicalFrames, ...frames].map(frame => [frame.id, frame]))
  const finished = new Set<string>()
  function encloseNested(frame: DraftSystemFrame, visiting: Set<string>) {
    if (finished.has(frame.id) || visiting.has(frame.id)) return
    visiting.add(frame.id)
    for (const id of frame.members) {
      const child = byId.get(id)
      if (!child || visiting.has(id)) continue
      encloseNested(child, visiting)
      const right = Math.max(frame.x + frame.width, child.x + child.width + 24)
      const bottom = Math.max(frame.y + frame.height, child.y + child.height + 24)
      frame.x = Math.min(frame.x, child.x - 24)
      frame.y = Math.min(frame.y, child.y - 48)
      frame.width = right - frame.x; frame.height = bottom - frame.y
    }
    visiting.delete(frame.id); finished.add(frame.id)
  }
  for (const frame of frames) encloseNested(frame, new Set())
  for (const frame of frames) {
    for (const role of new Set(frame.boundaries.map(boundary => boundary.role))) {
      const anchors = frame.boundaries.filter(boundary => boundary.role === role)
      anchors.forEach((anchor, index) => {
        const fraction = (index + 1) / (anchors.length + 1)
        anchor.x = role === 'inlet' ? frame.x : role === 'outlet' ? frame.x + frame.width : frame.x + fraction * frame.width
        anchor.y = role === 'inlet' || role === 'outlet' ? frame.y + fraction * frame.height : frame.y + frame.height
      })
    }
  }
  return frames
}

/** Snap a crossing connection to the logical boundary, retaining its physical endpoint identity. */
export function canvasEndpointPosition(document: ProjectDocument, endpoint: Endpoint, opposite: Endpoint, frames: DraftSystemFrame[], overrides: LayoutOverrides = {}): Point | null {
  const candidates = frames.filter(frame => frame.boundaries.some(anchor => endpointKey(anchor.endpoint) === endpointKey(endpoint))
    && (frame.assemblyEquipmentId === endpoint.equipment || !frame.equipmentIds.includes(opposite.equipment)))
  candidates.sort((a, b) => a.nestedSystemIds.includes(b.id) ? -1 : b.nestedSystemIds.includes(a.id) ? 1 : compareIds(b.id, a.id))
  const boundary = candidates[0]?.boundaries.find(anchor => endpointKey(anchor.endpoint) === endpointKey(endpoint))
  return boundary ? { x: boundary.x, y: boundary.y } : memberPortPosition(document, endpoint, overrides)
}

/** Build nonsemantic visible continuations from actual member ports to a frame anchor. */
export function systemBoundaryPaths(document: ProjectDocument, frame: DraftSystemFrame, frames: DraftSystemFrame[], overrides: LayoutOverrides = {}) {
  return frame.boundaries.flatMap(anchor => {
    const inner = frames.filter(candidate => frame.nestedSystemIds.includes(candidate.id)
      && candidate.boundaries.some(boundary => endpointKey(boundary.endpoint) === endpointKey(anchor.endpoint)))
      .sort((a, b) => a.nestedSystemIds.includes(b.id) ? -1 : b.nestedSystemIds.includes(a.id) ? 1 : compareIds(b.id, a.id))[0]
    const innerAnchor = inner?.boundaries.find(boundary => endpointKey(boundary.endpoint) === endpointKey(anchor.endpoint))
    const starts = innerAnchor ? [{ x: innerAnchor.x, y: innerAnchor.y }]
      : anchor.memberEndpoints.map(endpoint => memberPortPosition(document, endpoint, overrides)).filter((point): point is Point => point !== null)
    return starts.map((point, index) => ({ id: `${frame.id}:${endpointKey(anchor.endpoint)}:${index}`, endpoint: anchor.endpoint, points: [point, { x: anchor.x, y: anchor.y }] }))
  })
}

/** Translate each transitive child exactly once; move only wholly internal route waypoints. */
export function translateSystem(document: ProjectDocument, systemId: string, delta: Point): ProjectDocument {
  const members = new Set(systemDescendants(document, systemId).equipmentIds)
  return {
    ...document,
    equipment: document.equipment.map(item => members.has(item.id) ? { ...item, layout: { x: item.layout.x + delta.x, y: item.layout.y + delta.y } } : item),
    connections: document.connections.map(connection => members.has(connection.from.equipment) && members.has(connection.to.equipment)
      ? { ...connection, route: connection.route.map(point => ({ x: point.x + delta.x, y: point.y + delta.y })) } : connection),
  }
}
