import { expect, test, type Page } from '@playwright/test'

async function readProject(page: Page) {
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click()
  const document = JSON.parse(await page.getByRole('textbox', { name: 'Project JSON', exact: true }).inputValue())
  await page.getByRole('button', { name: 'Close dialog', exact: true }).click()
  return document
}

test('Brick overlay stays active and follows the current draft through drag, regeneration, undo, and redo', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await page.getByRole('button', { name: 'Load reference', exact: true }).click()
  await expect(page.locator('.native-editor-status')).toHaveText('Editor ready')
  await page.getByRole('button', { name: 'Brick view', exact: true }).click()

  await expect(page.locator('.brick-diagram-svg')).toBeVisible()
  await page.getByRole('button', { name: 'Edit composition', exact: true }).first().click()
  const tab = page.getByRole('button', { name: 'Brick view', exact: true })
  const groups = page.locator('.native-brick-overlay')
  await expect(tab).toHaveAttribute('aria-pressed','true')
  await expect(groups.first()).toBeVisible()
  const target = await page.locator('.native-brick-overlay[data-brick-source$=":ahu"]').getAttribute('data-brick-source')
  if (!target) throw new Error('Brick container overlay has no source IRI')
  const beforeDocument = await readProject(page)
  await expect(page.locator('.native-editor-status')).toHaveText('Editor ready')
  await page.getByRole('button', { name: 'Fit model', exact: true }).click()
  await page.evaluate(() => {
    const statuses: string[] = [], gaps: number[] = []
    ;(window as Window & { __brickOverlayGaps?: number[] }).__brickOverlayGaps = gaps
    ;(window as Window & { __brickStatuses?: string[] }).__brickStatuses = statuses
    const list = document.querySelector('.brick-artifact-list')!
    new MutationObserver(() => {
      const status = list.querySelector('[role="status"]')?.textContent
      if (status) statuses.push(status)
      if (!document.querySelector('.native-brick-overlay')) gaps.push(performance.now())
    }).observe(document.querySelector('.canvas-panel')!, { childList: true, characterData: true, subtree: true })
  })

  const overlay = page.locator(`.native-brick-overlay[data-brick-source="${target}"] rect`)
  const beforeOverlay = await overlay.boundingBox()
  if (!beforeOverlay) throw new Error('AHU Brick overlay has no bounds')
  const card = page.locator('.native-node[data-target="fan"] .symbol-body')
  const beforeCard = await card.boundingBox()
  if (!beforeCard) throw new Error('Chilled water coil card is not visible')
  const origin = { x: beforeCard.x + beforeCard.width * .42, y: beforeCard.y + beforeCard.height * .38 }
  await page.mouse.move(origin.x, origin.y)
  await page.mouse.down()
  await page.mouse.move(origin.x + 15, origin.y + 12, { steps: 5 })
  await expect(tab).toHaveAttribute('aria-pressed','true')
  await expect(page.locator(`.native-brick-overlay[data-brick-source="${target}"]`)).toBeVisible()
  await expect.poll(async () => { const bounds = await card.boundingBox(); return bounds ? Math.abs(bounds.x - beforeCard.x - 15) : Infinity }).toBeLessThan(2)
  const heldCard = await card.boundingBox()
  if (!heldCard) throw new Error('Equipment card disappeared during Brick view drag')
  expect(Math.abs(heldCard.x - beforeCard.x - 15)).toBeLessThan(2)
  expect(Math.abs(heldCard.y - beforeCard.y - 12)).toBeLessThan(2)
  const heldOverlay = await overlay.boundingBox()
  if (!heldOverlay) throw new Error('Brick overlay disappeared during preview')
  expect(Math.abs((heldOverlay.x + heldOverlay.width) - (beforeOverlay.x + beforeOverlay.width) - (heldCard.x - beforeCard.x))).toBeLessThan(2)
  await page.mouse.up()

  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await expect(page.locator(`.native-brick-overlay[data-brick-source="${target}"]`)).toBeVisible()
  await expect(tab).toHaveAttribute('aria-pressed','true')
  await expect(page.locator('.brick-artifact-list [role="status"]')).toHaveCount(0)
  const afterDrag = await card.boundingBox()
  if (!afterDrag) throw new Error('Equipment card disappeared after drag regeneration')
  expect(afterDrag.x).not.toBeCloseTo(beforeCard.x, 1)
  expect(afterDrag.y).not.toBeCloseTo(beforeCard.y, 1)

  const afterDocument = await readProject(page)
  await page.getByRole('button', { name: 'Undo', exact: true }).click()
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await expect(page.locator(`.native-brick-overlay[data-brick-source="${target}"]`)).toBeVisible()
  await expect(tab).toHaveAttribute('aria-pressed','true')
  await expect(page.locator('.brick-artifact-list [role="status"]')).toHaveCount(0)
  const afterUndo = await card.boundingBox()
  if (!afterUndo) throw new Error('Equipment card disappeared after undo')
  expect(Math.abs(afterUndo.x - beforeCard.x)).toBeLessThan(1)
  expect(Math.abs(afterUndo.y - beforeCard.y)).toBeLessThan(1)
  expect(await readProject(page)).toEqual(beforeDocument)

  await page.getByRole('button', { name: 'Redo', exact: true }).click()
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await expect(page.locator(`.native-brick-overlay[data-brick-source="${target}"]`)).toBeVisible()
  await expect(tab).toHaveAttribute('aria-pressed','true')
  await expect(page.locator('.brick-artifact-list [role="status"]')).toHaveCount(0)
  const afterRedo = await card.boundingBox()
  if (!afterRedo) throw new Error('Equipment card disappeared after redo')
  expect(Math.abs(afterRedo.x - afterDrag.x)).toBeLessThan(1)
  expect(Math.abs(afterRedo.y - afterDrag.y)).toBeLessThan(1)
  expect(await readProject(page)).toEqual(afterDocument)
  expect(await page.evaluate(() => (window as Window & { __brickOverlayGaps?: number[] }).__brickOverlayGaps ?? [])).toEqual([])
})
