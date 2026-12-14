import { expect, test } from '@playwright/test'

test('canvas grid covers the visible SVG viewport through pan, zoom, and resize', async ({ page }, testInfo) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()

  const svg = page.locator('.native-canvas-svg')
  const grid = svg.locator('[data-testid="canvas-grid"]')
  const rect = grid.locator('rect')
  const pattern = grid.locator('pattern')
  await expect(grid).toBeAttached()

  async function expectCoverage() {
    const result = await svg.evaluate(async (element) => {
      const svg = element as SVGSVGElement
      const grid = svg.querySelector('[data-testid="canvas-grid"]') as SVGGElement
      const bounds = grid.querySelector('rect')!.getBBox()
      const inverse = svg.getScreenCTM()!.inverse()
      const screen = svg.getBoundingClientRect()
      const corners = [[screen.left, screen.top], [screen.right, screen.top], [screen.left, screen.bottom], [screen.right, screen.bottom]]
        .map(([x, y]) => {
          const point = svg.createSVGPoint(); point.x = x!; point.y = y!
          return point.matrixTransform(inverse)
        })
      const geometry = corners.every(point => point.x >= bounds.x - 0.01 && point.x <= bounds.x + bounds.width + 0.01 && point.y >= bounds.y - 0.01 && point.y <= bounds.y + bounds.height + 0.01)
      const camera = svg.querySelector<SVGGElement>('.native-world')!.transform.baseVal.consolidate()!.matrix
      const pattern = grid.querySelector('pattern')!.patternTransform.baseVal.consolidate()!.matrix
      const aligned = ['a', 'b', 'c', 'd', 'e', 'f'].every(key => Math.abs(camera[key as keyof DOMMatrix] as number - (pattern[key as keyof DOMMatrix] as number)) < 1e-9)

      // Paint the real grid subtree at the SVG's CSS pixel dimensions and confirm
      // that dots reach every viewport edge. A defs-only regression cannot pass.
      const clone = svg.cloneNode(false) as SVGSVGElement
      clone.setAttribute('width', `${screen.width}`); clone.setAttribute('height', `${screen.height}`)
      clone.setAttribute('style', `color:${getComputedStyle(svg).color}`)
      clone.append(grid.cloneNode(true))
      const image = new Image()
      const url = URL.createObjectURL(new Blob([new XMLSerializer().serializeToString(clone)], { type: 'image/svg+xml' }))
      try {
        image.src = url
        await image.decode()
        const canvas = document.createElement('canvas'); canvas.width = Math.ceil(screen.width); canvas.height = Math.ceil(screen.height)
        const context = canvas.getContext('2d')!
        context.drawImage(image, 0, 0)
        const edge = 64
        const patches = [[0, 0], [canvas.width - edge, 0], [0, canvas.height - edge], [canvas.width - edge, canvas.height - edge]]
        const painted = patches.map(([x, y]) => {
          const data = context.getImageData(Math.max(0, x!), Math.max(0, y!), Math.min(edge, canvas.width), Math.min(edge, canvas.height)).data
          for (let alpha = 3; alpha < data.length; alpha += 4) if (data[alpha]! > 0) return true
          return false
        })
        return { geometry, painted, aligned }
      } finally { URL.revokeObjectURL(url) }
    })
    expect(result.geometry, 'grid rect must include all four corners of the actual SVG viewport, including letterbox space').toBe(true)
    expect(result.painted, 'rendered grid dots must reach all four viewport edge patches').toEqual([true, true, true, true])
    expect(result.aligned, 'grid pattern must use the same camera matrix as the model').toBe(true)
  }

  await expectCoverage()
  await page.getByRole('button', { name: 'Zoom out' }).click()
  await page.getByRole('button', { name: 'Zoom out' }).click()
  await expectCoverage()
  await page.getByRole('button', { name: 'Fit model' }).click()
  await page.getByRole('button', { name: 'Pan left' }).click()
  await expect(pattern).toHaveAttribute('patternTransform', /translate\(/)
  await expectCoverage()
  await page.getByRole('button', { name: 'Pan right' }).click()
  await page.getByRole('button', { name: 'Pan right' }).click()
  await expect(pattern).toHaveAttribute('patternTransform', /translate\(/)
  await expectCoverage()
  await page.getByRole('button', { name: 'Zoom in' }).click()
  await expect(pattern).toHaveAttribute('patternTransform', /scale\(/)
  await expectCoverage()

  await page.setViewportSize({ width: 1180, height: 820 })
  await expect.poll(async () => {
    const box = await rect.boundingBox()
    const canvas = await svg.boundingBox()
    return Boolean(box && canvas && Math.abs(box.width - canvas.width) < 1 && Math.abs(box.height - canvas.height) < 1)
  }).toBe(true)
  await expectCoverage()
  const fan=page.locator('.native-node[data-target="fan"]')
  await fan.focus()
  await fan.press('Enter')
  await expect(page.getByRole('complementary',{name:'Selection inspector'}).locator('h2')).toHaveText('Supply fan')
  await page.getByRole('spinbutton', { name: 'Layout X', exact: true }).fill('-800')
  await page.getByRole('spinbutton', { name: 'Layout X', exact: true }).press('Tab')
  await expectCoverage()
  await page.screenshot({ path: testInfo.outputPath('continuous-grid.png'), fullPage: true })
})
