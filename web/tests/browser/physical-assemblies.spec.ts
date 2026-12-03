import { expect, test, type Page } from '@playwright/test'

type Endpoint = { equipment: string; port: string }
type Equipment = {
  id: string
  layout: { x: number; y: number }
  containedIn?: string | null
  ports: { id: string; mapsTo?: Endpoint | null }[]
}
type Project = {
  equipment: Equipment[]
  connections: { id: string; from: Endpoint; to: Endpoint; route: { x: number; y: number }[] }[]
}

async function projectFromCanvas(page: Page): Promise<Project> {
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click()
  const document = JSON.parse(await page.getByRole('textbox', { name: 'Project JSON', exact: true }).inputValue())
  await page.getByRole('button', { name: 'Close', exact: true }).click()
  return document
}

async function importProjectJson(page: Page, json: string) {
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click()
  await page.getByRole('textbox', { name: 'Project JSON', exact: true }).fill(json)
  await page.getByRole('button', { name: 'Import JSON', exact: true }).click()
  await expect(page.getByRole('dialog')).toHaveCount(0)
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
}

function descendants(document: Project, root: string) {
  const ids = new Set([root])
  let added = true
  while (added) {
    added = false
    for (const item of document.equipment) if (item.containedIn && ids.has(item.containedIn) && !ids.has(item.id)) {
      ids.add(item.id)
      added = true
    }
  }
  return ids
}

async function assertPhysicalConnectionAnchors(page: Page, document: Project) {
  const aligned = await page.evaluate(doc => {
    const screenPoint = (element: SVGGraphicsElement) => {
      const point = new DOMPoint(0, 0).matrixTransform(element.getScreenCTM()!)
      return { x: point.x, y: point.y }
    }
    const connectionPoints = (connectionId: string) => {
      const path = document.querySelector<SVGPathElement>(`.connection[data-target="${connectionId}"] .connection-line`)
      if (!path) return null
      const commands = path.getAttribute('d')!.match(/[ML]\s*-?[\d.]+\s+-?[\d.]+/g)!
      return commands.map(command => {
        const [, x, y] = command.match(/[ML]\s*(-?[\d.]+)\s+(-?[\d.]+)/)!
        const point = new DOMPoint(Number(x), Number(y)).matrixTransform(path.getScreenCTM()!)
        return { x: point.x, y: point.y }
      })
    }
    const isInside = (owner: string, child: string) => {
      let current = doc.equipment.find(item => item.id === child)
      while (current?.containedIn) {
        if (current.containedIn === owner) return true
        current = doc.equipment.find(item => item.id === current!.containedIn)
      }
      return false
    }
    const checks: boolean[] = []
    for (const connection of doc.connections) {
      const points = connectionPoints(connection.id)
      if (!points?.length) continue
      for (const [endpoint, opposite, point] of [[connection.from, connection.to, points[0]], [connection.to, connection.from, points.at(-1)!]] as const) {
        const item = doc.equipment.find(candidate => candidate.id === endpoint.equipment)
        let current = endpoint
        let mapped: SVGGElement | null = null
        const seen = new Set<string>()
        while (!seen.has(`${current.equipment}:${current.port}`)) {
          seen.add(`${current.equipment}:${current.port}`)
          const mapping = doc.equipment.find(owner => owner.id === current.equipment)?.ports.find(port => port.id === current.port)?.mapsTo
          if (!mapping) break
          if (opposite.equipment !== mapping.equipment && !isInside(mapping.equipment, opposite.equipment)) {
            mapped = document.querySelector<SVGGElement>(`.assembly-frame[data-equipment-id="${mapping.equipment}"] .system-boundary-port[data-equipment="${mapping.equipment}"][data-port="${mapping.port}"]`)
          }
          current = mapping
        }
        const ownBoundary = document.querySelector<SVGGElement>(`.assembly-frame[data-equipment-id="${endpoint.equipment}"] .system-boundary-port[data-equipment="${endpoint.equipment}"][data-port="${endpoint.port}"]`)
        const port = document.querySelector<SVGGElement>(`.equipment-card[data-target="${endpoint.equipment}"] .port-hit[aria-label*="${endpoint.port},"]`)
        const target = mapped ?? ownBoundary ?? port
        const anchor = target && screenPoint(target)
        checks.push(!!anchor && Math.hypot(point.x - anchor.x, point.y - anchor.y) < 1)
      }
    }
    return checks
  }, document)
  expect(aligned.length).toBeGreaterThan(0)
  expect(aligned.every(Boolean)).toBe(true)
}

test('default AHU physical frame owns real ports, semantic data, and the nested VAV assembly', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await page.getByRole('button', { name: 'Load reference', exact: true }).click()

  const document = await projectFromCanvas(page)
  const ahu = page.locator('.assembly-frame[data-equipment-id="ahu"]')
  const vav = page.locator('.assembly-frame[data-equipment-id="vav"]')
  await expect(ahu).toBeVisible()
  await expect(vav).toBeVisible()
  await expect(ahu).toContainText('AirHandlingUnit')
  await expect(page.locator('.equipment-card[data-target="ahu"]')).toHaveCount(0)
  await expect(page.locator('.equipment-card[data-target="vav"]')).toHaveCount(0)

  const ahuMembers = document.equipment.filter(item => item.containedIn === 'ahu')
  const vavMembers = document.equipment.filter(item => item.containedIn === 'vav')
  expect(ahuMembers.map(item => item.id)).toContain('coil')
  expect(ahuMembers.map(item => item.id)).toContain('valve')
  expect(vavMembers.map(item => item.id)).toContain('vav-damper')
  for (const item of [...ahuMembers, ...vavMembers].filter(item => !['ahu', 'vav'].includes(item.id))) {
    await expect(page.locator(`.equipment-card[data-target="${item.id}"]`)).toBeVisible()
  }

  const handle = ahu.locator('.assembly-frame-handle')
  const handleBox = await handle.boundingBox()
  if (!handleBox) throw new Error('AHU assembly header has no bounds')
  await handle.click({ position: { x: handleBox.width * .28, y: handleBox.height / 2 } })
  const inspector = page.locator('.inspector')
  await expect(inspector).toContainText('AirHandlingUnit')
  await expect(inspector).toContainText('supply-temp-setpoint')
  await expect(inspector).toContainText('cooling-loop')
  await expect(ahu.locator('.system-boundary-port')).toHaveCount(5)
  await assertPhysicalConnectionAnchors(page, document)
})

test('physical assembly drag moves nested descendants once and one undo restores all geometry', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await page.getByRole('button', { name: 'Load reference', exact: true }).click()
  const routed = await projectFromCanvas(page)
  routed.connections.find(item => item.id === 'c4')!.route = [{ x: 1030, y: 225 }]
  await importProjectJson(page, JSON.stringify(routed))
  await page.getByRole('button', { name: 'Zoom in', exact: true }).click()
  await page.getByRole('button', { name: 'Pan left', exact: true }).click()
  const before = await projectFromCanvas(page)
  const movedIds = descendants(before, 'ahu')
  const card = page.locator('.equipment-card[data-target="coil"] .card-shell')
  const outside = page.locator('.equipment-card[data-target="zone-air-space"] .card-shell')
  const originalCard = await card.boundingBox()
  const originalOutside = await outside.boundingBox()
  const originalFrame = await page.locator('.assembly-frame[data-equipment-id="ahu"] .system-border').boundingBox()
  const header = page.locator('.assembly-frame[data-equipment-id="ahu"] .assembly-frame-handle')
  const headerBox = await header.boundingBox()
  const cameraScale = await page.locator('.diagram-world').evaluate((element: SVGGraphicsElement) => element.getScreenCTM()!.a)
  if (!originalCard || !originalOutside || !originalFrame || !headerBox) throw new Error('AHU physical assembly geometry is incomplete')

  const start = { x: headerBox.x + headerBox.width * .28, y: headerBox.y + headerBox.height / 2 }
  const delta = { x: 61, y: 39 }
  await page.mouse.move(start.x, start.y)
  await page.mouse.down()
  await page.mouse.move(start.x + delta.x, start.y + delta.y, { steps: 5 })
  const heldCard = await card.boundingBox()
  const heldFrame = await page.locator('.assembly-frame[data-equipment-id="ahu"] .system-border').boundingBox()
  if (!heldCard || !heldFrame) throw new Error('Physical assembly preview disappeared during drag')
  expect(Math.abs(heldCard.x - originalCard.x - delta.x)).toBeLessThan(2)
  expect(Math.abs(heldCard.y - originalCard.y - delta.y)).toBeLessThan(2)
  expect(Math.abs(heldFrame.x - originalFrame.x - delta.x)).toBeLessThan(2)
  expect(Math.abs(heldFrame.y - originalFrame.y - delta.y)).toBeLessThan(2)
  await assertPhysicalConnectionAnchors(page, before)
  await page.mouse.up()

  const after = await projectFromCanvas(page)
  const next = new Map(after.equipment.map(item => [item.id, item.layout]))
  const previous = new Map(before.equipment.map(item => [item.id, item.layout]))
  const deltaModel = { x: next.get('coil')!.x - previous.get('coil')!.x, y: next.get('coil')!.y - previous.get('coil')!.y }
  expect(deltaModel.x).toBe(Math.round((delta.x / cameraScale) / 10) * 10)
  expect(deltaModel.y).toBe(Math.round((delta.y / cameraScale) / 10) * 10)
  for (const item of before.equipment) {
    const expected = movedIds.has(item.id) ? { x: item.layout.x + deltaModel.x, y: item.layout.y + deltaModel.y } : item.layout
    expect(next.get(item.id)).toEqual(expected)
  }
  expect(after.connections).toEqual(before.connections.map(connection => movedIds.has(connection.from.equipment) && movedIds.has(connection.to.equipment)
    ? { ...connection, route: connection.route.map(point => ({ x: point.x + deltaModel.x, y: point.y + deltaModel.y })) } : connection))
  const movedOutside = await outside.boundingBox()
  if (!movedOutside) throw new Error('External equipment geometry disappeared')
  expect(movedOutside.x).toBeCloseTo(originalOutside.x, 2)
  expect(movedOutside.y).toBeCloseTo(originalOutside.y, 2)
  await assertPhysicalConnectionAnchors(page, after)

  await page.getByRole('button', { name: 'Undo', exact: true }).click()
  expect(await projectFromCanvas(page)).toEqual(before)
})

test('nested VAV maps an external endpoint to the AHU frame and an internal endpoint to the VAV frame', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await page.getByRole('button', { name: 'Load reference', exact: true }).click()
  const edited = await projectFromCanvas(page)
  const document = JSON.parse(JSON.stringify(edited))
  const vav = document.equipment.find((item: Equipment) => item.id === 'vav')!
  vav.containedIn = 'ahu'
  vav.ports.find((port: Equipment['ports'][number]) => port.id === 'air-out')!.mapsTo = { equipment: 'ahu', port: 'supply-air-out' }
  const internal = document.connections.find((item: { id: string }) => item.id === 'c4')!
  internal.from = { equipment: 'vav', port: 'air-out' }
  await importProjectJson(page, JSON.stringify(document))

  const current = await projectFromCanvas(page)
  expect(current.connections.find(item => item.id === 'c10')!.from).toEqual({ equipment: 'vav', port: 'air-out' })
  expect(current.connections.find(item => item.id === 'c10')!.to).toEqual({ equipment: 'zone-air-space', port: 'supply-in' })
  expect(current.connections.find(item => item.id === 'c4')!.from).toEqual({ equipment: 'vav', port: 'air-out' })
  await expect(page.locator('.assembly-frame[data-equipment-id="vav"]')).toBeVisible()
  await assertPhysicalConnectionAnchors(page, current)
})

test('physical containment and mapsTo authoring retain semantic data and provide keyboard and coordinate movement', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await page.getByRole('button', { name: 'Load reference', exact: true }).click()
  const frame = page.locator('.assembly-frame[data-equipment-id="ahu"]')
  const handle = frame.locator('.assembly-frame-handle')
  const box = await handle.boundingBox()
  if (!box) throw new Error('Physical AHU header is unavailable')
  await handle.click({ position: { x: box.width / 3, y: box.height / 2 } })
  const before = await projectFromCanvas(page), ids = descendants(before, 'ahu')
  const x = page.getByRole('spinbutton', { name: 'Layout X', exact: true })
  const frameX = Number(await frame.locator('.system-border').getAttribute('x'))
  await expect(x).toHaveValue(String(frameX))
  const checkDelta = async (dx: number) => {
    const moved = await projectFromCanvas(page)
    for (const item of before.equipment) expect(moved.equipment.find(other => other.id === item.id)!.layout).toEqual(ids.has(item.id) ? { x: item.layout.x + dx, y: item.layout.y } : item.layout)
    expect(moved.connections).toEqual(before.connections.map(connection => ids.has(connection.from.equipment) && ids.has(connection.to.equipment) ? { ...connection, route: connection.route.map(point => ({ x: point.x + dx, y: point.y })) } : connection))
  }
  await handle.focus()
  await handle.press('ArrowRight')
  await checkDelta(10)
  await page.getByRole('button', { name: 'Undo', exact: true }).click()
  expect(await projectFromCanvas(page)).toEqual(before)
  await x.fill(String(frameX + 40)); await x.press('Tab')
  await checkDelta(40)
  await expect(x).toHaveValue(String(frameX + 40))
  await page.getByRole('button', { name: 'Undo', exact: true }).click()
  expect(await projectFromCanvas(page)).toEqual(before)

  const physical = page.getByRole('region', { name: 'Physical containment and port mapping' })
  await expect(physical.getByRole('combobox', { name: 'Contained in', exact: true })).toHaveValue('')
  const valve = physical.getByRole('checkbox', { name: /^CHW valve · TwoWayValve/ })
  await valve.uncheck()
  const released = await projectFromCanvas(page)
  expect(released.equipment.find(item => item.id === 'valve')!.containedIn).toBeNull()
  expect(released.equipment.find(item => item.id === 'valve')!.ports.find(port => port.id === 'water-in')!.mapsTo).toBeUndefined()
  expect(released.connections).toEqual(before.connections)
  await valve.check()
  await physical.getByRole('button', { name: 'Open CHW valve inspector', exact: true }).click()
  const mapping = page.getByRole('combobox', { name: /^Map CHW valve port water-in/ })
  const target = await mapping.locator('option').filter({ hasText: 'chilled-water-in' }).getAttribute('value')
  if (!target) throw new Error('AHU matching water inlet is not available for mapping')
  await mapping.selectOption(target)
  const restored = await projectFromCanvas(page)
  expect(restored.equipment.find(item => item.id === 'valve')!.containedIn).toBe('ahu')
  expect(restored.equipment.find(item => item.id === 'valve')!.ports.find(port => port.id === 'water-in')!.mapsTo).toEqual({ equipment: 'ahu', port: 'chilled-water-in' })
  expect(restored.connections).toEqual(before.connections)
  expect((restored as unknown as { properties: unknown }).properties).toEqual((before as unknown as { properties: unknown }).properties)
  expect((restored as unknown as { functionBlocks: unknown }).functionBlocks).toEqual((before as unknown as { functionBlocks: unknown }).functionBlocks)
})

test('native physical graphic keeps measured and setpoint header readings clear of its first contained symbol', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await page.getByRole('button', { name: 'Load reference', exact: true }).click()
  await page.getByRole('link', { name: 'Generated', exact: true }).click()
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready')
  const owner = 'urn:pid:reference-vav:entity:ahu'
  const frame = page.locator(`.generated-svg g.PhysicalAssembly[id="${owner}"]`)
  await expect(frame).toHaveAttribute('data-class-iri', 'http://data.ashrae.org/standard223#AirHandlingUnit')
  await expect(page.locator(`.generated-svg g.AirHandlingUnit[id="${owner}"]`)).toHaveCount(0)
  await page.getByRole('button', { name: 'Run simulation', exact: true }).click()
  await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('Simulation complete')
  const readings = page.locator(`.generated-svg text[data-display-equipment-id="${owner}"]`)
  await expect(readings).toHaveCount(2)
  const child = await page.locator('.generated-svg g.Damper[id="urn:pid:reference-vav:entity:outdoor-air-damper"]').boundingBox()
  if (!child) throw new Error('First contained damper symbol has no bounds')
  const boxes = []
  for (const id of ['supply-temp', 'supply-temp-setpoint']) {
    const reading = page.locator(`.generated-svg text[data-display-equipment-id="${owner}"][data-property-id="urn:pid:reference-vav:entity:${id}"]`)
    const expected = await page.locator(`.binding-list li[data-property-id="urn:pid:reference-vav:entity:${id}"][data-symbol-id="${owner}"] .binding-reading > strong`).textContent()
    expect(await reading.evaluate(element => element.childNodes[0]?.textContent)).toBe(`${expected} °C`)
    const box = await reading.boundingBox()
    if (!box) throw new Error(`Physical AHU reading ${id} is not visible`)
    expect(box.y + box.height).toBeLessThan(child.y + 1)
    boxes.push(box)
  }
  expect(Math.min(boxes[0].x + boxes[0].width, boxes[1].x + boxes[1].width) - Math.max(boxes[0].x, boxes[1].x)).toBeLessThanOrEqual(0)
})
