import { expect, test } from '@playwright/test';

test('selection hides previous editable fields while its native inspector is loading', async ({ page }) => {
  await page.addInitScript(() => {
    const send = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (message: any, options?: any) {
      if (message?.operation === 'editor_state') setTimeout(() => send.call(this, message, options), 300);
      else send.call(this, message, options);
    };
  });
  await page.goto('./#editor');
  const status = page.locator('.native-editor-status');
  await expect(status).toHaveText('Editor ready');
  await page.getByRole('button', { name: 'Load reference', exact: true }).click();
  await expect(status).toHaveText('Editor ready');
  const inspector = page.getByRole('complementary', { name: 'Selection inspector' });
  const port = (owner: string) => page.locator(`.native-port[data-endpoint-equipment="${owner}"][data-endpoint-port="air-in"]`);
  await port('outdoor-air-damper').focus();
  await port('outdoor-air-damper').press('Enter');
  await expect(status).toHaveText('Editor ready');
  await expect(inspector.locator('.native-source')).toContainText(':outdoor-air-damper:air-in');
  await port('return-air-damper').focus();
  await port('return-air-damper').press('Enter');
  await expect(status).toHaveText('Loading editor selection');
  await expect(inspector.getByRole('combobox', { name: 'Maps to parent port', exact: true })).toHaveCount(0);
  await expect(status).toHaveText('Editor ready');
  await expect(inspector.locator('.native-source')).toContainText(':return-air-damper:air-in');
  await inspector.getByRole('combobox', { name: 'Maps to parent port', exact: true }).selectOption('null');
  await expect(status).toHaveText('Editor ready');
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click();
  const document = JSON.parse(await page.getByRole('textbox', { name: 'Project JSON', exact: true }).inputValue());
  const input = (owner: string) => document.equipment.find((node: any) => node.id === owner).ports.find((item: any) => item.id === 'air-in');
  expect(input('return-air-damper').mapsTo ?? null).toBeNull();
  expect(input('outdoor-air-damper').mapsTo).toEqual({ equipment: 'ahu', port: 'outdoor-air-in' });
});
