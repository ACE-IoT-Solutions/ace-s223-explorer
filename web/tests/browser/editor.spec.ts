import { expect, test, type Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';

async function documentFromEditor(page: Page) {
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click();
  const text = await page.getByRole('textbox', { name: 'Project JSON', exact: true }).inputValue();
  await page.getByRole('button', { name: 'Close', exact: true }).click();
  return JSON.parse(text);
}

test('author topology with actual Rust worker, export, undo, and restore', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.goto('./#editor');
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible();
  await page.screenshot({ path: '../verification/b-reference-editor.png', fullPage: true });
  await page.getByRole('button', { name: 'New project', exact: true }).click();
  await expect.poll(async () => (await documentFromEditor(page)).equipment.length).toBe(0);
  await page.locator('.catalog-item').filter({ has: page.getByText('Fan', { exact: true }) }).click();
  await page.locator('.catalog-item').filter({ has: page.getByText('Damper', { exact: true }) }).click();
  await page.getByRole('button', { name: 'Fan air-out, air outlet', exact: true }).locator('circle').first().click();
  await page.getByRole('button', { name: 'Damper air-in, air inlet', exact: true }).locator('circle').first().click();
  const connected = await documentFromEditor(page);
  expect(connected.equipment).toHaveLength(2);
  expect(connected.connections).toHaveLength(1);
  await expect(page.getByRole('button', { name: 'Export .ttl', exact: true })).toBeEnabled();

  const [download] = await Promise.all([
    page.waitForEvent('download'),
    page.getByRole('button', { name: 'Export .ttl', exact: true }).click(),
  ]);
  expect(download.suggestedFilename()).toBe('untitled.ttl');
  const downloadPath = await download.path();
  expect(downloadPath).not.toBeNull();
  const downloadedTurtle = await readFile(downloadPath!, 'utf8');
  expect(downloadedTurtle).toContain('urn:pid:untitled:entity:fan');
  expect(downloadedTurtle).toContain('http://data.ashrae.org/standard223#connectsAt');

  await page.locator('.equipment-card[data-target="fan"] .equipment-card-button').click();
  await page.getByRole('textbox', { name: 'Display name', exact: true }).fill('Supply fan');
  await page.getByRole('textbox', { name: 'Display name', exact: true }).press('Tab');
  expect((await documentFromEditor(page)).equipment.find((item: { id: string }) => item.id === 'fan').name).toBe('Supply fan');
  await page.getByRole('button', { name: /Undo/ }).click();
  expect((await documentFromEditor(page)).equipment.find((item: { id: string }) => item.id === 'fan').name).toBe('Fan');
  await page.getByRole('button', { name: /Redo/ }).click();
  await page.getByRole('spinbutton', { name: 'Layout X', exact: true }).fill('510');
  await page.getByRole('spinbutton', { name: 'Layout X', exact: true }).press('Tab');
  expect((await documentFromEditor(page)).equipment.find((item: { id: string }) => item.id === 'fan').layout.x).toBe(510);
  await page.reload();
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible();
  expect((await documentFromEditor(page)).equipment.find((item: { id: string }) => item.id === 'fan').name).toBe('Supply fan');
  expect(errors).toEqual([]);
});

test('bad imports preserve current project; Rust diagnostics focus a broken connection', async ({ page }) => {
  await page.goto('./#editor');
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible();
  const before = await documentFromEditor(page);
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click();
  await page.getByRole('textbox', { name: 'Project JSON', exact: true }).fill('{"schema":"pid-project-v99"}');
  await page.getByRole('button', { name: 'Import JSON', exact: true }).click();
  await expect(page.getByRole('button').filter({ hasText: 'UnsupportedSchema' })).toBeVisible();
  await page.getByRole('button', { name: 'Close', exact: true }).click();
  expect(await documentFromEditor(page)).toEqual(before);

  before.connections[0].to.port = 'missing-port';
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click();
  await page.getByRole('textbox', { name: 'Project JSON', exact: true }).fill(JSON.stringify(before));
  await page.getByRole('button', { name: 'Import JSON', exact: true }).click();
  const diagnostic = page.locator('.diagnostic').filter({ hasText: 'MissingEndpoint' }).first();
  await expect(diagnostic).toBeVisible();
  await diagnostic.click();
  await expect(page.locator('.inspector')).toContainText('Directed connection');
  await expect(page.getByRole('button', { name: 'Export .ttl', exact: true })).toBeDisabled();
});

test('all portal routes work on a narrow screen without horizontal page overflow', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  const errors: string[] = [];
  page.on('pageerror', error => errors.push(error.message));
  for (const route of ['learn', 'editor', 'generated', 'glossary', 'quiz']) {
    await page.goto(`./#${route}`);
    await expect(page.getByRole('navigation', { name: 'Main navigation' })).toBeVisible();
    await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  }
  expect(errors).toEqual([]);
});

test('editor dialogs keep keyboard focus inside and restore the trigger on Escape', async ({ page }) => {
  await page.goto('./#editor');
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible();
  const trigger = page.getByRole('button', { name: 'Project JSON', exact: true });
  await trigger.click();
  await expect(page.getByRole('textbox', { name: 'Project JSON', exact: true })).toBeFocused();
  const last = page.getByRole('button', { name: 'Import JSON', exact: true });
  await last.focus();
  await last.press('Tab');
  const first = page.getByRole('button', { name: 'Close', exact: true });
  await expect(first).toBeFocused();
  await first.press('Shift+Tab');
  await expect(last).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(trigger).toBeFocused();
  const output = page.getByRole('button', { name: 'View output', exact: true });
  await output.click();
  await expect(page.locator('.output-modal pre')).toHaveAttribute('tabindex', '0');
  await page.keyboard.press('Escape');
  await expect(output).toBeFocused();
});
