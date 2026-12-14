import { expect, test } from '@playwright/test';

test('appearance follows the system, persists explicit choice and fits narrow screens', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto('./#learn');
  const appearance = page.getByRole('combobox', { name: 'Appearance', exact: true });
  await expect(appearance).toHaveValue('system');
  await expect(page.locator('html')).toHaveAttribute('data-ace-theme', 'light');
  await page.emulateMedia({ colorScheme: 'dark' });
  await expect(page.locator('html')).toHaveAttribute('data-ace-theme', 'dark');
  await appearance.selectOption('light');
  await page.reload();
  await expect(appearance).toHaveValue('light');
  await expect(page.locator('html')).toHaveAttribute('data-ace-theme', 'light');
  await appearance.selectOption('dark');
  await page.emulateMedia({ colorScheme: 'light' });
  await expect(page.locator('html')).toHaveAttribute('data-ace-theme', 'dark');
  await page.setViewportSize({ width: 320, height: 800 });
  await expect(appearance).toBeVisible();
  await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await appearance.selectOption('system');
  await expect(page.locator('html')).toHaveAttribute('data-ace-theme', 'light');
  await appearance.focus();
  expect(await appearance.evaluate(element => getComputedStyle(element).boxShadow)).not.toBe('none');
});

test('saved preference is applied before the application starts', async ({ page }) => {
  await page.goto('./#learn');
  await page.getByRole('combobox', { name: 'Appearance', exact: true }).selectOption('light');
  // Block the Vue entry point; the head script still restores the saved theme.
  await page.route('**/*', route => route.request().resourceType() === 'script'
    && !new URL(route.request().url()).pathname.endsWith('/appearance.js')
    ? route.abort() : route.continue());
  await page.goto('./');
  await expect(page.locator('html')).toHaveAttribute('data-ace-theme', 'light');
  await expect(page.locator('#app')).toBeEmpty();
});
