import {expect,test} from '@playwright/test';
import {readFileSync,readdirSync} from 'node:fs';
const files=readdirSync(new URL('../../../examples/',import.meta.url)).filter(name=>name.endsWith('.json')).map(name=>({name,doc:JSON.parse(readFileSync(new URL(`../../../examples/${name}`,import.meta.url),'utf8'))})).filter(row=>row.doc.schema==='pid-project-v1');
test('all shipped authored models open with no blocked routes or duplicate Vue keys',async({page},info)=>{
 test.setTimeout(180000);const errors:string[]=[],checked:string[]=[];
 page.on('pageerror',e=>errors.push(e.message));page.on('console',m=>{if(/duplicate keys|duplicate.*key/i.test(m.text()))errors.push(m.text())});
 await page.goto('./#editor');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 for(const {name,doc} of files){
  await page.getByRole('button',{name:'Project JSON',exact:true}).click();await page.getByRole('textbox',{name:'Project JSON',exact:true}).fill(JSON.stringify(doc));await page.getByRole('button',{name:'Import JSON',exact:true}).click();
  await expect(page.getByRole('dialog')).toHaveCount(0,{timeout:60000});await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue(doc.project.name);await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:60000});
  await expect(page.locator('.blocked-routes')).toHaveCount(0);await page.getByRole('button',{name:'Control diagram',exact:true}).click();await expect(page.locator('.control-wire.blocked')).toHaveCount(0);await page.getByRole('button',{name:'System diagram',exact:true}).click();checked.push(name);
 }
 expect(checked).toHaveLength(14);expect(errors).toEqual([]);await info.attach('shipped-models',{body:JSON.stringify({checked,errors}),contentType:'application/json'});
});
