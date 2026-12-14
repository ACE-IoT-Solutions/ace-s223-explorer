import {expect,test} from '@playwright/test';
import { readFile } from 'node:fs/promises';
import hot from '../../../examples/hot-water-plant.json' with {type:'json'};

test('named authored-example route imports through the real project engine',async({page})=>{
 await page.goto('./#editor/example/hot-water-plant');
 await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue(hot.project.name);
 await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 await page.getByRole('button',{name:'Project JSON',exact:true}).click();
 const imported=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());
 expect(imported.project.id).toBe(hot.project.id);expect(imported.equipment.map((item:{id:string})=>item.id).sort()).toEqual(hot.equipment.map(item=>item.id).sort());
 await page.getByRole('button',{name:'Close dialog',exact:true}).click();
 await expect(page.getByRole('region',{name:'Preserved RDF graph'})).toHaveCount(0);
});
test('published pinned VAV RDF stays preserved and generates independent graphics with original identities',async({page})=>{
 await page.goto('./#editor/published/open223-vav');
 await expect(page.getByRole('status').filter({hasText:'Published RDF imported'})).toBeVisible({timeout:60000});
 await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:60000});
 await expect(page.getByRole('region',{name:'Preserved RDF graph'})).toHaveCount(0);
 await expect(page.locator('.native-canvas-svg')).toBeVisible();
 expect(await page.locator('.native-node').count()).toBeGreaterThan(0);
 await page.getByRole('button',{name:'Project JSON',exact:true}).click();
 const imported=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());
 expect(imported.rdfSource).toBeTruthy();
 expect(JSON.stringify(imported.rdfSource)).toContain('guideline36-2021-A-2');
 expect(Object.values(imported.rdfSource.resources).some(value=>typeof value==='string'&&value.includes('guideline36-2021-A-2'))).toBe(true);
 await page.getByRole('button',{name:'Close dialog',exact:true}).click();
 await page.getByRole('link',{name:'Generated',exact:true}).click();
 await expect(page.getByRole('heading',{name:'System graphic',exact:true})).toBeVisible({timeout:60000});
 await page.getByRole('button',{name:'Engineering P&ID',exact:true}).click();
 await expect(page.locator('.generated-svg svg')).toBeVisible();
 expect(await page.locator('.generated-svg').innerHTML()).toContain('guideline36-2021-A-2');
 const source=page.getByLabel('Model Turtle graph');
 await expect(source).toContainText('guideline36-2021-A-2');await expect(source).not.toContainText('urn:pid:reference-vav:entity:ahu');
});

test('named logical-System example loads without inventing a physical AHU', async ({ page }) => {
 const fixture=JSON.parse(await readFile(new URL('../../../examples/system-only-air-handler.json',import.meta.url),'utf8'));
 await page.goto('./#editor/example/system-only-air-handler');
 await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue(fixture.project.name);
 await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 await page.getByRole('button',{name:'Project JSON',exact:true}).click();
 const model=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());
 expect(model.project.id).toBe(fixture.project.id);
 expect(model.systems.find((item:{id:string})=>item.id==='ahu').members.slice().sort()).toEqual(fixture.systems.find((item:{id:string})=>item.id==='ahu').members.slice().sort());
 expect(model.equipment.some((item:{id:string})=>item.id==='ahu')).toBe(false);
 await page.getByRole('button',{name:'Close dialog',exact:true}).click();
 await expect(page.getByRole('heading',{name:'Conforms to checked shapes',exact:true})).toBeVisible();
 await page.getByRole('link',{name:'Generated',exact:true}).click();
 await expect(page.locator('.engine-banner')).toContainText('Generated views ready',{timeout:60000});
 await page.getByRole('button',{name:'Engineering P&ID',exact:true}).click();
 await expect(page.locator('.generated-svg svg')).toBeVisible();
 expect(await page.locator('.generated-svg').innerHTML()).toContain('urn:pid:system-only-air-handler:entity:ahu');
});
