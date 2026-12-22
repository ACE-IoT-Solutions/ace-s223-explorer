import { expect, test } from '@playwright/test';
import { authoredLessons as lessons } from '../../src/data/lessons';

test('every lesson presents its exact escaped source, accessible figure, and worked reasoning', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  for (const lesson of lessons) {
    const section = lesson.sections.find(section => section.turtleExample && section.figure && section.workedExample)!;
    await page.goto(`./#learn/${lesson.id}/${section.id}`);
    const block = page.locator(`[id="${section.id}"]`);
    await expect(block).toBeVisible();
    const code = block.locator('.turtle-example code').first();
    await expect(code).toHaveText(section.turtleExample!.code);
    await expect(code.locator('*')).toHaveCount(0);
    const image = block.getByRole('img', { name: section.figure!.alt, exact: true });
    await image.scrollIntoViewIfNeeded();
    await expect.poll(() => image.evaluate((img: HTMLImageElement) => img.complete && img.naturalWidth > 0)).toBe(true);
    await expect(block.locator('.worked-answer')).not.toBeVisible();
    await block.getByText('Show answer',{exact:true}).click();
    await expect(block.locator('.worked-example li')).toHaveCount(section.workedExample!.reasoning.length);
    await expect(block.locator('.worked-answer')).toContainText(section.workedExample!.answer.replace(/`|\*\*/g, ''));
    await expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    await expect(block.locator('.section-anchor')).toHaveAttribute('href', `#learn/${lesson.id}/${section.id}`);
  }
  await page.locator('.lesson-article .turtle-example').first().screenshot({ path: '../verification/b-rich-lesson-source.png' });
  await page.locator('.lesson-article .worked-example').first().screenshot({ path: '../verification/b-rich-lesson-worked.png' });
});

test('section deep links survive reload and inline terms lead to their exact glossary entry', async ({ page }) => {
  const lesson = lessons[0];
  const section = lesson.sections[1];
  await page.goto(`./#learn/${lesson.id}/${section.id}`);
  await page.reload();
  const heading = page.locator(`[id="${section.id}"] h4`);
  await expect(heading).toBeVisible();
  const navigationBottom = await page.getByRole('navigation', { name: 'Main navigation' }).evaluate(node => node.getBoundingClientRect().bottom);
  await expect.poll(() => heading.evaluate(node => node.getBoundingClientRect().top)).toBeGreaterThan(navigationBottom);
  await expect.poll(() => heading.evaluate(node => node.getBoundingClientRect().bottom)).toBeLessThan(await page.evaluate(() => innerHeight));
  const link = page.locator('.lesson-article .inline-glossary').first();
  const id = (await link.getAttribute('href'))!.split('/')[1];
  await link.click();await page.getByRole('link',{name:'Open full glossary entry',exact:true}).click();
  await expect(page.locator(`[id="term-${id}"]`)).toBeFocused();
});

test('embedded RDF demo loads the real engine only on Run and preserves the saved editor model',async({page})=>{
 const marker='{"savedEditorModel":"preserve-this-browser-session"}';
 await page.addInitScript(value=>localStorage.setItem('ace-s223-project-v1',value),marker);
 const modules:string[]=[];page.on('request',request=>{if(request.url().includes('.wasm'))modules.push(request.url())});
 await page.goto('./#learn/lesson-2/lesson-2-asserted-inferred');
 const demo=page.getByRole('complementary',{name:'Explore asserted and inferred relationships',exact:true});
 await expect(demo.getByRole('button',{name:'Run inference',exact:true})).toBeVisible();expect(modules).toEqual([]);
 await demo.getByRole('button',{name:'Run inference',exact:true}).click();
 await expect(demo.getByRole('status')).toContainText('Inference complete',{timeout:90000});
 expect(modules.length).toBeGreaterThan(0);
 await expect(demo.getByLabel('asserted running-model graph',{exact:true})).toContainText('supply-temp');
 await demo.getByRole('button',{name:'Inferred statements',exact:true}).click();await expect(demo.getByLabel('inferred running-model graph',{exact:true})).toContainText('connectedTo');
 expect(await page.evaluate(()=>localStorage.getItem('ace-s223-project-v1'))).toBe(marker);
});
