import { expect, test } from '@playwright/test';

test('Generated follows an example import that completes after route navigation', async ({ page }) => {
  await page.goto('./#editor');
  await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
  await page.getByRole('button', { name: 'Load reference', exact: true }).click();
  await page.getByRole('link',{name:'Generated',exact:true}).click();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready', { timeout: 60000 });
  // Keep a previous generated result present while an asynchronous example
  // import starts; navigation must not require a second manual Compile action.
  await page.getByRole('link', { name: 'Learn', exact: true }).click();
  await page.getByRole('link', { name: 'Load instrumented AHU', exact: true }).click();
  await page.getByRole('link',{name:'Generated',exact:true}).click();
  await expect(page.locator('.engine-banner .project-name')).toHaveText('Instrumented heating/cooling AHU with graph-bound APAR', { timeout: 60000 });
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready', { timeout: 60000 });
  await page.getByRole('button',{name:'Engineering P&ID',exact:true}).click();
  await expect(page.locator('.generated-svg .HeatingCoil')).toHaveCount(1);
});
