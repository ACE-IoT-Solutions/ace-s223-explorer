import {expect,test} from '@playwright/test';

for(const example of ['air-handling-system','branched']){
 test(`${example} keeps the VAV beside a tall AHU without overlapping equipment`,async({page},info)=>{
  await page.emulateMedia({colorScheme:'dark'});
  await page.goto(`./#editor/example/${example}`);
  await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:60000});
  await page.getByRole('navigation',{name:'Main navigation'}).getByRole('link',{name:'Generated',exact:true}).click();
  const graphic=page.locator('.graphics-panel');
  await expect(graphic.getByText('Operator display ready',{exact:true})).toBeVisible({timeout:60000});
  await graphic.getByRole('button',{name:'Reading summary',exact:true}).click();
  const cards=await graphic.locator('.operator-card').evaluateAll(nodes=>nodes.map(node=>({
   id:node.getAttribute('data-owner-id')!,x:Number(node.getAttribute('data-x')),y:Number(node.getAttribute('data-y')),
   width:Number(node.getAttribute('data-width')),height:Number(node.getAttribute('data-height')),
  })));
  const ahu=cards.find(card=>card.id.endsWith(':entity:ahu'))!,vav=cards.find(card=>card.id.endsWith(':entity:vav'))!;
  expect(ahu).toBeTruthy();expect(vav).toBeTruthy();
  expect(vav.y+vav.height).toBeLessThan(ahu.y+ahu.height);
  expect(vav.y).toBeLessThan(500);
  for(let i=0;i<cards.length;i++)for(const b of cards.slice(i+1)){
   const a=cards[i]!;
   expect(a.x<b.x+b.width&&a.x+a.width>b.x&&a.y<b.y+b.height&&a.y+a.height>b.y,`${a.id} overlaps ${b.id}`).toBe(false);
  }
  await graphic.getByRole('button',{name:'Native size',exact:true}).click();
  await graphic.locator('.generated-svg').screenshot({path:info.outputPath('operator-compact-columns.png')});
 });
}

test('equipment without telemetry has one readable empty state beside its symbol',async({page},info)=>{
 await page.goto('./#editor/example/air-handling-system');
 await expect(page.locator('.native-editor-status')).toHaveText('Editor ready',{timeout:60000});
 await page.getByRole('navigation',{name:'Main navigation'}).getByRole('link',{name:'Generated',exact:true}).click();
 const graphic=page.locator('.graphics-panel');
 await expect(graphic.getByText('Operator display ready',{exact:true})).toBeVisible({timeout:60000});
  await graphic.getByRole('button',{name:'Reading summary',exact:true}).click();
 for(const id of ['chw-pump','zone-air-space']){
  const card=graphic.locator(`.operator-card[data-owner-id$=":entity:${id}"]`);
  await expect(card.locator('.operator-unbound')).toHaveCount(1);
  await expect(card).not.toContainText('No bound point readings');
  await expect(card).toContainText('No bound measurement');
 }
 const collisions=await graphic.locator('.operator-unbound').evaluateAll(rows=>rows.flatMap(row=>{
  const texts=Array.from(row.querySelectorAll('text'));
  const mark=row.querySelector('.operator-equipment') as SVGGraphicsElement;
  const body=row.closest('.operator-card')!.querySelector(':scope > rect') as SVGGraphicsElement;
  const bounds=body.getBoundingClientRect();
  const boxes=[mark,...texts].map(node=>({label:node.textContent??'',box:node.getBoundingClientRect()}));
  const errors:string[]=[];
  for(let i=0;i<boxes.length;i++){
   const a=boxes[i]!;
   if(a.box.left<bounds.left||a.box.right>bounds.right||a.box.top<bounds.top||a.box.bottom>bounds.bottom)errors.push(`outside card: ${a.label}`);
   for(const b of boxes.slice(i+1))if(a.box.left<b.box.right&&a.box.right>b.box.left&&a.box.top<b.box.bottom&&a.box.bottom>b.box.top)errors.push(`overlap: ${a.label} / ${b.label}`);
  }
  return errors;
 }));
 expect(collisions).toEqual([]);
 await graphic.getByRole('button',{name:'Fit graphic',exact:true}).click();
 await graphic.screenshot({path:info.outputPath('operator-empty-equipment.png')});
});
