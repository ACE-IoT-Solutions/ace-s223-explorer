import {test,expect,type Page} from '@playwright/test';
import {readFileSync} from 'node:fs';
import {createInspector} from '@ace-iot/cdl-inspector';
test.setTimeout(180000);
const ready=(page:Page)=>expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:60000});
const model=(page:Page)=>page.evaluate(()=>JSON.parse(localStorage.getItem('ace-s223-project-v1')??'{}'));
const port=(page:Page,id:string,name:string)=>page.locator(`[data-control-function="${id}"][data-control-port="${name}"] rect`);
async function wire(page:Page,from:string,to:string,input:string){
 const a=(await port(page,from,'y').boundingBox())!,b=(await port(page,to,input).boundingBox())!;
 await page.mouse.move(a.x+a.width/2,a.y+a.height/2);await page.mouse.down();await page.mouse.move(b.x+b.width/2,b.y+b.height/2,{steps:8});await page.mouse.up();await ready(page);
}
test('workspace authors typed CDL fan-out, exports it through the shared inspector and undoes one wire',async({page})=>{
 await page.goto('./#workspace/example/reference?layer=control');await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue('Single duct VAV with chilled water',{timeout:120000});await ready(page);
 const controller=page.locator('.native-node[data-target="ahu-controller"]');await controller.focus();await page.keyboard.press('Enter');await ready(page);
 await page.getByRole('button',{name:'Palette',exact:true}).click();
 await page.getByRole('tab',{name:'controls',exact:true}).click();
 const before=await model(page);
 async function add(search:string,label:string){
  await page.getByRole('searchbox',{name:'Search palette',exact:true}).fill(search);
  await page.locator('.native-palette-list button').filter({has:page.locator('strong').getByText(label,{exact:true})}).click();await ready(page);
  const next=await model(page);return next.functionBlocks.filter((item:{id:string})=>!before.functionBlocks.some((old:{id:string})=>old.id===item.id)).find((item:{id:string})=>!created.includes(item.id)).id as string;
 }
 const created:string[]=[];const constant=await add('Reals.Sources.Constant','Constant');created.push(constant);const value=page.locator('.control-parameters').getByRole('spinbutton',{name:'Constant value',exact:true});await value.fill('2');await value.press('Tab');await ready(page);const sum=await add('Reals.Add','Add');created.push(sum);
 await page.getByRole('button',{name:'Palette',exact:true}).click();await page.getByRole('button',{name:'Fit control blocks',exact:true}).click();
 await wire(page,constant,sum,'u1');await wire(page,constant,sum,'u2');
 const connected=await model(page);expect(connected.functionWires.length).toBe((before.functionWires??[]).length+2);
 const constantName=await page.locator(`.control-node[data-target="${constant}"]`).getAttribute('data-cdl-instance');const sumName=await page.locator(`.control-node[data-target="${sum}"]`).getAttribute('data-cdl-instance');
 await expect(page.locator('.workspace-actions').getByText('Previous results · updating',{exact:true})).toHaveCount(0,{timeout:120000});
 const [download]=await Promise.all([page.waitForEvent('download'),page.getByRole('button',{name:'Download CXF JSON-LD',exact:true}).click()]);
 const inspector=await createInspector(readFileSync(new URL('../../node_modules/@ace-iot/cdl-inspector/wasm/cdl_inspect_bg.wasm',import.meta.url)));
 const inspected=inspector.inspectCxf(readFileSync((await download.path())!,'utf8'));expect(inspected.ok).toBe(true);if(!inspected.ok)return;
 const root=inspected.instances.find(item=>item.path.length===1)!;
 expect(root.connections.filter(edge=>edge.declaration.a.instance===constantName&&edge.declaration.b.instance===sumName).map(edge=>edge.declaration.b.connector).sort()).toEqual(['u1','u2']);
 const tools=page.locator('.project-tools');await tools.locator(':scope > summary').click();await tools.getByRole('button',{name:'Undo',exact:true}).click();await ready(page);
 expect((await model(page)).functionWires.length).toBe(connected.functionWires.length-1);
});
