import assert from 'node:assert/strict'
import test from 'node:test'
import reference from '../../examples/single-duct-vav.json'
import { equipmentPorts, makeLocalId, moveEquipment, replaceRoutePoint } from '../src/lib/editor'
import type { EquipmentTemplate, ProjectDocument } from '../src/types/project'

const project = reference as ProjectDocument
const template: EquipmentTemplate = {
  id: 'air-handler', s223_class: 'AirHandlingUnit',
  ports: [{ id: 'outside', medium: 'air', role: 'inlet', boundaryRole: 'outdoor-air' }],
}

test('equipment ports are copied from the Rust equipment catalog contract', () => {
  const ports = equipmentPorts(template)
  assert.deepEqual(ports, [{ id: 'outside', medium: 'air', role: 'inlet', boundaryRole: 'outdoor-air' }])
  ports[0].id = 'changed'
  assert.equal(template.ports[0].id, 'outside')
  assert.deepEqual(equipmentPorts(undefined), [])
})

test('local ids stay valid and avoid existing ids', () => {
  assert.equal(makeLocalId('fan', new Set(['fan'])), 'fan-2')
  assert.equal(makeLocalId('2nd fan', new Set()), 'item-2nd-fan')
  assert.equal(makeLocalId('Air Filter', new Set()), 'air-filter')
})

test('moving equipment preserves project data and updates only its layout', () => {
  const original = JSON.parse(JSON.stringify(project))
  const moved = moveEquipment(project, 'fan', 600, 220)
  assert.deepEqual(moved.equipment.find(item => item.id === 'fan')?.layout, { x: 600, y: 220 })
  assert.deepEqual(moved.connections, project.connections)
  assert.deepEqual(moved.properties, project.properties)
  assert.deepEqual(project, original)
})

test('editing one route waypoint leaves other points and input untouched', () => {
  const route = [{ x: 10, y: 20 }, { x: 30, y: 40 }]
  assert.deepEqual(replaceRoutePoint(route, 1, { x: 50, y: 60 }), [{ x: 10, y: 20 }, { x: 50, y: 60 }])
  assert.deepEqual(route, [{ x: 10, y: 20 }, { x: 30, y: 40 }])
})
