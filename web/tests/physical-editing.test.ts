import assert from 'node:assert/strict'
import test from 'node:test'
import reference from '../../examples/single-duct-vav.json'
import type { ProjectDocument } from '../src/types/project'
import { compatibleParentPorts, containmentParentCandidates, directChildCandidates, updateContainment, updateDirectChild, updatePortMapping } from '../src/lib/physicalEditing'

const base = reference as ProjectDocument
const catalog = [...new Set(base.equipment.map(item => item.template))].map(id => ({ id, s223_class: id === 'junction' ? 'Junction' : id === 'zone-air-space' ? 'DomainSpace' : id, ports: [] }))

test('parent candidates exclude self, descendants, Junction, and DomainSpace while retaining a bad imported parent', () => {
  const doc = structuredClone(base)
  const ahu = doc.equipment.find(item => item.id === 'ahu')!
  doc.equipment.find(item => item.id === 'vav')!.containedIn = 'ahu'
  assert.equal(containmentParentCandidates(doc, ahu, catalog).some(item => item.id === 'vav'), false)
  assert.equal(containmentParentCandidates(doc, ahu, catalog).some(item => item.id === 'mixing-box'), false)
  const moved = doc.equipment.find(item => item.id === 'vav-damper')!
  moved.containedIn = 'mixing-box'
  const choices = containmentParentCandidates(doc, moved, catalog)
  assert.ok(choices.some(item => item.id === 'mixing-box'))
  assert.equal(choices.some(item => item.id === moved.id), false)
  assert.ok(directChildCandidates(doc, doc.equipment.find(item => item.id === 'vav')!, catalog).some(item => item.id === 'vav-damper'))
})

test('containment update is immutable, cycle safe, and only clears moved child incompatible mappings', () => {
  const doc = structuredClone(base)
  doc.equipment.find(item => item.id === 'vav')!.containedIn = 'ahu'
  const damper = doc.equipment.find(item => item.id === 'vav-damper')!
  const originalMapping = structuredClone(damper.ports[0].mapsTo)
  const withData = { ...doc, properties: [{ id: 'x', owner: 'vav', name: 'x', quantityKind: '', unit: '', value: '2' }] }
  const moved = updateContainment(withData, 'vav-damper', 'ahu')
  assert.notEqual(moved, withData)
  assert.equal(withData.equipment.find(item => item.id === 'vav-damper')!.containedIn, 'vav')
  assert.equal('mapsTo' in moved.equipment.find(item => item.id === 'vav-damper')!.ports[0], false)
  assert.deepEqual(moved.properties, withData.properties)
  assert.deepEqual(damper.ports[0].mapsTo, originalMapping)
  assert.equal(updateContainment(doc, 'ahu', 'vav'), doc)
})

test('mapping choices use only same-medium and same-direction ports on the direct parent', () => {
  const doc = structuredClone(base)
  const child = doc.equipment.find(item => item.id === 'vav-damper')!
  const candidates = compatibleParentPorts(doc, child, child.ports[0])
  assert.ok(candidates.length > 0)
  assert.ok(candidates.every(port => port.medium === child.ports[0].medium && port.role === child.ports[0].role))
  assert.deepEqual(compatibleParentPorts(doc, { ...child, containedIn: null }, child.ports[0]), [])
})

test('direct child edits keep IDs and unrelated data; mapping edits preserve sibling ports', () => {
  const doc = structuredClone(base)
  const child = doc.equipment.find(item => item.id === 'vav-damper')!
  const detached = updateDirectChild(doc, 'vav', child.id, false)
  assert.equal(detached.equipment.find(item => item.id === child.id)!.containedIn, null)
  assert.equal(detached.equipment.find(item => item.id === child.id)!.id, child.id)
  const port = child.ports[0]
  const mapped = updatePortMapping(doc, child.id, port.id, { equipment: 'vav', port: 'air-in' })
  assert.deepEqual(doc.equipment.find(item => item.id === child.id)!.ports[0].mapsTo, port.mapsTo)
  assert.equal(mapped.equipment.find(item => item.id === child.id)!.ports[0].mapsTo?.port, 'air-in')
  assert.deepEqual(mapped.equipment.find(item => item.id === child.id)!.ports.slice(1), child.ports.slice(1))
})
