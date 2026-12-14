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
  await expect(page.getByRole('spinbutton', { name: 'Duration (s)', exact: true })).toHaveValue('21600');
  await page.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('Simulation complete');
  const first = page.locator('.property-trace[data-property="supply-temp"]');
  const second = page.locator('.property-trace[data-property="branch-2-temp"]');
  await expect(first).toBeVisible();
  await expect(second).toBeVisible();
  // Both real loops settle at their distinct authored 13/14 °C targets; their
  // transient series must remain separately resolved across the full run.
  expect(await first.locator('polyline').getAttribute('points')).not.toBe(await second.locator('polyline').getAttribute('points'));
  for (const trace of [first, second]) {
    await expect(trace.locator('svg.trend-chart')).toHaveAttribute('role', 'img');
    await expect(trace.locator('svg.trend-chart')).toContainText('Time (s)');
    await expect(trace.locator('svg.trend-chart')).toContainText('°C');
    await expect(trace.locator('svg.trend-chart')).toContainText('21600');
    await expect(trace.locator('svg.trend-chart .axis')).toHaveCount(1);
    expect((await trace.locator('polyline').getAttribute('points'))!.trim().split(/\s+/)).toHaveLength(1441);
  }
  expect(Math.abs(Number.parseFloat((await first.locator('.trend-heading span').textContent())!) - 13)).toBeLessThan(0.05);
  expect(Math.abs(Number.parseFloat((await second.locator('.trend-heading span').textContent())!) - 14)).toBeLessThan(0.05);
  await expect(second).toContainText('t = 0 to 21600 s');
  const before = await second.locator('polyline').getAttribute('points');
  await page.getByText('Network assumptions and local overrides', { exact: true }).click();
  const network = page.locator('.network-assumptions');
  const explicit = network.getByRole('checkbox', { name: 'Use explicit network inputs', exact: true });
  if (!(await explicit.isChecked())) { await explicit.focus(); await page.keyboard.press('Space'); }
  const volumes = network.locator('.network-input-group').filter({ has: page.getByRole('heading', { name: 'Node volumes (m³)', exact: true }) });
  await volumes.getByRole('textbox', { name: 'New Node volumes (m³) identifier', exact: true }).fill('air:coil-2');
  await volumes.getByRole('spinbutton', { name: 'New Node volumes (m³) value', exact: true }).fill('6');
  await volumes.getByRole('button', { name: 'Add', exact: true }).click();
  await expect(volumes.getByRole('spinbutton', { name: 'Node volumes (m³): air:coil-2', exact: true })).toHaveValue('6');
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
