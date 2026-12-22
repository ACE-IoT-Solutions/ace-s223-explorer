import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {runningExample,layerHref} from '../../src/data/layer-learning';
import savedModel from '../../../examples/guideline36-two-zone.json' with {type:'json'};
import fixture from '../../src/data/lesson-observation-experiment.json' with {type:'json'};

test('teaching links select one running Property and return to its lesson',async({page})=>{
 test.setTimeout(180000);await page.goto('./#learn/lesson-1');
 const link=page.getByRole('link',{name:'Explore the model and layers',exact:true});await expect(link).toHaveAttribute('href',layerHref('hmi'));await link.click();
 await expect(page.locator('.native-source')).toHaveText(fixture.property,{timeout:120000});
 await page.getByRole('link',{name:'Back to lesson 1',exact:true}).click();
 const lesson=page.locator('.lesson-article');await expect(lesson.locator('.lesson-takeaways li')).toHaveCount(3);
 const worked=lesson.locator('.worked-example').first();await expect(worked.locator('.worked-answer')).not.toBeVisible();await worked.getByText('Show answer',{exact:true}).click();await expect(worked.locator('.worked-answer')).toBeVisible();
});

test('one edit badges unopened uses and persists until dismissed',async({page})=>{
 test.setTimeout(180000);await page.setViewportSize({width:1440,height:1000});await page.goto(`./#workspace/example/${runningExample}?layer=hmi&select=${encodeURIComponent(fixture.property)}&return=learn/lesson-1`);
 const inspector=page.getByRole('complementary',{name:'Selection inspector'});await expect(inspector.locator('.native-source')).toHaveText(fixture.property,{timeout:120000});
 await expect(page.locator('.lineage-panel')).not.toContainText('Not evaluated yet',{timeout:120000});await expect(page.locator('.lineage-panel .lineage-uses>div')).toHaveCount(6,{timeout:120000});
 const name=inspector.getByRole('textbox',{name:'Name',exact:true});await name.fill('Supply temperature training');await name.press('Tab');
 await expect(page.locator('.edit-impact')).toContainText(/This edit affected [1-5] layers/,{timeout:120000});
 for(const id of ['brick','simulation','control'])await expect(page.locator(`#layer-change-${id}`)).toBeVisible({timeout:120000});
 const a11y=await new AxeBuilder({page}).include('.layer-tabs').withTags(['wcag2a','wcag2aa','wcag21a','wcag21aa']).analyze();expect(a11y.violations).toEqual([]);
 const count=await page.locator('.layer-change').count();await page.getByRole('tab',{name:'Brick',exact:true}).click();await expect(page.locator('.edit-impact')).toBeVisible();expect(await page.locator('.layer-change').count()).toBe(count);
 await page.getByRole('button',{name:'Dismiss edit summary',exact:true}).click();await expect(page.locator('.edit-impact')).toHaveCount(0);
});

test('closing experiment runs a PI contrast and preserves workspace storage',async({page})=>{
 test.setTimeout(180000);const saved='{"saved":"preserve-pedagogy-experiment"}';await page.addInitScript(saved=>localStorage.setItem('ace-s223-project-v1',saved),saved);await page.goto('./#learn/lesson-9/lesson-9-change-one-triple');
 const demo=page.getByRole('complementary',{name:'Change one triple, watch the layers'});await demo.getByRole('button',{name:'Change PI gain and compare response',exact:true}).click();await expect(demo.getByRole('status')).toContainText('One S231 PI gain changed',{timeout:120000});await expect(demo).toContainText('The sampled response changed.');await expect(demo.locator('.layer-results')).toContainText('Control · model use changed');await expect(demo.locator('.layer-results')).toContainText('Brick · model use unchanged');await demo.getByRole('button',{name:'Move observation and regenerate layers',exact:true}).click();await expect(demo.getByRole('status')).toContainText('Comparison complete',{timeout:120000});await expect(demo.locator('.comparison-results>section')).toHaveCount(2);expect(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))).toBe(saved);
});

test('example replacement asks before discarding saved work',async({page})=>{
 test.setTimeout(180000);await page.addInitScript(model=>localStorage.setItem('ace-s223-project-v1',JSON.stringify({...model,project:{...model.project,name:'Saved training work'}})),savedModel);await page.goto('./#workspace');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});await page.reload();await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:120000});const before=await page.evaluate(()=>JSON.parse(localStorage.getItem('ace-s223-project-v1')!));page.once('dialog',dialog=>{expect(dialog.type()).toBe('confirm');void dialog.dismiss()});await page.goto('./#workspace/example/apar-instrumented-ahu?layer=hmi');await expect(page).toHaveURL(/#workspace\?layer=hmi$/,{timeout:120000});const after=await page.evaluate(()=>JSON.parse(localStorage.getItem('ace-s223-project-v1')!));expect(after.project).toEqual(before.project);expect(after.properties.map((p:{id:string})=>p.id).sort()).toEqual(before.properties.map((p:{id:string})=>p.id).sort());
});

test('model and use panes stay visible at 1024 pixels',async({page})=>{
 test.setTimeout(120000);await page.setViewportSize({width:1024,height:768});await page.goto('./#workspace');await expect(page.getByRole('region',{name:'Persistent S223 model'})).toBeVisible();await expect(page.getByRole('region',{name:'Generated layers'})).toBeVisible();expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
});
