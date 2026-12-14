import {expect,test} from '@playwright/test';
import {assertNativeAttachments,savedProject} from './native-geometry';

for(const id of ['fan','zone-air-space','coil']){
 test(`native ${id} ports remain attached during transformed drag, release and undo`,async({page},testInfo)=>{
  await page.goto('./#editor');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
  const node=page.locator(`.native-node[data-target="${id}"]`);
  for(const zoom of [100,45,180]){
   await page.getByRole('button',{name:'Fit model',exact:true}).click();const input=page.getByRole('spinbutton',{name:'Zoom percent',exact:true});await input.fill(String(zoom));await input.press('Enter');
   if(zoom===45)await page.getByRole('button',{name:'Pan left',exact:true}).click();
   let before=await savedProject(page);if(!before){await page.getByRole('button',{name:'Project JSON',exact:true}).click();before=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());await page.getByRole('button',{name:'Close dialog',exact:true}).click()}const item=before.equipment.find((item:{id:string})=>item.id===id);
   for(let attempt=0;attempt<40;attempt++){
    const body=await node.boundingBox(),viewport=await page.locator('.native-canvas-svg').boundingBox();if(!body||!viewport)throw new Error('Missing canvas geometry');
    const direction=body.x<viewport.x+20?'left':body.x+body.width>viewport.x+viewport.width-20?'right':body.y<viewport.y+20?'up':body.y+body.height>viewport.y+viewport.height-20?'down':null;
    if(!direction)break;await page.getByRole('button',{name:`Pan ${direction}`,exact:true}).click();
   }
   await page.locator('.native-canvas-svg').scrollIntoViewIfNeeded();
   const initial=await node.getAttribute('transform');
   const points=await node.evaluate(element=>{
    const matrix=element.getScreenCTM()!;const start=new DOMPoint(60,20).matrixTransform(matrix),end=new DOMPoint(70.125,25.375).matrixTransform(matrix);return{start:{x:start.x,y:start.y},end:{x:end.x,y:end.y}};
   });
   expect(await page.evaluate(({id,point})=>document.elementFromPoint(point.x,point.y)?.closest('.native-node')?.getAttribute('data-target')===id,{id,point:points.start}),`${id} at ${zoom}% must receive the pointer`).toBe(true);
   await page.mouse.move(points.start.x,points.start.y);await page.mouse.down();await page.mouse.move(points.end.x,points.end.y,{steps:6});
   await expect.poll(()=>node.getAttribute('transform')).not.toBe(initial);await assertNativeAttachments(page);
   await page.mouse.up();await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
   await expect.poll(async()=>(await savedProject(page)).equipment.find((row:{id:string})=>row.id===id).layout.x).toBeCloseTo(item.layout.x+10.125,2);
   await assertNativeAttachments(page);const after=await savedProject(page);expect(after.connections.map((connection:{from:unknown;to:unknown})=>[connection.from,connection.to])).toEqual(before.connections.map((connection:{from:unknown;to:unknown})=>[connection.from,connection.to]));
   const card=(await assertNativeAttachments(page)).cards.find(card=>card.id===id)!;expect(card.ports).toHaveLength(id==='coil'?4:id==='fan'?2:3);
   await page.screenshot({path:testInfo.outputPath(`${id}-${zoom}-released.png`)});
   await page.getByRole('button',{name:'Undo',exact:true}).click();await expect.poll(async()=>(await savedProject(page)).equipment.find((row:{id:string})=>row.id===id).layout).toEqual(item.layout);await assertNativeAttachments(page);
   await page.getByRole('button',{name:'Redo',exact:true}).click();await expect.poll(async()=>(await savedProject(page)).equipment.find((row:{id:string})=>row.id===id).layout).toEqual(after.equipment.find((row:{id:string})=>row.id===id).layout);await assertNativeAttachments(page);
  }
 });
}
