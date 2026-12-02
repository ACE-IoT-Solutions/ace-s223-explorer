import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

test('branched network has independent traces, editable assumptions and narrow-screen balances', async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('./#generated');
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
  await page.getByRole('button', { name: 'Load branched example', exact: true }).click();
  await page.getByRole('button', { name: 'Compile model', exact: true }).click();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
  await expect(page.locator('.project-name')).toContainText('Parallel coil');
  await page.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('Simulation complete');
  const first = page.locator('.property-trace[data-property="supply-temp"]');
  const second = page.locator('.property-trace[data-property="branch-2-temp"]');
  await expect(first).toBeVisible();
  await expect(second).toBeVisible();
  const a = parseFloat(await first.locator('.trend-heading span').innerText());
  const b = parseFloat(await second.locator('.trend-heading span').innerText());
  expect(Math.abs(a - b)).toBeGreaterThan(0.01);
  await expect(second).toContainText('Individual scale');
  const before = await second.locator('polyline').getAttribute('points');
  await page.getByText('Network assumptions and local overrides', { exact: true }).click();
  await page.getByRole('spinbutton', { name: 'Node volumes (m³): air:coil-2', exact: true }).fill('6');
  await page.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('Simulation complete');
  expect(await second.locator('polyline').getAttribute('points')).not.toBe(before);
  for (const label of ['Latest node temperatures and edge flows', 'Local conservation balances', 'Named boundary exchanges']) {
    await page.getByText(label, { exact: true }).click();
  }
  await expect(page.getByRole('region', { name: 'Network property traces and balances' })).toContainText('chw-pump');
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1)).toBe(true);
  expect(await page.locator('.network-assumptions p').evaluate(element => parseFloat(getComputedStyle(element).fontSize))).toBeGreaterThanOrEqual(16);
  expect(await page.locator('.network-results td').first().evaluate(element => parseFloat(getComputedStyle(element).fontSize))).toBeGreaterThanOrEqual(16);
  expect((await new AxeBuilder({ page }).include('.simulation-panel').withTags(['wcag2a', 'wcag2aa', 'wcag21aa']).analyze()).violations).toEqual([]);
  await page.locator('.simulation-panel').screenshot({ path: '../verification/a9-branched-network.png' });
});
