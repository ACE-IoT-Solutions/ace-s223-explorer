import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
const coverage = JSON.parse(readFileSync(new URL('../../../verification/a13-catalog.json', import.meta.url),'utf8'));

test('published coverage reflects its source report and static task resources resolve', async ({ page, request }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  const wasmRequests: string[] = [];
  page.on('request', request => { if (request.url().includes('.wasm')) wasmRequests.push(request.url()); });
  await page.goto('./#supported');
  await expect(page.getByRole('heading', { name: 'Supported subset', exact: true })).toBeVisible();
  await expect(page.locator('.coverage-grid article').first().locator('li')).toHaveCount(coverage.supported_equipment_classes.length);
  await expect(page.locator('.coverage-grid article').nth(1).locator('li')).toHaveCount(coverage.supported_sensor_classes.length);
  await expect(page.locator('.unavailable dt')).toHaveCount(Object.keys(coverage.unsupported_template_defaults).length);
  await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  expect(wasmRequests).toEqual([]);
  for (const path of ['project-schema.json','supported-subset.json','agent-guide.html','llms.txt','robots.txt','sitemap.xml','favicon.svg','site.webmanifest']) {
    const response = await request.get(`./${path}`);
    expect(response.ok(), path).toBe(true);
    expect(await response.text(), path).not.toContain('<div id="app">');
  }
  const schema = await (await request.get('./project-schema.json')).json();
  expect(schema.$ref).toBe('#/$defs/ProjectDocument');
  expect(schema.$defs.ProjectDocument.additionalProperties).toBe(false);
  const manifest = await (await request.get('./site.webmanifest')).json();
  expect(manifest.start_url).toBe('./#learn');
  await page.screenshot({ path: '../verification/b-supported-subset-mobile.png', fullPage: false });
});

test('quiz displays authored topic and difficulty and links review to a real section', async ({ page }) => {
  await page.route(/^https:\/\/script\.google\.com\//, route => route.abort());
  await page.goto('./#quiz');
  const remote=await page.getByRole('textbox',{name:'Email address'}).count()>0;
  if(remote){await page.getByRole('textbox',{name:'Email address'}).fill('learner@example.invalid');await page.getByRole('checkbox').focus();await page.keyboard.press('Space');await expect(page.getByRole('checkbox')).toBeChecked()}
  await page.getByRole('button',{name:remote?'Start quiz':'Start practice',exact:true}).click();
  await expect(page.locator('.question-tags span')).toHaveCount(2);
  await expect(page.locator('.question-tags span').last()).toHaveText(/foundation|applied|analysis/);
  await page.getByRole('radio').first().check();
  await page.getByRole('button', { name: 'Check answer', exact: true }).click();
  const link = page.locator('.question-reading a').first();
  const href = (await link.getAttribute('href'))!;
  expect(href).toMatch(/^#learn\/lesson-\d+\/lesson-\d+-/);
  await link.click();
  await expect(page.locator(`[id="${href.split('/')[2]}"]`)).toBeVisible();
});
