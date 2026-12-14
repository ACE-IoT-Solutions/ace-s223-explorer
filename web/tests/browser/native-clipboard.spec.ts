import {expect,test,type Page} from '@playwright/test';
const ready=(page:Page)=>expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
async function document(page:Page){await page.getByRole('button',{name:'Project JSON',exact:true}).click();const doc=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());await page.getByRole('button',{name:'Close dialog',exact:true}).click();return doc}
async function add(page:Page,name:string){await page.getByRole('searchbox',{name:'Search palette'}).fill(name);await page.locator('.native-palette-list button').filter({has:page.locator('strong').filter({hasText:new RegExp(`^${name}$`)})}).click();await ready(page)}

test('Shift selection copies and pastes a native typed fragment as one undo item',async({page})=>{
 await page.goto('./#editor');await ready(page);await page.getByRole('button',{name:'New project',exact:true}).click();await ready(page);await add(page,'Fan');await add(page,'Damper');
 await page.locator('.native-node[data-target="fan"] .symbol-body').click({modifiers:['Shift']});await expect(page.getByText('2 selected · Shift-click to add or remove',{exact:true})).toBeVisible();
 const before=await document(page);await page.getByRole('button',{name:'Copy selection',exact:true}).click();await expect(page.getByText('Selection copied.',{exact:true})).toBeVisible();
 for(let i=0;i<8;i++)await page.getByRole('button',{name:'Pan right',exact:true}).click();
 await page.getByRole('button',{name:'Paste selection',exact:true}).click();await ready(page);await expect(page.getByText('Selection pasted.',{exact:true})).toBeVisible();
 const after=await document(page);expect(after.equipment).toHaveLength(4);expect(new Set(after.equipment.map((item:{id:string})=>item.id)).size).toBe(4);for(const original of before.equipment)expect(after.equipment.find((item:{id:string})=>item.id===original.id)).toEqual(original);
 await expect(page.getByText('2 selected · Shift-click to add or remove',{exact:true})).toBeVisible();
 await page.getByRole('button',{name:'Undo',exact:true}).click();await ready(page);expect((await document(page)).equipment).toEqual(before.equipment);await page.getByRole('button',{name:'Redo',exact:true}).click();await ready(page);expect((await document(page)).equipment).toEqual(after.equipment);
});

test('keyboard clipboard survives a new project and preserves typed fragments with one undo',async({page})=>{
 await page.goto('./#editor');await ready(page);await page.getByRole('button',{name:'New project',exact:true}).click();await ready(page);await add(page,'Fan');await add(page,'Damper');
 await page.locator('.native-node[data-target="fan"] .symbol-body').click({modifiers:['Shift']});const source=await document(page);
 const canvas=page.locator('.native-canvas-svg');await canvas.focus();await canvas.press('ControlOrMeta+c');await expect(page.getByText('Selection copied.',{exact:true})).toBeVisible();
 await page.getByRole('button',{name:'New project',exact:true}).click();await ready(page);const blank=await document(page);blank.project.id='clipboard-destination';await page.getByRole('button',{name:'Project JSON',exact:true}).click();await page.getByRole('textbox',{name:'Project JSON',exact:true}).fill(JSON.stringify(blank));await page.getByRole('button',{name:'Import JSON',exact:true}).click();await ready(page);const destination=await document(page);expect(destination.equipment).toHaveLength(0);expect(destination.project.id).not.toBe(source.project.id);
 await canvas.focus();await canvas.press('ControlOrMeta+v');await ready(page);await expect(page.getByText('Selection pasted.',{exact:true})).toBeVisible();const pasted=await document(page);
 expect(pasted.equipment).toHaveLength(2);expect(pasted.equipment.map((item:{template:string})=>item.template).sort()).toEqual(source.equipment.map((item:{template:string})=>item.template).sort());expect(pasted.project).toEqual(destination.project);expect(pasted.connections).toEqual(destination.connections);
 await page.getByRole('button',{name:'Undo',exact:true}).click();await ready(page);expect(await document(page)).toEqual(destination);await page.getByRole('button',{name:'Redo',exact:true}).click();await ready(page);expect(await document(page)).toEqual(pasted);
 // A focused node must pass the same browser shortcut through its SVG handlers.
 const node=page.locator('.native-node').first();await node.focus();await node.press('ControlOrMeta+c');await expect(page.getByText('Selection copied.',{exact:true})).toBeVisible();
});
