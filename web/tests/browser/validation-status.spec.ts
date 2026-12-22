import {createHash} from 'node:crypto';
import {expect,test} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test('final portal page distinguishes native checks, external references and unvalidated scope',async({page,request})=>{
 await page.goto('./#learn');
 const nav=page.getByRole('navigation',{name:'Main navigation'});
 await expect(nav.getByRole('link').last()).toHaveText('Validation');
 await nav.getByRole('link',{name:'Validation',exact:true}).click();
 await expect(page.getByRole('main',{name:'Validation'})).toBeVisible();
 await expect(page.getByRole('heading',{name:'Checked on captured builds',exact:true})).toBeVisible();
 await expect(nav.getByRole('link',{name:'Validation',exact:true})).toHaveAttribute('aria-current','page');
 await expect(page.getByRole('heading',{name:'Not yet validated',exact:true})).toBeVisible();
 await expect(page.getByRole('main')).toContainText('63 signals and 5,868 published reference values');
 await expect(page.getByRole('main')).toContainText('passes 2 selected VDI 6007 room-envelope cases over 60 days');
 await expect(page.getByRole('main')).toContainText('That air/water API passed 0 of these building cases; 2 were blocked');
 await expect(page.getByRole('main')).toContainText('12 complete native/WASM comparisons pass');
 await expect(page.getByRole('heading',{name:"Where to get your building's thermal inputs",exact:true})).toBeVisible();
 await expect(page.getByRole('main')).toContainText('not independent evidence that the underlying physics is correct');
 await expect(page.getByRole('main')).toContainText('mocked submissions');
 await expect(page.getByRole('main')).toContainText('Remote execution is not recorded');
 const manifestLink=page.getByRole('link',{name:'Selected-receipt manifest',exact:true});
 const url=await manifestLink.getAttribute('href');const response=await request.get(url!);expect(response.ok()).toBe(true);const manifest=await response.json();
 for(const file of manifest.files){const data=await request.get(new URL(file.path,response.url()).href);expect(data.ok(),file.path).toBe(true);expect(data.headers()['content-type']).toContain('application/json');const bytes=await data.body();expect(bytes.length,file.path).toBe(file.bytes);expect(createHash('sha256').update(bytes).digest('hex'),file.path).toBe(file.sha256)}
 const links=await page.locator('main a').evaluateAll(items=>items.map(item=>(item as HTMLAnchorElement).href));
 for(const link of [...new Set(links)]){const target=new URL(link),res=await request.get(target.href);expect(res.ok(),link).toBe(true);if(target.hash&&!target.hash.startsWith('#workspace')){const html=await res.text();expect(html,link).toContain(`id="${target.hash.slice(1)}"`)}}
 await page.reload();await expect(page.getByRole('heading',{name:'Validation status',exact:true})).toBeVisible();
});

test('validation page follows ACE themes and fits narrow screens',async({page})=>{
 for(const theme of ['light','dark']){
  await page.setViewportSize({width:390,height:844});await page.goto('./#validation');
  await expect(page.getByRole('heading',{name:'Checked on captured builds',exact:true})).toBeVisible();
  await page.getByRole('combobox',{name:'Appearance',exact:true}).selectOption(theme);
  await expect(page.locator('html')).toHaveAttribute('data-ace-theme',theme);
  expect(await page.evaluate(()=>document.body.scrollWidth<=innerWidth)).toBe(true);
  const results=await new AxeBuilder({page}).include('main').withTags(['wcag2a','wcag2aa','wcag21aa']).analyze();expect(results.violations).toEqual([]);
 }
});

test('missing validation evidence does not render successful check cards',async({page})=>{
 await page.route('**/validation/status.json',route=>route.fulfill({status:503,body:'Unavailable'}));
 await page.goto('./#validation');await expect(page.getByRole('alert')).toContainText('Validation evidence could not be loaded');
 await expect(page.getByRole('heading',{name:'Checked on captured builds',exact:true})).toHaveCount(0);
 await expect(page.getByRole('main')).toContainText('Full building simulation has not been validated');
});
