import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {expect,test} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test('standalone portal documents preserve exact ACE stylesheet provenance',async({request})=>{
 const shared=readFileSync(new URL('../../src/vendor/ace/system.css',import.meta.url),'utf8');
 const response=await request.get('./ace/system.css');expect(response.ok()).toBe(true);expect(await response.text()).toBe(shared);
 const manifest=await(await request.get('./ace/manifest.json')).json();expect(manifest.sha256).toBe(createHash('sha256').update(shared).digest('hex'));
});

for(const document of ['model-basis','agent-guide'])for(const theme of ['light','dark'] as const)test(`${document} follows ACE ${theme} appearance and keyboard navigation at narrow and wide widths`,async({page})=>{
 await page.emulateMedia({colorScheme:theme});
 await page.goto(`./${document}.html`);
 await expect(page.locator('html')).toHaveAttribute('data-ace-theme',theme);
 const h1=page.getByRole('heading',{level:1});await expect(h1).toBeVisible();
 for(const width of [320,1440]){
  await page.setViewportSize({width,height:900});
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  const styles=await page.locator('main').evaluate(main=>{
   const root=getComputedStyle(document.documentElement),body=getComputedStyle(document.body),card=getComputedStyle(main),heading=getComputedStyle(document.querySelector('h1')!);
   const resolve=(value:string,property:string)=>{const probe=document.createElement('span');probe.style.setProperty(property,value);main.append(probe);const result=getComputedStyle(probe).getPropertyValue(property);probe.remove();return result};
   return{fontSize:root.fontSize,bodyFont:body.fontFamily,headingFont:heading.fontFamily,bodyToken:root.getPropertyValue('--ace-font-body').trim(),headingToken:root.getPropertyValue('--ace-font-heading').trim(),card:card.backgroundColor,cardToken:resolve('var(--ace-card-bg)','background-color'),text:heading.color,textToken:resolve('var(--ace-text)','color'),link:getComputedStyle(document.querySelector('nav a')!).color,linkToken:resolve('var(--ace-secondary)','color')};
  });
  expect(styles.fontSize).toBe('15px');expect(styles.bodyFont).toContain('Montserrat');expect(styles.headingFont).toContain('Source Sans');expect(styles.card).toBe(styles.cardToken);expect(styles.text).toBe(styles.textToken);expect(styles.link).toBe(styles.linkToken);
 }
 await page.setViewportSize({width:320,height:900});
 await page.keyboard.press('Tab');await expect(page.getByRole('link',{name:'Skip to content',exact:true})).toBeFocused();await page.keyboard.press('Enter');await expect(page.getByRole('main')).toBeFocused();
 await page.getByRole('link',{name:'Learn',exact:true}).focus();const focus=await page.getByRole('link',{name:'Learn',exact:true}).evaluate(link=>{const style=getComputedStyle(link);return{width:style.outlineWidth,style:style.outlineStyle}});expect(focus).toEqual({width:'2px',style:'solid'});
 expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21a','wcag21aa']).analyze()).violations).toEqual([]);
});
