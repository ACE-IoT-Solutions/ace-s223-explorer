import { expect, test, type Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';

async function loadReference(page: Page) {
  await page.goto('#editor');
  await expect(page.getByRole('button', { name: 'Load reference', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Load reference', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Project name', exact: true })).toHaveValue('Single duct VAV with chilled water');
}

async function generated(page: Page) {
  await page.getByRole('link', { name: 'Generated', exact: true }).click();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
}

test('lab: recover the supported model and preserve an arbitrary imported graph', async ({ page }) => {
  await loadReference(page);
  await page.getByRole('button', { name: 'View output', exact: true }).click();
  const model = await page.locator('.output-modal pre').innerText();
  expect(model).toContain('supply-temp');
  expect(model).toContain('http://data.ashrae.org/standard223#connectedTo');
  await page.getByRole('button', { name: 'Close', exact: true }).click();
  await page.getByRole('button', { name: 'New project', exact: true }).click();
  await page.getByRole('button', { name: 'Import Turtle', exact: true }).click();
  await page.getByRole('textbox', { name: 'Turtle source', exact: true }).fill(model);
  await page.getByRole('button', { name: 'Import graph', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Project name', exact: true })).toHaveValue('Single duct VAV with chilled water');
  await expect(page.getByRole('region', { name: 'Preserved RDF graph' })).toHaveCount(0);
  await expect(page.getByRole('heading', { name: 'Conforms to checked shapes', exact: true })).toBeVisible();

  const opaque = '<urn:lab:source> <urn:lab:note> "preserve the unrecognized statement" .';
  await page.getByRole('button', { name: 'Import Turtle', exact: true }).click();
  await page.getByRole('textbox', { name: 'Turtle source', exact: true }).fill(opaque);
  await page.getByRole('button', { name: 'Import graph', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Preserved Turtle graph', exact: true })).toHaveValue(/preserve the unrecognized statement/);
  await expect(page.getByRole('button', { name: 'Compile model', exact: true })).toBeDisabled();
  await page.getByRole('button', { name: 'Validate RDF', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'No supported S223 model found', exact: true })).toBeVisible();
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'Download Turtle', exact: true }).click()]);
  expect(await readFile((await download.path())!, 'utf8')).toContain('preserve the unrecognized statement');
  await page.reload();
  await expect(page.getByRole('textbox', { name: 'Preserved Turtle graph', exact: true })).toHaveValue(/preserve the unrecognized statement/);
  await page.getByRole('button', { name: 'Return to editor', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Compile model', exact: true })).toBeEnabled();
});

test('lab: load the reference and trace graph topology independently of layout', async ({ page }) => {
  await loadReference(page);
  await page.getByRole('button', { name: 'Compile model', exact: true }).click();
  const report = page.getByRole('region', { name: 'Semantic validation report' });
  await expect(report.getByRole('heading', { name: 'Conforms to checked shapes', exact: true })).toBeVisible();
  await expect(report).toContainText('0 findings');
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click();
  const json = page.getByRole('textbox', { name: 'Project JSON', exact: true });
  const before = JSON.parse(await json.inputValue());
  await page.getByRole('button', { name: 'Close', exact: true }).click();
  await page.locator('.equipment-card[data-target="coil"]').click({ position: { x: 45, y: 20 } });
  await page.getByRole('spinbutton', { name: 'Layout X', exact: true }).fill('700');
  await page.getByRole('spinbutton', { name: 'Layout X', exact: true }).press('Tab');
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click();
  const after = JSON.parse(await json.inputValue());
  expect(after.equipment.find((item: { id: string }) => item.id === 'coil').layout.x).toBe(700);
  expect(after.connections).toEqual(before.connections);
  await page.getByRole('button', { name: 'Close', exact: true }).click();
  await page.getByRole('button', { name: 'Compile model', exact: true }).click();
  await expect(report).toContainText('0 findings');
  await page.getByRole('link', { name: 'Generated', exact: true }).click();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
  const graph = page.getByLabel('Compiled Turtle graph');
  await expect(graph).toContainText('contains');
  await expect(graph).toContainText('mapsTo');
  await expect(graph).toContainText('hasObservationLocation');
  await expect(graph).toContainText('hasInput');
  await expect(graph).toContainText('hasOutput');
});

test('lab: inspect authored, inferred, and report RDF as separate downloads', async ({ page }) => {
  await loadReference(page);
  await page.getByRole('button', { name: 'Compile model', exact: true }).click();
  const report = page.getByRole('region', { name: 'Semantic validation report' });
  await expect(report).toContainText('0 findings');

  const outputs: Record<string, string> = {};
  for (const [button, file] of [
    ['Authored RDF', 'asserted-model.ttl'],
    ['Inferred RDF', 'inferred-model.ttl'],
    ['SHACL report', 'validation-report.ttl'],
  ]) {
    const [download] = await Promise.all([
      page.waitForEvent('download'),
      report.getByRole('button', { name: button, exact: true }).click(),
    ]);
    expect(download.suggestedFilename()).toBe(file);
    outputs[file] = await readFile((await download.path())!, 'utf8');
    expect(outputs[file].trim().length).toBeGreaterThan(30);
  }
  expect(outputs['asserted-model.ttl']).toContain('s223');
  expect(outputs['inferred-model.ttl']).toContain('http://data.ashrae.org/standard223#connectedTo');
  expect(outputs['inferred-model.ttl'].split('\n').filter(line => / \.$/.test(line.trim()))).toHaveLength(223);
  expect(outputs['validation-report.ttl']).toContain('ValidationReport');
  expect(outputs['asserted-model.ttl']).not.toBe(outputs['inferred-model.ttl']);
});

test('lab: trace Brick, FDD, graphics, and function bindings to the loaded graph', async ({ page }) => {
  await loadReference(page);
  await generated(page);
  const brick = page.locator('.artifact-panel').filter({ has: page.getByRole('heading', { name: 'Mapped building view', exact: true }) });
  await page.getByRole('button', { name: 'Expand members', exact: true }).click();
  await expect(page.locator('.brick-members')).not.toHaveCount(0);
  const mappedMembers = (await page.locator('.brick-members').allTextContents()).join('\n');
  expect(mappedMembers).toContain('vav-damper');
  expect(mappedMembers).toContain('coil');
  await expect(page.locator('.artifact-diagnostics')).toContainText('UnsupportedBrickMapping');
  await expect(page.locator('.generated-svg')).toContainText('Supply air temperature sensor');
  await expect(page.locator('.binding-list')).toContainText('supply-temp');

  await page.getByRole('button', { name: 'Evaluate rules', exact: true }).click();
  await expect(page.locator('.evaluation-results')).toContainText('unknown');
  const bindings = page.locator('.binding-table');
  await expect(bindings).toContainText('u_s');
  await expect(bindings).toContainText('u_m');
  await expect(bindings).toContainText('y');
  await expect(bindings).toContainText('cooling-valve-command');
  await expect(brick.locator('.brick-container').filter({ hasText: 'ahu' })).toContainText('System');
  await expect(brick).toContainText('1.5.0');
});

test('lab: run the physical reference simulation and change the outdoor-air fraction', async ({ page }) => {
  await loadReference(page);
  await generated(page);
  const simulation = page.locator('.simulation-panel');
  await simulation.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(simulation.getByRole('status')).toHaveText('Simulation complete');
  await expect(simulation.getByRole('heading', { name: 'Trends from 61 reported samples' })).toBeVisible();
  await expect(simulation.getByRole('img', { name: 'Supply air trend over simulation time' })).toBeVisible();
  await expect(simulation.getByRole('img', { name: 'Coil water trend over simulation time' })).toBeVisible();
  await expect(simulation.getByRole('img', { name: 'Cooling command trend over simulation time' })).toBeVisible();
  await expect(simulation).toContainText('Air energy balance residual');
  await expect(simulation).toContainText('Water balance residual');
  await expect(simulation).toContainText('Combined energy residual');
  const firstRange = await simulation.locator('.trend-row').first().locator('small').textContent();

  await simulation.getByLabel('Outdoor air fraction', { exact: true }).fill('0.5');
  await simulation.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(simulation.getByRole('status')).toHaveText('Simulation complete');
  const changedRange = await simulation.locator('.trend-row').first().locator('small').textContent();
  expect(changedRange).not.toBe(firstRange);
  await expect(simulation).toContainText('UA divided by the lower air or water heat capacity rate');
  await expect(simulation).toContainText('return-air temperature is a prescribed boundary');
});

test('lab: run the branched example and change an explicit air split', async ({ page }) => {
  await page.goto('#editor');
  await page.getByRole('button', { name: 'Load branched example', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Project name', exact: true })).toHaveValue('Parallel coil air and water network');
  await generated(page);
  const simulation = page.locator('.simulation-panel');
  await expect(simulation.getByRole('heading', { name: 'Air and water network run', exact: true })).toBeVisible();
  await simulation.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(simulation.getByRole('status')).toHaveText('Simulation complete');
  const network = simulation.getByRole('region', { name: 'Network property traces and balances' });
  for (const id of ['supply-temp', 'branch-2-temp', 'cooling-valve-command', 'valve-2-command']) {
    const trace = network.locator(`.property-trace[data-property="${id}"]`);
    await expect(trace).toBeVisible();
    expect((await trace.locator('polyline').getAttribute('points'))?.trim().split(/\s+/)).toHaveLength(61);
  }
  await network.getByText('Latest node temperatures and edge flows', { exact: true }).click();
  const flowTable = network.getByRole('table').filter({ has: page.getByRole('columnheader', { name: 'Connection', exact: true }) });
  const flow = async (id: string) => Number(await flowTable.getByRole('row').filter({ has: page.getByText(id, { exact: true }) }).getByRole('cell').nth(1).innerText());
  expect(await flow('air-to-coil-a') / await flow('air-to-coil-b')).toBeCloseTo(1, 3);

  await simulation.getByText('Network assumptions and local overrides', { exact: true }).click();
  await simulation.getByRole('spinbutton', { name: 'Air split weights: air-to-coil-a', exact: true }).fill('2');
  await simulation.getByRole('spinbutton', { name: 'Air split weights: air-to-coil-a', exact: true }).press('Tab');
  await simulation.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(simulation.getByRole('status')).toHaveText('Simulation complete');
  const latestFlows = network.getByText('Latest node temperatures and edge flows', { exact: true });
  if (!(await latestFlows.locator('..').evaluate(element => (element as HTMLDetailsElement).open))) await latestFlows.click();
  await expect.poll(async () => await flow('air-to-coil-a') / await flow('air-to-coil-b')).toBeCloseTo(2, 3);
  await network.getByText('Local conservation balances', { exact: true }).click();
  const balances = network.getByRole('table').filter({ has: page.getByRole('columnheader', { name: 'Mass residual (kg)', exact: true }) });
  await expect(balances).toContainText('air / coil');
  await expect(balances).toContainText('water / coil-2');
  for (const row of await balances.locator('tbody tr').all()) {
    const mass = Number(await row.getByRole('cell').nth(1).innerText());
    const energy = Number(await row.getByRole('cell').nth(2).innerText());
    expect(Number.isFinite(mass) && Math.abs(mass) < 1e-4).toBe(true);
    expect(Number.isFinite(energy) && Math.abs(energy) < 1e-2).toBe(true);
  }
  await network.getByText('Named boundary exchanges', { exact: true }).click();
  const boundaries = network.getByRole('table').filter({ has: page.getByRole('columnheader', { name: 'Boundary energy (J)', exact: true }) });
  expect(await boundaries.locator('tbody tr').count()).toBeGreaterThan(0);
});
