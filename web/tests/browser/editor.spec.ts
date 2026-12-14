import { expect, test, type Page } from '@playwright/test';
import { readFile } from 'node:fs/promises';

async function documentFromEditor(page: Page) {
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click();
  const text = await page.getByRole('textbox', { name: 'Project JSON', exact: true }).inputValue();
  await page.getByRole('button', { name: 'Close dialog', exact: true }).click();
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
  for(const name of ['Fan','Damper']){await page.locator('.palette-item').filter({has:page.locator('strong').getByText(name,{exact:true})}).click();await expect(page.locator('.native-editor-status')).toHaveText('Editor ready')}
  await page.locator('.native-canvas-svg').scrollIntoViewIfNeeded();
  const from=await page.locator('.native-port[data-endpoint-equipment="fan"][data-endpoint-port="air-out"] circle').first().boundingBox();
  const to=await page.locator('.native-port[data-endpoint-equipment="damper"][data-endpoint-port="air-in"] circle').first().boundingBox();
  for(const box of [from!,to!])expect(await page.evaluate(box=>!!document.elementFromPoint(box.x+box.width/2,box.y+box.height/2)?.closest('.native-port'),box)).toBe(true);
  await page.mouse.move(from!.x+from!.width/2,from!.y+from!.height/2);await page.mouse.down();await page.mouse.move(to!.x+to!.width/2,to!.y+to!.height/2,{steps:10});await page.mouse.up();await expect(page.locator('.native-connection')).toHaveCount(1);
  const connected = await documentFromEditor(page);
  expect(connected.equipment).toHaveLength(2);
  expect(connected.connections).toHaveLength(1);
  await expect(page.getByRole('button', { name: 'Export S223 Turtle', exact: true })).toBeEnabled();

  const [download] = await Promise.all([
    page.waitForEvent('download'),
    page.getByRole('button', { name: 'Export S223 Turtle', exact: true }).click(),
  ]);
  expect(download.suggestedFilename()).toBe('untitled.ttl');
  const downloadPath = await download.path();
  expect(downloadPath).not.toBeNull();
  const downloadedTurtle = await readFile(downloadPath!, 'utf8');
  expect(downloadedTurtle).toContain('urn:pid:untitled:entity:fan');
  expect(downloadedTurtle).toMatch(/s223:connectsAt|http:\/\/data\.ashrae\.org\/standard223#connectsAt/);

  const fan=page.locator('.native-node[data-target="fan"]');await fan.focus();await fan.press('Enter');
  const name=page.getByRole('complementary',{name:'Selection inspector'}).getByRole('textbox',{name:'Name',exact:true});
  await name.fill('Supply fan');await name.press('Tab');
  await expect.poll(async()=>(await documentFromEditor(page)).equipment.find((item:{id:string})=>item.id==='fan').name).toBe('Supply fan');
  await page.getByRole('button',{name:'Undo',exact:true}).click();
  await expect.poll(async()=>(await documentFromEditor(page)).equipment.find((item:{id:string})=>item.id==='fan').name).toBe('Fan');
  await page.getByRole('button',{name:'Redo',exact:true}).click();
  const beforeMove=(await documentFromEditor(page)).equipment.find((item:{id:string})=>item.id==='fan').layout.x;
  await fan.focus();await fan.press('ArrowRight');
  await expect.poll(async()=>(await documentFromEditor(page)).equipment.find((item:{id:string})=>item.id==='fan').layout.x).toBe(beforeMove+10);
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
  const unsupported=page.getByRole('button').filter({has:page.locator('[title="UnsupportedSchema"]')});
  await expect(unsupported).toBeVisible();await expect(unsupported).toContainText('Unsupported Schema');
  await page.getByRole('button', { name: 'Close dialog', exact: true }).click();
  expect(await documentFromEditor(page)).toEqual(before);

  before.connections[0].to.port = 'missing-port';
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click();
  await page.getByRole('textbox', { name: 'Project JSON', exact: true }).fill(JSON.stringify(before));
  await page.getByRole('button', { name: 'Import JSON', exact: true }).click();
  const diagnostic = page.locator('.diagnostic').filter({has:page.locator('[title="MissingEndpoint"]')}).first();
  await expect(diagnostic).toBeVisible();
  await diagnostic.click();
  await expect(page.getByRole('complementary',{name:'Selection inspector'})).toContainText('Connection');
  await expect(page.getByRole('button', { name: 'Export S223 Turtle', exact: true })).toBeDisabled();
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
  const first = page.getByRole('button', { name: 'Close dialog', exact: true });
  await expect(first).toBeFocused();
  await first.press('Shift+Tab');
  await expect(last).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(trigger).toBeFocused();
  const output = page.getByRole('button', { name: 'View output', exact: true });
  await output.click();
  await expect(page.locator('pre.output-modal')).toHaveAttribute('tabindex', '0');
  await page.keyboard.press('Escape');
  await expect(output).toBeFocused();
});
