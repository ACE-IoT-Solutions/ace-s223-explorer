import { expect, test, type Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';
import { readFileSync } from 'node:fs';
const reference = JSON.parse(readFileSync(new URL('../../../examples/single-duct-vav.json', import.meta.url), 'utf8'));

async function generated(page: Page) {
  await page.goto('./#generated');
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
}
async function downloaded(page: Page, button: string) {
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: button, exact: true }).click()]);
  return { name: download.suggestedFilename(), text: await readFile((await download.path())!, 'utf8') };
}

test('learning loads without WASM and direct generated startup restores the saved model first', async ({ page }) => {
  const wasmRequests: string[] = [];
  page.on('request', request => { if (/\.wasm(?:\?|$)/.test(request.url())) wasmRequests.push(request.url()); });
  await page.goto('./#learn');
  await expect(page.getByRole('heading', { name: /Make building systems/ })).toBeVisible();
  expect(wasmRequests).toHaveLength(0);
  const saved = JSON.parse(JSON.stringify(reference));
  saved.equipment.find((item: { id: string }) => item.id === 'fan').name = 'Saved fan scenario';
  await page.evaluate(document => localStorage.setItem('ace-s223-project-v1', JSON.stringify(document)), saved);
  await page.getByRole('link', { name: 'Generated', exact: true }).click();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
  await expect(page.locator('.generated-svg')).toContainText('Saved fan scenario');
  expect(wasmRequests.length).toBeGreaterThan(0);
  await page.reload();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
  await expect(page.locator('.generated-svg')).toContainText('Saved fan scenario');
});

test('graph-derived Brick, graphic, and control exports track model edits', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', error => errors.push(error.message));
  await generated(page);
  await expect(page.getByRole('heading', { name: 'Mapped building view' })).toBeVisible();
  await expect(page.locator('.brick-members')).toHaveCount(0);
  await page.getByRole('button', { name: 'Expand members', exact: true }).click();
  await expect(page.locator('.brick-members')).not.toHaveCount(0);
  await expect(page.locator('.relationship-list')).toContainText('hasPart');

  const cxf = await downloaded(page, 'Download CXF JSON-LD');
  expect(cxf.name).toBe('control.cxf.jsonld');
  expect(JSON.stringify(JSON.parse(cxf.text))).toContain('SupplyAirTemperatureControl');
  const modelica = await downloaded(page, 'Download Modelica');
  expect(modelica.text).toContain('block GeneratedControl');
  expect(modelica.text).toContain('SupplyAirTemperatureControl');
  const svg = await downloaded(page, 'Download SVG');
  expect(svg.text).toContain('<svg');
  expect(svg.text).toContain('Supply fan');

  await page.getByRole('link', { name: 'Editor', exact: true }).click();
  await page.locator('.equipment-card[data-target="fan"]').click({ position: { x: 40, y: 20 } });
  await page.getByRole('textbox', { name: 'Display name', exact: true }).fill('Renamed supply fan');
  await page.getByRole('textbox', { name: 'Display name', exact: true }).press('Tab');
  await page.getByRole('link', { name: 'Generated', exact: true }).click();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
  await expect(page.locator('.generated-svg')).toContainText('Renamed supply fan');
  expect(errors).toEqual([]);
});

test('actual simulation drives trends and point bindings; FDD explains three states', async ({ page }) => {
  await generated(page);
  await page.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('Simulation complete');
  await expect(page.getByRole('img', { name: 'Supply air trend over simulation time' })).toBeVisible();
  const binding = page.locator('.binding-list li[data-property-id="urn:pid:reference-vav:entity:supply-temp"]').first();
  const final = await binding.locator('.binding-reading > strong').textContent();
  await page.getByRole('slider', { name: 'Simulation sample', exact: true }).press('Home');
  await expect(binding.locator('.binding-reading > strong')).toHaveText('30');
  expect(final).not.toBe('30');
  await page.locator('.generated-svg').screenshot({ path: '../verification/b-generated-graphic.png', style: '.main-nav { position: static !important; }' });
  await page.locator('.simulation-panel').screenshot({ path: '../verification/b-generated-simulation.png', style: '.main-nav { position: static !important; }' });

  const field = page.getByRole('textbox', { name: 'Point series JSON' });
  const sampleSeries = (value: number) => [{ propertyId: 'urn:pid:reference-vav:entity:supply-temp', unitIri: 'http://qudt.org/vocab/unit/DEG_C', samples: [0, 15, 30].map(timestamp => ({ timestamp, value })) }];
  for (const [data, state] of [[sampleSeries(16), 'healthy'], [sampleSeries(5), 'fault'], [[], 'unknown']] as const) {
    await field.fill(JSON.stringify(data));
    await page.getByRole('button', { name: 'Evaluate rules', exact: true }).click();
    await expect(page.locator('.rule-results .state-label').first()).toHaveText(state);
  }
  await field.fill(JSON.stringify([{ ...sampleSeries(16)[0], unitIri: 'http://qudt.org/vocab/unit/K' }]));
  await page.getByRole('button', { name: 'Evaluate rules', exact: true }).click();
  await expect(page.locator('.evaluation-results')).toContainText('UnitMismatch');
  await expect(page.locator('.rule-results .state-label').first()).toHaveText('unknown');
  await page.getByRole('button', { name: 'Reset', exact: true }).click();
  await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('No simulation run');
  await expect(page.locator('.simulation-results')).toHaveCount(0);
});

test('unsupported water topology reports diagnostics instead of a fabricated trend', async ({ page }) => {
  await page.goto('./#editor');
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible();
  const project = JSON.parse(JSON.stringify(reference));
  const waterConnection = project.connections.findIndex((item: { from: { equipment: string } }) => item.from.equipment === 'chw-pump');
  expect(waterConnection).toBeGreaterThanOrEqual(0);
  project.connections.splice(waterConnection, 1);
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click();
  await page.getByRole('textbox', { name: 'Project JSON', exact: true }).fill(JSON.stringify(project));
  await page.getByRole('button', { name: 'Import JSON', exact: true }).click();
  await page.getByRole('link', { name: 'Generated', exact: true }).click();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
  await page.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('Simulation needs attention');
  await expect(page.locator('.simulation-panel .artifact-diagnostics')).not.toBeEmpty();
  await expect(page.locator('.simulation-results')).toHaveCount(0);
});

test('stopping a pending simulation terminates it and permits a fresh run', async ({ page }) => {
  await generated(page);
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const pattern = '**/*s223_wasm_bg*.wasm';
  await page.route(pattern, async route => {
    await gate;
    await route.continue().catch(() => { /* Stopping the worker cancels this fetch. */ });
  });
  await page.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('Running simulation');
  await page.getByRole('button', { name: 'Stop', exact: true }).click();
  await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('Simulation stopped');
  release();
  await page.unroute(pattern);
  await expect(page.locator('.simulation-results')).toHaveCount(0);
  await page.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('Simulation complete');
});
