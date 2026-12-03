import assert from 'node:assert/strict'
import test from 'node:test'
import type { Equipment, ProjectDocument, System } from '../src/types/project'
import { cardPortOffset, canvasEndpointPosition, draftSystemFrames, memberPortPosition, systemBoundaryPaths, systemDescendants, translateSystem } from '../src/lib/systemGeometry'

const equipment = (id: string, x: number): Equipment => ({
  id, template: 'fan', name: id, layout: { x, y: 100 }, brickContainer: null,
  ports: [{ id: 'in', medium: 'air', role: 'inlet' }, { id: 'out', medium: 'air', role: 'outlet' }],
})
function project(systems?: System[]): ProjectDocument {
  return { schema: 'pid-project-v1', project: { id: 'geometry', name: 'Geometry' }, equipment: [equipment('a', 100), equipment('b', 320), equipment('outside', 600)],
    connections: [
      { id: 'internal', from: { equipment: 'a', port: 'out' }, to: { equipment: 'b', port: 'in' }, route: [{ x: 280, y: 180 }] },
      { id: 'external', from: { equipment: 'a', port: 'out' }, to: { equipment: 'outside', port: 'in' }, route: [{ x: 550, y: 220 }] },
    ], zones: [], properties: [], sensors: [], functionBlocks: [], brickContainers: [], ...(systems ? { systems } : {}) }
}
const system: System = { id: 'system', name: 'AHU System', members: ['a', 'b'], boundaryConnectionPoints: [{ equipment: 'a', port: 'out' }] }

test('four-port equipment keeps every port circle inside the card height', () => {
  const coil = equipment('coil', 100)
  coil.ports = ['air-in', 'air-out', 'water-in', 'water-out'].map((id, index) => ({ id, role: index % 2 ? 'outlet' : 'inlet', medium: index < 2 ? 'air' : 'water' }))
  for (const port of coil.ports) {
    const offset = cardPortOffset(coil, port.id)
    assert.ok(offset.y - 7 >= 0 && offset.y + 7 <= 94)
  }
})

test('legacy documents stay ungrouped and draft frames enclose their visible card members', () => {
  assert.deepEqual(draftSystemFrames(project()), [])
  const document = project([system])
  const frame = draftSystemFrames(document)[0]
  assert.equal(frame.assemblyEquipmentId, null)
  for (const item of document.equipment.filter(item => frame.equipmentIds.includes(item.id))) {
    assert.ok(item.layout.x >= frame.x && item.layout.x + 154 <= frame.x + frame.width)
    assert.ok(item.layout.y >= frame.y && item.layout.y + 94 <= frame.y + frame.height)
  }
})

test('crossing edges use frame anchors while internal edges and continuations retain actual member ports', () => {
  const document = project([system])
  const frames = draftSystemFrames(document)
  const endpoint = { equipment: 'a', port: 'out' }
  const boundary = frames[0].boundaries[0]
  assert.deepEqual(canvasEndpointPosition(document, endpoint, { equipment: 'outside', port: 'in' }, frames), { x: boundary.x, y: boundary.y })
  assert.deepEqual(canvasEndpointPosition(document, endpoint, { equipment: 'b', port: 'in' }, frames), memberPortPosition(document, endpoint))
  const paths = systemBoundaryPaths(document, frames[0], frames)
  assert.deepEqual(paths[0].points, [memberPortPosition(document, endpoint), { x: boundary.x, y: boundary.y }])
  const preview = { a: { x: 180, y: 130 } }
  const moved = draftSystemFrames(document, preview)
  assert.deepEqual(systemBoundaryPaths(document, moved[0], moved, preview)[0].points[0], memberPortPosition(document, endpoint, preview))
})

test('legacy hidden assembly boundaries continue from mapped visible leaf ports rather than the old AHU position', () => {
  const document = project([{ ...system, members: ['assembly', 'a'], assemblyEquipmentId: 'assembly', boundaryConnectionPoints: [{ equipment: 'assembly', port: 'out' }] }])
  document.equipment.push(equipment('assembly', 5000))
  document.equipment[0].ports[1].mapsTo = { equipment: 'assembly', port: 'out' }
  const frames = draftSystemFrames(document)
  assert.ok(frames[0].x + frames[0].width < 1000)
  const path = systemBoundaryPaths(document, frames[0], frames)[0]
  assert.deepEqual(path.points[0], memberPortPosition(document, { equipment: 'a', port: 'out' }))
  assert.equal(path.endpoint.equipment, 'assembly')
})

test('nested/shared membership moves every child once and preserves external routing in one immutable operation', () => {
  const document = project([
    { id: 'inner', name: 'Inner', members: ['a', 'b'], boundaryConnectionPoints: [] },
    { id: 'outer', name: 'Outer', members: ['inner', 'b'], boundaryConnectionPoints: [] },
  ])
  const original = JSON.parse(JSON.stringify(document))
  assert.deepEqual(systemDescendants(document, 'outer').equipmentIds, ['a', 'b'])
  const frames = draftSystemFrames(document)
  const inner = frames.find(frame => frame.id === 'inner')!, outer = frames.find(frame => frame.id === 'outer')!
  assert.ok(outer.x <= inner.x - 24 && outer.y <= inner.y - 48)
  assert.ok(outer.x + outer.width >= inner.x + inner.width + 24)
  assert.ok(outer.y + outer.height >= inner.y + inner.height + 24)
  const moved = translateSystem(document, 'outer', { x: 40, y: -20 })
  assert.deepEqual(moved.equipment.map(item => item.layout), [{ x: 140, y: 80 }, { x: 360, y: 80 }, { x: 600, y: 100 }])
  assert.deepEqual(moved.connections[0].route, [{ x: 320, y: 160 }])
  assert.deepEqual(moved.connections[1].route, document.connections[1].route)
  assert.deepEqual(document, original)
})
