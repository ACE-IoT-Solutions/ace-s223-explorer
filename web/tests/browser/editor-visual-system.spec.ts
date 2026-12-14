import {expect,test} from '@playwright/test';
import {fileURLToPath} from 'node:url';

test('editor import controls use shared fields, theme focus states and modal geometry on narrow screens',async({page})=>{
 await page.setViewportSize({width:390,height:844});await page.goto('./#editor');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 const example=page.getByRole('combobox',{name:'Load authored example',exact:true});await expect(example).toHaveAttribute('id','editor-authored-example');await expect(page.locator('label[for="editor-authored-example"]')).toHaveClass(/ace-field__label/);
 const zoom=page.getByRole('spinbutton',{name:'Zoom percent',exact:true});expect(await zoom.evaluate(input=>input.closest('label'))).toBeNull();await expect(zoom).toHaveAttribute('id',/.+/);
 const trigger=page.getByRole('button',{name:'Project JSON',exact:true});await trigger.click();const dialog=page.getByRole('dialog'),source=page.getByRole('textbox',{name:'Project JSON',exact:true});await expect(source).toBeFocused();await expect(page.locator('label[for="editor-project-json"]')).toHaveClass(/ace-field__label/);
 for(const theme of ['light','dark']){
  await page.evaluate(theme=>{document.documentElement.dataset.aceTheme=theme},theme);await source.focus();const styles=()=>source.evaluate(input=>{const value=getComputedStyle(input),probe=document.createElement('span');probe.style.borderColor='var(--ace-focus-border)';input.parentElement!.append(probe);const expected=getComputedStyle(probe).borderColor;probe.remove();return{actual:value.borderColor,expected,shadow:value.boxShadow}});await expect.poll(async()=>{const value=await styles();return value.actual===value.expected}).toBe(true);expect((await styles()).shadow).not.toBe('none');
  const box=(await dialog.boundingBox())!;expect(box.x).toBeGreaterThanOrEqual(0);expect(box.y).toBeGreaterThanOrEqual(0);expect(box.x+box.width).toBeLessThanOrEqual(390);expect(box.y+box.height).toBeLessThanOrEqual(844);await page.screenshot({path:fileURLToPath(new URL(`../../../verification/b-editor-import-${theme}-mobile.png`,import.meta.url))});
 }
 await source.fill('{invalid');await dialog.getByRole('button',{name:'Import JSON',exact:true}).click();await expect(dialog).toBeVisible();await dialog.getByRole('button',{name:'Refresh from project',exact:true}).click();expect(JSON.parse(await source.inputValue()).equipment.length).toBeGreaterThan(0);await source.press('Escape');await expect(dialog).toHaveCount(0);await expect(trigger).toBeFocused();
 await page.getByRole('button',{name:'Import RDF',exact:true}).click();await expect(page.getByRole('textbox',{name:'Turtle or TriG source',exact:true})).toBeFocused();await page.getByRole('button',{name:'Close dialog',exact:true}).click();
});
