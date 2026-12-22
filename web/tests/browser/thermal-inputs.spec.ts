import {expect,test} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import fs from 'node:fs';
const model=JSON.parse(fs.readFileSync(new URL('../../public/thermal-inputs/model.json',import.meta.url),'utf8'));
const context=new URL('../../public/thermal-inputs/thermal-context.json',import.meta.url);
test.setTimeout(120000);
test.beforeEach(async({page})=>{
 await page.addInitScript(model=>localStorage.setItem('ace-s223-project-v1',JSON.stringify(model)),model);
 await page.goto('./#workspace?layer=simulation');
 await expect(page.getByRole('heading',{name:'Air and water network run',exact:true})).toBeVisible({timeout:90000});
 await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:90000});
 await page.locator('#thermal-building-inputs>summary').click();
});
test('viewer can identify sources, units, supported format and illustrative download',async({page,request})=>{
 const guide=page.locator('#thermal-building-inputs');
 await expect(guide).toContainText('as-built drawings');await expect(guide).toContainText('automatic import of those formats is not implemented');
 await expect(guide).toContainText('A U-value alone does not determine thermal mass');
 await expect(guide).toContainText('illustrative two-room model');
 for(const name of ['Download thermal-context example','Download matching S223 model']){
  const href=await guide.getByRole('link',{name,exact:true}).getAttribute('href');const response=await request.get(href!);expect(response.ok()).toBe(true);expect(response.headers()['content-type']).toContain('application/json');expect(await response.json()).toBeTruthy();
 }
 for(const theme of ['light','dark']){
  await page.setViewportSize({width:390,height:844});await page.getByRole('combobox',{name:'Appearance',exact:true}).selectOption(theme);
  expect(await page.evaluate(()=>document.body.scrollWidth<=innerWidth)).toBe(true);
  const axe=await new AxeBuilder({page}).include('#thermal-building-inputs').withTags(['wcag2a','wcag2aa','wcag21aa']).analyze();expect(axe.violations).toEqual([]);
 }
});
test('thermal file is previewed before applying and does not rewrite S223',async({page})=>{
 const before=await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'));
 await page.getByLabel('Preview thermal-context JSON', {exact:true}).setInputFiles(context.pathname);
 await expect(page.getByText('The preview has not passed the Rust physical-model checks.',{exact:false})).toBeVisible();
 await expect(page.getByRole('link',{name:'Download current thermal context',exact:true})).toHaveCount(0);
 await page.getByRole('button',{name:'Apply thermal context',exact:true}).click();
 await expect(page.getByRole('link',{name:'Download current thermal context',exact:true})).toBeVisible();
 const href=await page.getByRole('link',{name:'Download current thermal context',exact:true}).getAttribute('href');const saved=JSON.parse(decodeURIComponent(href!.split(',')[1]));
 expect(saved.thermalEnvelope).toEqual(JSON.parse(fs.readFileSync(context,'utf8')).thermalEnvelope);
 expect(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))).toBe(before);
});
test('malformed or unrelated JSON leaves thermal context unapplied',async({page})=>{
 for(const content of ['{',JSON.stringify({unrelated:'BIM file'}),JSON.stringify({dynamicZoneIds:[],nodeVolumesM3:{},thermalEnvelope:{network:{parameterSource:'x'}}})]){
  await page.getByLabel('Preview thermal-context JSON',{exact:true}).setInputFiles({name:'bad-context.json',mimeType:'application/json',buffer:Buffer.from(content)});
  await expect(page.locator('#thermal-building-inputs').getByRole('alert')).toBeVisible();
  await expect(page.getByRole('button',{name:'Apply thermal context',exact:true})).toHaveCount(0);
 }
});
test('worked thermal example loads matching settings and produces sourced coupled results',async({page})=>{
 page.once('dialog',dialog=>{expect(dialog.type()).toBe('confirm');void dialog.accept()});
 await page.getByRole('link',{name:'Open worked thermal example',exact:true}).click();
 await expect(page.getByRole('spinbutton',{name:'Duration (s)',exact:true})).toHaveValue('7200');
 await expect(page.getByRole('spinbutton',{name:'Time step (s)',exact:true})).toHaveValue('60');
 await page.getByRole('button',{name:'Run simulation',exact:true}).click();
 await expect(page.getByRole('heading',{name:'Building thermal context',exact:true})).toBeVisible({timeout:90000});
 await expect(page.getByText('Shared room-air storage is counted once.',{exact:false})).toBeVisible();
 await expect(page.locator('.simulation-results')).toContainText('Illustrative teaching model, not measured or construction-derived');
 await expect(page.getByRole('spinbutton',{name:'Duration (s)',exact:true})).toHaveValue('7200');
 await expect(page.getByRole('spinbutton',{name:'Time step (s)',exact:true})).toHaveValue('60');
});
