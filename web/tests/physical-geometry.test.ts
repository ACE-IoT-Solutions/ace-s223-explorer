import assert from 'node:assert/strict'
import test from 'node:test'
import reference from '../../examples/single-duct-vav.json'
import type { ProjectDocument } from '../src/types/project'
import { draftModelFrames, draftPhysicalFrames, modelEndpointPosition, physicalDescendants, translatePhysical } from '../src/lib/physicalGeometry'
import { memberPortPosition } from '../src/lib/systemGeometry'
const base = reference as ProjectDocument

test('physical frames derive contains and mapped physical ports without creating logical Systems', () => {
  const frames = draftPhysicalFrames(base)
  const ahu = frames.find(frame => frame.id === 'ahu')!
  const vav = frames.find(frame => frame.id === 'vav')!
  assert.equal(ahu.kind, 'physicalAssembly')
  assert.equal(ahu.assemblyEquipmentId, 'ahu')
  assert.ok(ahu.members.includes('valve'))
  assert.ok(!ahu.equipmentIds.includes('chw-pump'))
  assert.ok(vav.members.includes('vav-damper'))
  const supply = ahu.boundaries.find(anchor => anchor.endpoint.port === 'supply-air-out')!
  assert.deepEqual(supply.endpoint, { equipment: 'ahu', port: 'supply-air-out' })
  assert.deepEqual(supply.memberEndpoints, [{ equipment: 'fan', port: 'air-out' }])
  assert.equal(base.systems?.length ?? 0, 0)
})

test('physical aggregate and mapped crossing aliases share the frame anchor while internal edges retain leaf ports', () => {
  const frames = draftModelFrames(base)
  const boundary = frames.find(frame => frame.id === 'ahu')!.boundaries.find(anchor => anchor.endpoint.port === 'supply-air-out')!
  const expected = { x: boundary.x, y: boundary.y }
  assert.deepEqual(modelEndpointPosition(base, { equipment: 'ahu', port: 'supply-air-out' }, { equipment: 'vav', port: 'air-in' }, frames), expected)
  assert.deepEqual(modelEndpointPosition(base, { equipment: 'fan', port: 'air-out' }, { equipment: 'vav', port: 'air-in' }, frames), expected)
  assert.deepEqual(modelEndpointPosition(base, { equipment: 'fan', port: 'air-out' }, { equipment: 'sensor', port: 'air-in' }, frames), memberPortPosition(base, { equipment: 'fan', port: 'air-out' }))
})

test('nested physical assemblies enclose frames and translate descendants and internal routes once', () => {
  const document = structuredClone(base)
  document.equipment.find(item => item.id === 'vav')!.containedIn = 'ahu'
  document.connections.find(item => item.id === 'c5')!.route = [{ x: 1200, y: 300 }]
  const frames = draftPhysicalFrames(document), ahu = frames.find(frame => frame.id === 'ahu')!, vav = frames.find(frame => frame.id === 'vav')!
  assert.ok(ahu.x <= vav.x - 24)
  assert.ok(ahu.y <= vav.y - 48)
  assert.ok(ahu.x + ahu.width >= vav.x + vav.width + 24)
  const moved = translatePhysical(document, 'ahu', { x: 50, y: -20 })
  const ids = new Set(['ahu', ...physicalDescendants(document, 'ahu')])
  for (const item of document.equipment) assert.deepEqual(moved.equipment.find(other => other.id === item.id)!.layout, ids.has(item.id) ? { x: item.layout.x + 50, y: item.layout.y - 20 } : item.layout)
  assert.deepEqual(moved.connections.find(item => item.id === 'c5')!.route, [{ x: 1250, y: 280 }])
  assert.deepEqual(moved.connections.find(item => item.id === 'c6')!.route, document.connections.find(item => item.id === 'c6')!.route)
  assert.deepEqual(document.equipment.find(item => item.id === 'vav')!.layout, base.equipment.find(item => item.id === 'vav')!.layout)
})

test('logical membership of an aggregate encloses and moves its actual contained geometry without adding hasMember data', () => {
  const document: ProjectDocument = { ...base, systems: [{ id: 'air-system', name: 'Air system', members: ['ahu'], boundaryConnectionPoints: [] }] }
  const frames = draftModelFrames(document), logical = frames.find(frame => frame.id === 'air-system')!, physical = frames.find(frame => frame.id === 'ahu')!
  assert.equal(logical.kind, 'logicalSystem')
  assert.deepEqual(logical.members, ['ahu'])
  assert.ok(logical.equipmentIds.includes('fan'))
  assert.ok(logical.x <= physical.x - 24)
  assert.ok(logical.x + logical.width >= physical.x + physical.width + 24)
})

test('a hidden nested aggregate CP maps through the full alias chain to the outermost crossed boundary', () => {
  const document = structuredClone(base)
  const vav = document.equipment.find(item => item.id === 'vav')!
  vav.containedIn = 'ahu'
  vav.ports.find(port => port.id === 'air-out')!.mapsTo = { equipment: 'ahu', port: 'supply-air-out' }
  const frames = draftModelFrames(document)
  const outer = frames.find(frame => frame.id === 'ahu')!.boundaries.find(anchor => anchor.endpoint.port === 'supply-air-out')!
  const inner = frames.find(frame => frame.id === 'vav')!.boundaries.find(anchor => anchor.endpoint.port === 'air-out')!
  assert.deepEqual(modelEndpointPosition(document, { equipment: 'vav', port: 'air-out' }, { equipment: 'zone-air-space', port: 'air-in' }, frames), { x: outer.x, y: outer.y })
  assert.deepEqual(modelEndpointPosition(document, { equipment: 'vav-damper', port: 'air-out' }, { equipment: 'zone-air-space', port: 'air-in' }, frames), { x: outer.x, y: outer.y })
  assert.deepEqual(modelEndpointPosition(document, { equipment: 'vav', port: 'air-out' }, { equipment: 'fan', port: 'air-in' }, frames), { x: inner.x, y: inner.y })
})
