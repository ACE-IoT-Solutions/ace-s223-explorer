import { expect, test, type Page } from '@playwright/test'

async function assertCanvasGeometry(page: Page, itemId: string, connectedPortLabels: string[]) {
  const geometry = await page.locator(`.equipment-card[data-target="${itemId}"]`).evaluate(card => {
    const svg = card.ownerSVGElement!
    const screenPoint = (element: SVGGraphicsElement, x = 0, y = 0) => {
      const point = new DOMPoint(x, y).matrixTransform(element.getScreenCTM()!)
      return { x: point.x, y: point.y }
    }
    const rect = card.querySelector('.card-shell') as SVGRectElement
    const rectBox = rect.getBoundingClientRect()
    const ports = [...card.querySelectorAll<SVGGElement>('.port-hit')].map(port => {
      const center = screenPoint(port)
      const role = port.getAttribute('aria-label')?.match(/, \w+ (outlet|inlet|bidirectional)$/)?.[1]
      return { label: port.getAttribute('aria-label'), x: center.x, y: center.y, role, rect: { left: rectBox.left, right: rectBox.right, top: rectBox.top, bottom: rectBox.bottom } }
    })
    const lines = [...svg.querySelectorAll<SVGPathElement>('.connection-line')].map(path => {
      const commands = path.getAttribute('d')!.match(/[ML]\s*-?[\d.]+\s+-?[\d.]+/g)!
      const point = (command: string) => {
        const [, x, y] = command.match(/[ML]\s*(-?[\d.]+)\s+(-?[\d.]+)/)!
        return screenPoint(path, Number(x), Number(y))
      }
      return { first: point(commands[0]), last: point(commands.at(-1)!) }
    })
    return { ports, lines }
  })

  for (const port of geometry.ports) {
    const expectedX = port.role === 'outlet' ? port.rect.right : port.rect.left
    expect(Math.abs(port.x - expectedX), `${port.label} should remain on its card edge`).toBeLessThan(1)
    expect(port.y).toBeGreaterThan(port.rect.top)
    expect(port.y).toBeLessThan(port.rect.bottom)
  }
  for (const label of connectedPortLabels) {
    const port = geometry.ports.find(item => item.label === label)
    expect(port, `missing connected port ${label}`).toBeTruthy()
    const endpoint = label.includes('Fan ') ? geometry.lines[0]?.first : geometry.lines[0]?.last
    expect(endpoint).toBeTruthy()
    expect(Math.hypot(port!.x - endpoint!.x, port!.y - endpoint!.y)).toBeLessThan(1)
  }
}

for (const target of [
  { template: 'Damper', id: 'fan', label: 'Fan air-out, air outlet', destination: 'Damper air-in, air inlet' },
  { template: 'DomainSpace', id: 'zone-air-space', label: 'DomainSpace supply-in, air inlet', destination: 'DomainSpace supply-in, air inlet' },
]) {
  test(`drag keeps ${target.id} ports and line anchors attached across camera transforms`, async ({ page }, testInfo) => {
    await page.goto('./#editor')
    await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
    await page.getByRole('button', { name: 'New project', exact: true }).click()
    await page.locator('.catalog-item').filter({ has: page.getByText('Fan', { exact: true }) }).click()
    await page.locator('.catalog-item').filter({ has: page.getByText(target.template, { exact: true }) }).click()
    await page.getByRole('button', { name: 'Fan air-out, air outlet', exact: true }).locator('circle').first().click()
    await page.getByRole('button', { name: target.destination, exact: true }).locator('circle').first().click()
    const saved = () => page.evaluate(() => JSON.parse(localStorage.getItem('ace-s223-project-v1')!))
    const cameraConfigs = [
      async () => page.getByRole('button', { name: 'Fit diagram' }).click(),
      async () => { await page.getByRole('button', { name: 'Zoom in' }).click(); await page.getByRole('button', { name: 'Zoom in' }).click() },
      async () => { await page.getByRole('button', { name: 'Fit diagram' }).click(); await page.getByRole('button', { name: 'Pan left' }).click(); await page.getByRole('button', { name: 'Zoom out' }).click() },
    ]
    for (const [cameraIndex, configureCamera] of cameraConfigs.entries()) {
      await configureCamera()
      const before = await saved()
      const card = page.locator(`.equipment-card[data-target="${target.id}"]`)
      const box = await card.locator('.card-shell').boundingBox()
      if (!box) throw new Error('Node card was not visible')
      const origin = { x: box.x + box.width * .4, y: box.y + box.height * .35 }
      await page.mouse.move(origin.x, origin.y)
      await page.mouse.down()
      await page.mouse.move(origin.x + 73, origin.y + 51, { steps: 4 })
      await assertCanvasGeometry(page, target.id, [target.label])
      await page.screenshot({ path: testInfo.outputPath(`drag-preview-${cameraIndex}.png`), fullPage: true })
      await page.mouse.up()
      const after = await saved()
      const find = (document: typeof before) => document.equipment.find((item: { id: string }) => item.id === target.id)
      expect(find(after).layout).not.toEqual(find(before).layout)
      expect(after.connections).toEqual(before.connections)
      await assertCanvasGeometry(page, target.id, [target.label])
      await page.getByRole('button', { name: 'Undo', exact: true }).click()
      expect(await saved()).toEqual(before)
      await assertCanvasGeometry(page, target.id, [target.label])
    }
  })
}

test('all four water coil connection anchors stay on their matching card ports', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await page.getByRole('button', { name: 'New project', exact: true }).click()
  for (const template of ['Fan', 'water-coil', 'Pump']) {
    await page.locator('.catalog-item').filter({ hasText: new RegExp(template, 'i') }).first().click()
  }
  // Use the accessible port label because catalog class labels may differ by engine version.
  const choosePort = async (equipment: string, portId: string, role: 'inlet' | 'outlet') => {
    const cardPorts = page.locator(`.equipment-card[data-target="${equipment}"] .port-hit`)
    const count = await cardPorts.count()
    for (let index = 0; index < count; index++) {
      const candidate = cardPorts.nth(index)
      if ((await candidate.getAttribute('aria-label'))?.includes(`${portId},`) && (await candidate.getAttribute('aria-label'))?.endsWith(` ${role}`)) return candidate.locator('circle').first()
    }
    throw new Error(`Missing ${equipment}.${portId} ${role}`)
  }
  const pairs: [string, string, 'inlet' | 'outlet', string, string, 'inlet' | 'outlet'][] = [
    ['fan', 'air-out', 'outlet', 'water-coil', 'air-in', 'inlet'],
    ['water-coil', 'air-out', 'outlet', 'fan', 'air-in', 'inlet'],
    ['pump', 'water-out', 'outlet', 'water-coil', 'water-in', 'inlet'],
    ['water-coil', 'water-out', 'outlet', 'pump', 'water-in', 'inlet'],
  ]
  for (const [from, fromPort, fromRole, to, toPort, toRole] of pairs) {
    await (await choosePort(from, fromPort, fromRole)).click()
    await (await choosePort(to, toPort, toRole)).click()
  }
  const geometry = await page.evaluate(() => {
    const svg = document.querySelector<SVGSVGElement>('.diagram')!
    const project = JSON.parse(localStorage.getItem('ace-s223-project-v1')!)
    const screenPoint = (element: SVGGraphicsElement, x = 0, y = 0) => {
      const point = new DOMPoint(x, y).matrixTransform(element.getScreenCTM()!)
      return { x: point.x, y: point.y }
    }
    const ports = [...document.querySelectorAll<SVGGElement>('.equipment-card[data-target="water-coil"] .port-hit')].map(port => {
      const point = screenPoint(port)
      const rect = port.closest('.equipment-card')!.querySelector('.card-shell')!.getBoundingClientRect()
      return { label: port.getAttribute('aria-label')!, equipment: (port.closest('.equipment-card') as SVGGElement).dataset.target!, point, rect: { left: rect.left, right: rect.right, top: rect.top, bottom: rect.bottom } }
    })
    const lines = [...svg.querySelectorAll<SVGGElement>('.connection')].map(connection => {
      const model = project.connections.find((item: { id: string }) => item.id === connection.getAttribute('data-target'))
      const path = connection.querySelector<SVGPathElement>('.connection-line')!
      const commands = path.getAttribute('d')!.match(/[ML]\s*-?[\d.]+\s+-?[\d.]+/g)!
      const point = (command: string) => { const [, x, y] = command.match(/[ML]\s*(-?[\d.]+)\s+(-?[\d.]+)/)!; return screenPoint(path, Number(x), Number(y)) }
      return { from: `${model.from.equipment}.${model.from.port}`, to: `${model.to.equipment}.${model.to.port}`, first: point(commands[0]), last: point(commands.at(-1)!) }
    })
    return { ports, lines, equipmentCount: project.equipment.length }
  })
  expect(geometry.equipmentCount).toBe(3)
  expect(geometry.ports).toHaveLength(4)
  for (const port of geometry.ports) {
    const outlet = / (air|water) outlet$/.test(port.label)
    expect(Math.abs(port.point.x - (outlet ? port.rect.right : port.rect.left))).toBeLessThan(1)
    expect(port.point.y).toBeGreaterThan(port.rect.top)
    expect(port.point.y).toBeLessThan(port.rect.bottom)
    const id = port.label.match(/ ([^ ]+),/)?.[1]
    const equipment = port.equipment
    const line = geometry.lines.find(item => item.from === `${equipment}.${id}` || item.to === `${equipment}.${id}`)
    expect(line, `missing connection for ${equipment}.${id}`).toBeTruthy()
    const edge = line!.from === `${equipment}.${id}` ? line!.first : line!.last
    expect(Math.hypot(port.point.x - edge.x, port.point.y - edge.y), `${equipment}.${id} line should terminate at its own port`).toBeLessThan(1)
  }
})
