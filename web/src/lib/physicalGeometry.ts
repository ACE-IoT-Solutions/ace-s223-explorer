/** Presentation geometry derived from authored physical contains/mapsTo relations. */
import type { Endpoint, Point, ProjectDocument } from '../types/project'
import { boundaryMembers, draftSystemFrames, endpointKey, memberPortPosition, type DraftSystemFrame } from './systemGeometry'

export function physicalDescendants(document: ProjectDocument, assemblyId: string): string[] {
  const visited = new Set([assemblyId]), descendants: string[] = [], pending = [assemblyId]
  while (pending.length) {
    const owner = pending.pop()!
    for (const child of document.equipment.filter(item => item.containedIn === owner)) {
      if (visited.has(child.id)) continue
      visited.add(child.id); descendants.push(child.id); pending.push(child.id)
    }
  }
  return descendants.sort()
}

export function draftPhysicalFrames(document: ProjectDocument): DraftSystemFrame[] {
  const assemblies = document.equipment.filter(item => document.equipment.some(child => child.containedIn === item.id))
  const hidden = new Set(assemblies.map(item => item.id))
  const frames: DraftSystemFrame[] = []
  for (const assembly of assemblies) {
    const descendants = physicalDescendants(document, assembly.id)
    const leaves = document.equipment.filter(item => descendants.includes(item.id) && !hidden.has(item.id))
    if (!leaves.length) continue
    const x = Math.min(...leaves.map(item => item.layout.x)) - 24
    const y = Math.min(...leaves.map(item => item.layout.y)) - 48
    const right = Math.max(x + 24 + [...assembly.name].length * 16, ...leaves.map(item => item.layout.x + 178))
    const bottom = Math.max(...leaves.map(item => item.layout.y + 118))
    frames.push({
      kind: 'physicalAssembly', typeLabel: assembly.template, id: assembly.id, name: assembly.name,
      members: document.equipment.filter(item => item.containedIn === assembly.id).map(item => item.id),
      equipmentIds: [assembly.id, ...descendants], nestedSystemIds: descendants.filter(id => hidden.has(id)),
      assemblyEquipmentId: assembly.id, x, y, width: right - x, height: bottom - y,
      boundaries: [...assembly.ports].sort((a, b) => a.id < b.id ? -1 : a.id > b.id ? 1 : 0).map(port => {
        const endpoint = { equipment: assembly.id, port: port.id }
        return { endpoint, role: port.role, x: 0, y: 0, memberEndpoints: boundaryMembers(document, endpoint, new Set(descendants), hidden) }
      }),
    })
  }
  const byId = new Map(frames.map(frame => [frame.id, frame])), finished = new Set<string>()
  function enclose(frame: DraftSystemFrame, path: Set<string>) {
    if (finished.has(frame.id) || path.has(frame.id)) return
    const next = new Set(path).add(frame.id)
    for (const id of frame.members) {
      const child = byId.get(id)
      if (!child || next.has(id)) continue
      enclose(child, next)
      const right = Math.max(frame.x + frame.width, child.x + child.width + 24)
      const bottom = Math.max(frame.y + frame.height, child.y + child.height + 24)
      frame.x = Math.min(frame.x, child.x - 24); frame.y = Math.min(frame.y, child.y - 48)
      frame.width = right - frame.x; frame.height = bottom - frame.y
    }
    finished.add(frame.id)
  }
  for (const frame of frames) enclose(frame, new Set())
  positionFrameAnchors(frames)
  return frames
}

function positionFrameAnchors(frames: DraftSystemFrame[]) {
  for (const frame of frames) for (const role of new Set(frame.boundaries.map(anchor => anchor.role))) {
    const anchors = frame.boundaries.filter(anchor => anchor.role === role)
    anchors.forEach((anchor, index) => {
      const fraction = (index + 1) / (anchors.length + 1)
      anchor.x = role === 'inlet' ? frame.x : role === 'outlet' ? frame.x + frame.width : frame.x + fraction * frame.width
      anchor.y = role === 'inlet' || role === 'outlet' ? frame.y + fraction * frame.height : frame.y + frame.height
    })
  }
}

export function draftModelFrames(document: ProjectDocument) {
  const physical = draftPhysicalFrames(document)
  const logical = draftSystemFrames(document, {}, physical)
  // Logical enclosure can expand nested physical frames; anchors always use final bounds.
  const all = [...logical, ...physical]
  positionFrameAnchors(all)
  return all.sort((a, b) => b.width * b.height - a.width * a.height || (a.id < b.id ? -1 : 1))
}

/** Follow explicit aliases, including hidden intermediate assemblies, without changing ownership. */
export function mappingReaches(document: ProjectDocument, endpoint: Endpoint, boundary: Endpoint): boolean {
  const visited = new Set<string>()
  let current: Endpoint | null | undefined = endpoint
  while (current && !visited.has(endpointKey(current))) {
    if (endpointKey(current) === endpointKey(boundary)) return true
    visited.add(endpointKey(current))
    current = document.equipment.find(item => item.id === current!.equipment)?.ports.find(port => port.id === current!.port)?.mapsTo
  }
  return false
}

export function modelEndpointPosition(document: ProjectDocument, endpoint: Endpoint, opposite: Endpoint, frames: DraftSystemFrame[]): Point | null {
  const key = endpointKey(endpoint)
  const candidates = frames.flatMap(frame => frame.boundaries.filter(anchor => {
    const direct = endpointKey(anchor.endpoint) === key
    const alias = frame.kind === 'physicalAssembly' && frame.equipmentIds.includes(endpoint.equipment) && mappingReaches(document, endpoint, anchor.endpoint)
    return (direct || alias) && (frame.assemblyEquipmentId === endpoint.equipment || !frame.equipmentIds.includes(opposite.equipment))
  }).map(anchor => ({ frame, anchor })))
  candidates.sort((a, b) => b.frame.width * b.frame.height - a.frame.width * a.frame.height || (a.frame.id < b.frame.id ? -1 : 1))
  const anchor = candidates[0]?.anchor
  return anchor ? { x: anchor.x, y: anchor.y } : memberPortPosition(document, endpoint)
}

/** A physical frame moves its authored aggregate and every contained descendant once. */
export function translatePhysical(document: ProjectDocument, assemblyId: string, delta: Point): ProjectDocument {
  const ids = new Set([assemblyId, ...physicalDescendants(document, assemblyId)])
  return {
    ...document,
    equipment: document.equipment.map(item => ids.has(item.id) ? { ...item, layout: { x: item.layout.x + delta.x, y: item.layout.y + delta.y } } : item),
    connections: document.connections.map(connection => ids.has(connection.from.equipment) && ids.has(connection.to.equipment)
      ? { ...connection, route: connection.route.map(point => ({ x: point.x + delta.x, y: point.y + delta.y })) } : connection),
  }
}
