import { expect, test, type Page } from '@playwright/test'
import { readFile } from 'node:fs/promises'

const systemOnlyAirHandler = await readFile(new URL('../../../examples/system-only-air-handler.json', import.meta.url), 'utf8')

async function importSystemOnlyAirHandler(page: Page) {
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click()
  await page.getByRole('textbox', { name: 'Project JSON', exact: true }).fill(systemOnlyAirHandler)
  await page.getByRole('button', { name: 'Import JSON', exact: true }).click()
  await expect(page.getByRole('dialog')).toHaveCount(0)
}

type Project = {
  equipment: { id: string; layout: { x: number; y: number } }[]
  connections: { id: string; from: { equipment: string; port: string }; to: { equipment: string; port: string }; route: { x: number; y: number }[] }[]
  systems: { id: string; members: string[]; assemblyEquipmentId?: string | null }[]
}

async function projectFromCanvas(page: Page): Promise<Project> {
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click()
  const document = JSON.parse(await page.getByRole('textbox', { name: 'Project JSON', exact: true }).inputValue())
  await page.getByRole('button', { name: 'Close', exact: true }).click()
  return document
}

test('reference System frame encloses its logical members without a duplicate AHU card', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await importSystemOnlyAirHandler(page)
  const document = await projectFromCanvas(page)
  const system = document.systems.find(item => item.id === 'ahu')
  expect(system).toBeTruthy()
  const frame = page.locator('.system-frame[data-system-id="ahu"]')
  await expect(frame).toBeVisible()
  expect(await page.locator('.equipment-card[data-target="ahu"]').count()).toBe(0)
  const frameBox = await frame.locator('.system-border').boundingBox()
  if (!frameBox) throw new Error('AHU System frame is not visible')
  for (const id of system!.members) {
    const card = page.locator(`.equipment-card[data-target="${id}"] .card-shell`)
    await expect(card, `member ${id} should be a visible canvas card`).toBeVisible()
    const box = await card.boundingBox()
    if (!box) throw new Error(`System member ${id} has no canvas bounds`)
    expect(box.x).toBeGreaterThanOrEqual(frameBox.x - 1)
    expect(box.y).toBeGreaterThanOrEqual(frameBox.y - 1)
    expect(box.x + box.width).toBeLessThanOrEqual(frameBox.x + frameBox.width + 1)
    expect(box.y + box.height).toBeLessThanOrEqual(frameBox.y + frameBox.height + 1)
  }
  const handle = frame.locator('.system-frame-handle')
  const handleBox = await handle.boundingBox()
  if (!handleBox) throw new Error('AHU System header is not visible')
  await handle.click({ position: { x: Math.min(28, handleBox.width / 2), y: handleBox.height / 2 } })
  const inspector = page.locator('.system-inspector')
  await expect(inspector).toContainText('supply-temp-setpoint')
  await expect(inspector).toContainText('cooling-loop')
})

test('System header drag moves transitive cards once and records one undoable edit at transformed camera scale', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await importSystemOnlyAirHandler(page)
  await page.getByRole('button', { name: 'Zoom in', exact: true }).click()
  await page.getByRole('button', { name: 'Pan left', exact: true }).click()
  const before = await projectFromCanvas(page)
  const members = new Set(before.systems.find(item => item.id === 'ahu')!.members)
  const card = page.locator('.equipment-card[data-target="coil"] .card-shell')
  const outside = page.locator('.equipment-card[data-target="zone-air-space"] .card-shell')
  const originalCard = await card.boundingBox()
  const originalOutside = await outside.boundingBox()
  const originalFrame = await page.locator('.system-frame[data-system-id="ahu"] .system-border').boundingBox()
  const header = await page.locator('.system-frame[data-system-id="ahu"] .system-frame-handle').boundingBox()
  const cameraScale = await page.locator('.diagram-world').evaluate((element: SVGGraphicsElement) => element.getScreenCTM()!.a)
  if (!originalCard || !originalOutside || !originalFrame || !header) throw new Error('Reference System geometry is incomplete')
  const start = { x: header.x + Math.min(60, header.width / 3), y: header.y + header.height / 2 }
  const delta = { x: 64, y: 43 }
  await page.mouse.move(start.x, start.y)
  await page.mouse.down()
  await page.mouse.move(start.x + delta.x, start.y + delta.y, { steps: 5 })
  const heldCard = await card.boundingBox()
  const heldFrame = await page.locator('.system-frame[data-system-id="ahu"] .system-border').boundingBox()
  if (!heldCard || !heldFrame) throw new Error('System preview geometry disappeared during drag')
  expect(Math.abs(heldCard.x - originalCard.x - delta.x)).toBeLessThan(2)
  expect(Math.abs(heldCard.y - originalCard.y - delta.y)).toBeLessThan(2)
  expect(Math.abs(heldFrame.x - originalFrame.x - delta.x)).toBeLessThan(2)
  expect(Math.abs(heldFrame.y - originalFrame.y - delta.y)).toBeLessThan(2)
  await page.mouse.up()
  const after = await projectFromCanvas(page)
  const moved = new Map(after.equipment.map(item => [item.id, item.layout]))
  const movedDelta = {
    x: moved.get('coil')!.x - before.equipment.find(item => item.id === 'coil')!.layout.x,
    y: moved.get('coil')!.y - before.equipment.find(item => item.id === 'coil')!.layout.y,
  }
  expect(movedDelta.x).not.toBe(0)
  expect(movedDelta.y).not.toBe(0)
  expect(movedDelta.x % 10).toBe(0)
  expect(movedDelta.y % 10).toBe(0)
  expect(movedDelta.x).toBe(Math.round((delta.x / cameraScale) / 10) * 10)
  expect(movedDelta.y).toBe(Math.round((delta.y / cameraScale) / 10) * 10)
  for (const item of before.equipment) {
    const expected = members.has(item.id) ? { x: item.layout.x + movedDelta.x, y: item.layout.y + movedDelta.y } : item.layout
    expect(moved.get(item.id)!.x).toBeCloseTo(expected.x, 4)
    expect(moved.get(item.id)!.y).toBeCloseTo(expected.y, 4)
  }
  expect(after.connections).toEqual(before.connections)
  const edgeAlignment = await page.evaluate(doc => {
    const system = doc.systems.find((item: { id: string }) => item.id === 'ahu')
    const memberIds = new Set(system.members)
    const pointFor = (element: SVGGraphicsElement) => {
      const point = new DOMPoint(0, 0).matrixTransform(element.getScreenCTM()!)
      return { x: point.x, y: point.y }
    }
    const pathPoints = (path: SVGPathElement) => {
      const commands = path.getAttribute('d')!.match(/[ML]\s*-?[\d.]+\s+-?[\d.]+/g)!
      return commands.map(command => {
        const [, x, y] = command.match(/[ML]\s*(-?[\d.]+)\s+(-?[\d.]+)/)!
        const point = new DOMPoint(Number(x), Number(y)).matrixTransform(path.getScreenCTM()!)
        return { x: point.x, y: point.y }
      })
    }
    const aligned: boolean[] = []
    for (const connection of doc.connections) {
      const line = document.querySelector<SVGPathElement>(`.connection[data-target="${connection.id}"] .connection-line`)
      if (!line) continue
      const points = pathPoints(line)
      for (const [endpoint, opposite, edge] of [[connection.from, connection.to, points[0]], [connection.to, connection.from, points.at(-1)]] as const) {
        const crosses = memberIds.has(endpoint.equipment) !== memberIds.has(opposite.equipment)
        const isBoundary = system.boundaryConnectionPoints.some((item: { equipment: string; port: string }) => item.equipment === endpoint.equipment && item.port === endpoint.port)
        const boundary = crosses && isBoundary ? document.querySelector<SVGGElement>(`.system-boundary-port[data-equipment="${endpoint.equipment}"][data-port="${endpoint.port}"]`) : null
        const port = document.querySelector<SVGGElement>(`.equipment-card[data-target="${endpoint.equipment}"] .port-hit[aria-label$="${endpoint.port}, air inlet"], .equipment-card[data-target="${endpoint.equipment}"] .port-hit[aria-label$="${endpoint.port}, air outlet"], .equipment-card[data-target="${endpoint.equipment}"] .port-hit[aria-label$="${endpoint.port}, water inlet"], .equipment-card[data-target="${endpoint.equipment}"] .port-hit[aria-label$="${endpoint.port}, water outlet"]`)
        const assembly = document.querySelector<SVGGElement>(`.assembly-frame[data-equipment-id="${endpoint.equipment}"] .system-boundary-port[data-equipment="${endpoint.equipment}"][data-port="${endpoint.port}"]`)
        const target = boundary ? pointFor(boundary) : assembly ? pointFor(assembly) : port ? pointFor(port) : null
        aligned.push(!!target && Math.hypot(edge.x - target.x, edge.y - target.y) < 1)
      }
    }
    const continuations = [...document.querySelectorAll<SVGPathElement>('.system-boundary-continuation')]
    for (const continuation of continuations) {
      const anchor = document.querySelector<SVGGElement>(`.system-boundary-port[data-equipment="${continuation.dataset.equipment}"][data-port="${continuation.dataset.port}"]`)
      const points = pathPoints(continuation)
      const endpoint = anchor && pointFor(anchor)
      aligned.push(!!endpoint && Math.hypot(points.at(-1)!.x - endpoint.x, points.at(-1)!.y - endpoint.y) < 1)
    }
    return aligned
  }, after)
  expect(edgeAlignment.length).toBeGreaterThan(0)
  expect(edgeAlignment.every(Boolean)).toBe(true)
  await page.getByRole('button', { name: 'Undo', exact: true }).click()
  expect(await projectFromCanvas(page)).toEqual(before)
})

test('moving a System member recomputes its frame, boundary anchor, and continuation', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await importSystemOnlyAirHandler(page)
  const frame = page.locator('.system-frame[data-system-id="ahu"]')
  const frameBefore = await frame.locator('.system-border').boundingBox()
  const boundaryBefore = await frame.locator('.system-boundary-port[data-equipment="fan"][data-port="air-out"]').boundingBox()
  const card = page.locator('.equipment-card[data-target="sensor"] .card-shell')
  const beforeProject = await projectFromCanvas(page)
  const box = await card.boundingBox()
  if (!frameBefore || !boundaryBefore || !box) throw new Error('AHU System member geometry is incomplete')
  const start = { x: box.x + box.width * .4, y: box.y + box.height * .35 }
  await page.mouse.move(start.x, start.y)
  await page.mouse.down()
  await page.mouse.move(start.x + 110, start.y + 30, { steps: 5 })
  await page.mouse.up()
  const afterProject = await projectFromCanvas(page)
  expect(afterProject.equipment.find(item => item.id === 'sensor')!.layout).not.toEqual(beforeProject.equipment.find(item => item.id === 'sensor')!.layout)
  const frameAfter = await frame.locator('.system-border').boundingBox()
  const boundaryAfter = await frame.locator('.system-boundary-port[data-equipment="fan"][data-port="air-out"]').boundingBox()
  if (!frameAfter || !boundaryAfter) throw new Error('AHU System boundary geometry disappeared')
  expect(frameAfter.x + frameAfter.width).toBeGreaterThan(frameBefore.x + frameBefore.width + 30)
  expect(boundaryAfter.x).toBeGreaterThan(boundaryBefore.x + 30)
  const continuations = frame.locator('.system-boundary-continuation[data-equipment="fan"][data-port="air-out"]')
  await expect(continuations).toHaveCount(1)
  const geometry = await page.evaluate(() => {
    const frame = document.querySelector<SVGGElement>('.system-frame[data-system-id="ahu"]')!
    const anchor = frame.querySelector<SVGGElement>('.system-boundary-port[data-equipment="fan"][data-port="air-out"]')!
    const continuation = frame.querySelector<SVGPathElement>('.system-boundary-continuation[data-equipment="fan"][data-port="air-out"]')!
    const end = continuation.getAttribute('d')!.match(/L\s*(-?[\d.]+)\s+(-?[\d.]+)$/)!
    const transform = anchor.getAttribute('transform')!.match(/translate\((-?[\d.]+)\s+(-?[\d.]+)\)/)!
    return { end: [Number(end[1]), Number(end[2])], anchor: [Number(transform[1]), Number(transform[2])] }
  })
  expect(Math.hypot(geometry.end[0] - geometry.anchor[0], geometry.end[1] - geometry.anchor[1])).toBeLessThan(1)
})

test('new Systems editor groups logical members and keeps boundary connection endpoint physical', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await importSystemOnlyAirHandler(page)
  // Creation controls are added with the System inspector; the authored endpoint is kept as equipment.port.
  const addSystem = page.getByRole('button', { name: 'Add System', exact: true })
  await expect(addSystem).toBeVisible()
  await addSystem.click()
  await expect(page.getByRole('heading', { name: 'Create System', exact: true })).toBeVisible()
  await page.getByRole('textbox', { name: 'Identifier', exact: true }).fill('test-system')
  await page.getByRole('textbox', { name: 'Name', exact: true }).fill('Test air group')
  await page.getByRole('checkbox', { name: /^Member Supply fan/ }).check()
  await page.getByRole('checkbox', { name: /^Member Chilled water coil/ }).check()
  await page.getByRole('checkbox', { name: 'Boundary point Supply fan · air-out', exact: true }).check()
  await page.getByRole('button', { name: 'Create System', exact: true }).click()
  const created = page.locator('.system-frame[data-system-id="test-system"]')
  await expect(created).toBeVisible()
  await created.locator('.system-boundary-port[data-equipment="fan"][data-port="air-out"] circle').first().click()
  const destination = page.locator('.assembly-frame[data-equipment-id="vav"] .system-boundary-port[data-port="air-in"]')
  await destination.locator('circle').first().click()
  const doc = await projectFromCanvas(page)
  expect(doc.connections.at(-1)?.from).toEqual({ equipment: 'fan', port: 'air-out' })
  expect(doc.connections.at(-1)?.from.equipment).not.toBe('test-system')
  const header = created.locator('.system-frame-handle')
  const headerBox = await header.boundingBox()
  if (!headerBox) throw new Error('New System header is not visible')
  await header.click({ position: { x: Math.min(30, headerBox.width / 2), y: headerBox.height / 2 } })
  const inspector = page.locator('.system-inspector')
  const name = page.getByRole('textbox', { name: 'System name', exact: true })
  await name.fill('Edited air group')
  await name.press('Tab')
  await expect(created.locator('.system-label')).toContainText('Edited air group')
  const boundary = page.getByRole('checkbox', { name: 'Supply fan · air-out', exact: true })
  await boundary.uncheck()
  let edited = await projectFromCanvas(page)
  expect(edited.connections).toEqual(doc.connections)
  expect(edited.systems.find(item => item.id === 'test-system')!.boundaryConnectionPoints).not.toContainEqual({ equipment: 'fan', port: 'air-out' })
  const fanMember = page.getByRole('checkbox', { name: 'Supply fan · Fan', exact: true })
  await fanMember.uncheck()
  edited = await projectFromCanvas(page)
  expect(edited.systems.find(item => item.id === 'test-system')!.members).not.toContain('fan')
  expect(edited.equipment.some(item => item.id === 'fan')).toBe(true)
  expect(edited.connections).toEqual(doc.connections)
  await fanMember.check()
  await page.getByRole('checkbox', { name: 'Supply fan · air-out', exact: true }).check()
  edited = await projectFromCanvas(page)
  expect(edited.systems.find(item => item.id === 'test-system')!.members).toContain('fan')
  expect(edited.systems.find(item => item.id === 'test-system')!.boundaryConnectionPoints).toContainEqual({ equipment: 'fan', port: 'air-out' })
  await expect(inspector).toContainText('Edited air group')
})

test('generated System frame shows its System-owned setpoint only after a matching simulation sample', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await importSystemOnlyAirHandler(page)
  await page.getByRole('button', { name: 'Compile model', exact: true }).click()
  await page.getByRole('link', { name: 'Generated', exact: true }).click()
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready')
  const nativeFrame = page.locator('.generated-svg svg g.System[id="urn:pid:system-only-ahu:entity:ahu"]')
  await expect(nativeFrame).toBeVisible()
  await expect(nativeFrame).toContainText('Air handling system')
  const propertyId = 'urn:pid:system-only-ahu:entity:supply-temp-setpoint'
  const headerValue = page.locator(`.generated-svg text[data-property-id="${propertyId}"][data-display-system-id="urn:pid:system-only-ahu:entity:ahu"]`)
  await expect(headerValue).toHaveCount(0)
  await page.getByRole('button', { name: 'Run simulation', exact: true }).click()
  await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('Simulation complete')
  await expect.poll(() => headerValue.evaluate(element => element.childNodes[0]?.textContent)).toBe('13 °C')
  await expect(headerValue.locator('title')).toContainText('t =')
  const setpointBinding = page.locator(`.binding-list li[data-property-id="${propertyId}"]`)
  await expect(setpointBinding.locator('.binding-reading > strong')).toHaveText('13')
})
