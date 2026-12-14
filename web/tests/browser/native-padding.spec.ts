import {expect,test,type Page} from '@playwright/test';
import {readFileSync} from 'node:fs';
const reference=JSON.parse(readFileSync(new URL('../../../examples/single-duct-vav.json',import.meta.url),'utf8'));
async function headersInsideFrames(page:Page){
 const measured=await page.locator('.native-frame').evaluateAll(frames=>frames.map(frame=>{
  const rect=frame.querySelector<SVGRectElement>('.native-frame-hit')!,header=frame.querySelector<SVGTextElement>('.native-frame-label')!;
  const box=rect.getBBox(),text=header.getBBox();return{header:header.textContent,left:text.x-box.x,right:box.x+box.width-text.x-text.width,top:text.y-box.y,bottom:box.y+box.height-text.y-text.height};
 }));
 for(const frame of measured){expect(frame.left,frame.header!).toBeGreaterThanOrEqual(8);expect(frame.right,frame.header!).toBeGreaterThanOrEqual(8);expect(frame.top,frame.header!).toBeGreaterThanOrEqual(3);expect(frame.bottom,frame.header!).toBeGreaterThan(0)}
 return measured;
}
test('physical frame gives fan outlet room and fits complete VAV header at transformed zooms',async({page},testInfo)=>{
 await page.setViewportSize({width:1920,height:1100});await page.goto('./#editor');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 const padding=await page.locator('.native-frame').evaluateAll(frames=>{
  const frame=frames.find(frame=>frame.querySelector('[aria-label="AirHandlingUnit AHU"]'))!;
  const bounds=frame.querySelector<SVGRectElement>('rect')!.getBBox();const fan=document.querySelector<SVGGElement>('.native-node[data-target="fan"]')!,port=fan.querySelector<SVGCircleElement>('[data-endpoint-port="air-out"] circle')!;
  const origin=fan.transform.baseVal.consolidate()!.matrix;return bounds.x+bounds.width-origin.e-port.cx.baseVal.value;
 });expect(padding).toBeGreaterThanOrEqual(48);
 for(const zoom of [45,100,180]){await page.getByRole('spinbutton',{name:'Zoom percent',exact:true}).fill(String(zoom));await page.getByRole('spinbutton',{name:'Zoom percent',exact:true}).press('Tab');await headersInsideFrames(page);await expect(page.locator('.native-canvas')).toHaveAttribute('data-route-error-count','0')}
 await page.getByRole('button',{name:'Fit model',exact:true}).click();await page.locator('.native-node[data-target="fan"]').click();await page.locator('.canvas-panel').screenshot({path:testInfo.outputPath('fan-clearance-full-headers.png')});
});
test('long unbroken physical-container names wrap inside the frame without clipping',async({page},testInfo)=>{
 const document=structuredClone(reference);document.equipment.find((item:any)=>item.id==='vav').name='VAVVeryLongUnbrokenDisplayNameForThePhysicalTerminalAssemblyWithItsFullClass';
 await page.addInitScript(value=>localStorage.setItem('ace-s223-project-v1',JSON.stringify(value)),document);
 await page.setViewportSize({width:1920,height:1100});await page.goto('./#editor');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 const headers=await headersInsideFrames(page);expect(headers.some(item=>item.header?.includes('VAVVeryLongUnbroken'))).toBe(true);
 await expect(page.locator('.native-frame-label tspan').filter({hasText:'SingleDuctTerminal'})).toBeVisible();
 await page.locator('.canvas-panel').screenshot({path:testInfo.outputPath('wrapped-container-name.png')});
});
