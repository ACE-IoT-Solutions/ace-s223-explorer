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
  await page.getByRole('link',{name:'Generated',exact:true}).click();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
  await page.getByRole('button', { name: 'Engineering P&ID', exact: true }).click();
  await expect(page.locator('.generated-svg')).toContainText('Saved fan scenario');
  expect(wasmRequests.length).toBeGreaterThan(0);
  await page.reload();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
  await page.getByRole('button', { name: 'Engineering P&ID', exact: true }).click();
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
  expect(JSON.stringify(JSON.parse(cxf.text))).toContain('Reals.PID');
  const modelica = await downloaded(page, 'Download Modelica');
  expect(modelica.text).toContain('block GeneratedControl');
  expect(modelica.text).toContain('Buildings.Controls.OBC.CDL.Reals.PID');
  await page.getByRole('button', { name: 'Engineering P&ID', exact: true }).click();
  const svg = await downloaded(page, 'Download SVG');
  expect(svg.text).toContain('<svg');
  expect(svg.text).toContain('Supply fan');

  await page.getByRole('link',{name:'Editor',exact:true}).click();
  await page.locator('.model-records').getByRole('button',{name:'Supply fan Fan',exact:true}).click();
  await page.getByRole('textbox', { name: 'Name', exact: true }).fill('Renamed supply fan');
  await page.getByRole('textbox', { name: 'Name', exact: true }).press('Tab');
  await page.getByRole('link',{name:'Generated',exact:true}).click();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
  await page.getByRole('button', { name: 'Engineering P&ID', exact: true }).click();
  await expect(page.locator('.generated-svg')).toContainText('Renamed supply fan');
  expect(errors).toEqual([]);
});

test('actual simulation drives trends and point bindings; APAR preserves missing prerequisites', async ({ page }) => {
  await generated(page);
  await page.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('Simulation complete');
  await expect(page.getByRole('img', { name: 'Supply air: °C versus time in seconds' })).toBeVisible();
  const binding = page.locator('.binding-list li[data-property-id="urn:pid:reference-vav:entity:supply-temp"]').first();
  const final = await binding.locator('.binding-reading > strong').textContent();
  await page.getByRole('slider', { name: 'Simulation sample', exact: true }).press('Home');
  await expect(binding.locator('.binding-reading > strong')).toHaveText(/30(?:\.0+)?\s*°C/);
  expect(Math.abs(Number.parseFloat(final!) - 13)).toBeLessThan(0.05);
  await page.locator('.generated-svg').screenshot({ path: '../verification/b-generated-graphic.png', style: '.main-nav { position: static !important; }' });
  await page.locator('.simulation-panel').screenshot({ path: '../verification/b-generated-simulation.png', style: '.main-nav { position: static !important; }' });

  // The reference intentionally lacks several APAR prerequisites. Missing evidence
  // must remain explicit; sourced healthy/fault/unknown witnesses run in c10-authoring.
  const apar=page.getByRole('article',{name:'AHU performance assessment',exact:true});
  await apar.getByLabel('APAR point series JSON',{exact:true}).fill('[]');
  await apar.getByRole('button',{name:'Evaluate APAR',exact:true}).click();
  await expect(apar.getByRole('status')).toHaveText('APAR evaluation complete');
  await expect(apar.locator('.apar-results>li')).toHaveCount(28);
  await expect(apar.locator('.apar-results>li.fault')).toHaveCount(0);
  expect(await apar.locator('.apar-results>li').filter({hasText:/Not applicable|Applicability unknown/}).count()).toBeGreaterThan(0);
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
  await page.getByRole('link',{name:'Generated',exact:true}).click();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
  await page.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(page.locator('.simulation-panel [role="status"]')).toHaveText('Simulation needs attention');
  const diagnostic = page.locator('.simulation-panel .artifact-diagnostics li').filter({ has: page.getByText('UnconnectedActuator', { exact: true }) });
  await expect(diagnostic).toContainText('Connect both valve water ports into a continuous loop through a coil and pump before running the commanded valve.');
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
