import assert from 'node:assert/strict'
import test from 'node:test'
import reference from '../../examples/single-duct-vav.json'
import type { ProjectDocument, System } from '../src/types/project'
import { createSystem, deleteSystem, memberEquipmentIds, systemBoundaryCandidates, systemCandidates } from '../src/lib/systemEditing'

const base = reference as ProjectDocument
const legacyBase = { ...base, systems: undefined } as ProjectDocument
const endpointKey = (point: { equipment: string; port: string }) => `${point.equipment}\u0000${point.port}`

test('System membership candidates exclude self and ancestors without offering DomainSpace', () => {
  const doc = { ...legacyBase, systems: [
    { id: 'inner', name: 'Inner', members: ['fan'], boundaryConnectionPoints: [] },
    { id: 'outer', name: 'Outer', members: ['inner'], boundaryConnectionPoints: [] },
  ] satisfies System[] }
  const candidates = systemCandidates(doc, 'outer')
  assert.equal(candidates.some(item => item.id === 'outer'), false)
  assert.equal(candidates.some(item => item.id === 'inner'), true)
  assert.equal(candidates.some(item => item.id === 'zone-air-space'), false)
  assert.deepEqual(memberEquipmentIds(doc, ['outer']), ['fan'])
})

test('boundary choices retain original member ports including unconnected outside-air inlets', () => {
  const doc = { ...legacyBase, systems: [{ id: 'inner', name: 'Inner', members: ['fan', 'outdoor-air-damper'], boundaryConnectionPoints: [] }] satisfies System[] }
  const candidates = systemBoundaryCandidates(doc, ['inner'])
  assert.ok(candidates.some(point => point.equipment === 'fan' && point.port === 'air-out'))
  assert.ok(candidates.some(point => point.equipment === 'outdoor-air-damper' && point.port === 'air-in'))
  assert.ok(candidates.every(point => doc.equipment.find(item => item.id === point.equipment)?.ports.some(port => port.id === point.port)))
})

test('creating a System is immutable, adds no physical assembly, and preserves endpoint mapsTo identity', () => {
  const original = structuredClone(legacyBase)
  const source = original.equipment.find(item => item.id === 'fan')!.ports[0]
  source.mapsTo = { equipment: 'ahu', port: 'return' }
  const result = createSystem(original, 'ahu-created', 'AHU', ['fan'], [{ equipment: 'fan', port: source.id }], null)
  assert.notEqual(result, original)
  assert.deepEqual(original.systems, undefined)
  assert.equal(result.equipment.length, original.equipment.length)
  assert.deepEqual(result.equipment.find(item => item.id === 'fan')!.ports[0].mapsTo, source.mapsTo)
  assert.deepEqual(result.systems?.[0], { id: 'ahu-created', name: 'AHU', members: ['fan'], boundaryConnectionPoints: [{ equipment: 'fan', port: source.id }], assemblyEquipmentId: null })
})

test('deleting System diagnoses parent or external property references and safely removes owned records', () => {
  const system: System = { id: 'logical-ahu', name: 'Logical AHU', members: ['fan'], boundaryConnectionPoints: [] }
  const nested = { ...base, systems: [system, { id: 'outer', name: 'Outer', members: ['logical-ahu'], boundaryConnectionPoints: [] }] }
  assert.match(deleteSystem(nested, 'logical-ahu').reason ?? '', /containing System/)
  const referenced = { ...base, systems: [system], properties: [...base.properties, { id: 'ahu-temp', owner: 'logical-ahu', name: 'Temp', quantityKind: '', unit: '', value: null }], functionBlocks: [...base.functionBlocks, { id: 'other-function', equipment: 'fan', classIri: 'example', bindings: [{ port: 'x', property: 'ahu-temp' }] }] }
  assert.match(deleteSystem(referenced, 'logical-ahu').reason ?? '', /uses a property/)
  const observed = { ...referenced, functionBlocks: base.functionBlocks, sensors: [...base.sensors, { id: 'system-sensor', equipment: 'sensor', observes: 'ahu-temp', property: 'supply-temp' }] }
  assert.match(deleteSystem(observed, 'logical-ahu').reason ?? '', /Sensor/)
  const clean = { ...base, systems: [system], properties: [...base.properties, { id: 'ahu-temp', owner: 'logical-ahu', name: 'Temp', quantityKind: '', unit: '', value: null }], functionBlocks: [...base.functionBlocks, { id: 'ahu-loop', equipment: 'logical-ahu', classIri: 'example', bindings: [] }] }
  const deleted = deleteSystem(clean, 'logical-ahu')
  assert.equal(deleted.reason, null)
  assert.equal(deleted.document.systems?.length, 0)
  assert.equal(deleted.document.properties.some(property => property.owner === 'logical-ahu'), false)
  assert.equal(deleted.document.functionBlocks.some(block => block.equipment === 'logical-ahu'), false)
})
