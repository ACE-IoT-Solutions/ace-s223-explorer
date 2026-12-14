import { expect, test } from '@playwright/test';
import { readFile } from 'node:fs/promises';
import protocol from '../../../contracts/engine-protocol.json' with { type: 'json' };

test('actual worker binary accepts matching RPCs and persists a real native edit', async ({ page }) => {
  let workerUrl = '';
  page.on('request', request => { if (/engine\.worker.*\.(?:ts|js)(?:\?.*)?$/.test(request.url())) workerUrl = request.url(); });
  await page.goto('./#editor');
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible();
  const name = page.getByRole('textbox', { name: 'Project name', exact: true });
  await name.fill('Binary identity proof');
  await name.press('Tab');
  await expect.poll(() => page.evaluate(() => {
    const saved = localStorage.getItem('ace-s223-project-v1');
    return saved ? JSON.parse(saved).project.name : null;
  })).toBe('Binary identity proof');
  await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
  expect(workerUrl).not.toBe('');
  const rejected = await page.evaluate(({ url, identity }) => new Promise<{ error?: string; value?: unknown }>(resolve => {
    const worker = new Worker(url, { type: 'module' });
    worker.onmessage = event => { worker.terminate(); resolve(event.data); };
    // A stale caller must be rejected before native model parsing is attempted.
    worker.postMessage({ id: 42, operation: 'editor_operation', args: ['invalid JSON', 'null'], identity });
  }), { url: workerUrl, identity: { ...protocol, wasmSha256: '0'.repeat(64) } });
  expect(rejected.error).toContain('EngineCompatibilityMismatch');
  expect(rejected.value).toBeUndefined();
});

for (const legacy of [true, false]) {
  test(`rejects ${legacy ? 'legacy unsigned' : 'same-schema stale binary'} worker replies while preserving saved models`, async ({ page }) => {
    const saved = await readFile(new URL('../../../examples/single-duct-vav.json', import.meta.url), 'utf8');
    await page.addInitScript(value => localStorage.setItem('ace-s223-project-v1', value), saved);
    const identity = legacy ? undefined : { ...protocol, wasmSha256: '0'.repeat(64) };
    // Deliberately emulate an older cached worker transport, not native model behavior.
    await page.route(/engine\.worker.*\.(?:ts|js)(?:\?.*)?$/, route => route.fulfill({
      contentType: 'text/javascript',
      body: `self.onmessage=event=>self.postMessage({id:event.data.id,identity:${JSON.stringify(identity) ?? 'undefined'},value:{}});`,
    }));
    await page.goto('./#editor');
    await expect(page.locator('.diagnostic').filter({ hasText: 'EngineCompatibilityMismatch' }).first()).toBeVisible();
    await expect(page.locator('.diagnostic').filter({ hasText: 'Saved models are preserved' }).first()).toBeVisible();
    expect(await page.evaluate(() => localStorage.getItem('ace-s223-project-v1'))).toBe(saved);
  });
}
