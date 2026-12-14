import { expect, test } from '@playwright/test';
import { fileURLToPath } from 'node:url';
import { readFile } from 'node:fs/promises';

test('shared generated controls run actual simulation, APAR, exports and network numeric edits', async ({ page }) => {
  await page.goto('./#editor');
  await page.getByRole('button', { name: 'Load reference', exact: true }).click();
  await page.getByRole('link',{name:'Generated',exact:true}).click();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready', { timeout: 60000 });
  const simulation = page.locator('.simulation-panel');
  const duration = simulation.getByRole('spinbutton', { name: 'Duration (s)', exact: true });
  await expect(duration).toHaveValue('21600');
  await simulation.getByRole('button', { name: 'Increase Duration (s)', exact: true }).click();
  await expect(duration).toHaveValue('21615');
  await duration.press('ArrowDown');
  await expect(duration).toHaveValue('21600');
  await duration.fill('');
  await expect(simulation.getByRole('button', { name: 'Run simulation', exact: true })).toBeDisabled();
  await duration.fill('21600');
  await simulation.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(simulation.getByRole('status')).toHaveText('Simulation complete', { timeout: 60000 });
  await expect(simulation.locator('.property-trace')).not.toHaveCount(0);
  await expect(simulation.getByRole('button', { name: 'Stop', exact: true })).toBeDisabled();

  const apar = page.getByRole('article', { name: 'AHU performance assessment', exact: true });
  await expect(apar.getByRole('button', { pressed: true }).first()).toHaveClass(/ace-button--secondary/);
  await apar.getByRole('textbox', { name: 'APAR point series JSON', exact: true }).fill('[]');
  await apar.getByRole('button', { name: 'Evaluate APAR', exact: true }).click();
  await expect(apar.getByRole('status')).toHaveText('APAR evaluation complete', { timeout: 60000 });
  await expect(apar.locator('.apar-results>li')).toHaveCount(28);
  await expect(apar.locator('.apar-results .ace-badge')).toHaveCount(56);
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'Download Modelica', exact: true }).click()]);
  expect(await readFile((await download.path())!, 'utf8')).toContain('block');

  await simulation.getByText('Network assumptions and local overrides', { exact: true }).click();
  const toggle = simulation.getByRole('checkbox', { name: 'Use explicit network inputs', exact: true });
  if (!(await toggle.isChecked())) { await toggle.focus(); await page.keyboard.press('Space'); }
  await simulation.getByRole('spinbutton', { name: 'Fallback air source rate (kg/s)', exact: true }).fill('0.75');
  await expect(simulation.getByRole('spinbutton', { name: 'Fallback air source rate (kg/s)', exact: true })).toHaveValue('0.75');
  await simulation.getByRole('textbox', { name: 'New Signed air boundary flows (kg/s) identifier', exact: true }).fill('diagnostic-node');
  await simulation.getByRole('spinbutton', { name: 'New Signed air boundary flows (kg/s) value', exact: true }).fill('-0.5');
  const group = simulation.locator('.network-input-group').first();
  await group.getByRole('button', { name: 'Add', exact: true }).click();
  await expect(group.getByRole('spinbutton', { name: 'Signed air boundary flows (kg/s): diagnostic-node', exact: true })).toHaveValue('-0.5');
  await group.getByRole('button', { name: 'Remove boundaryFlowsKgS diagnostic-node', exact: true }).click();
  await expect(group.getByRole('spinbutton', { name: 'Signed air boundary flows (kg/s): diagnostic-node', exact: true })).toHaveCount(0);

  await page.setViewportSize({ width: 390, height: 844 });
  await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.evaluate(() => { document.documentElement.dataset.aceTheme = 'light'; });
  await expect.poll(() => page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--ace-text').trim())).toBe('#2A2E3C');
  await page.waitForTimeout(200);
  await simulation.screenshot({ style: '.main-nav { position: static !important; }', path: fileURLToPath(new URL('../../../verification/c-generated-light-mobile.png', import.meta.url)) });
});
