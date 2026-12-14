import {expect,test} from '@playwright/test';

test('native Brick diagram collapses actual containers, exposes Points and expands exact members',async({page})=>{
 await page.goto('./#editor');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 await page.getByRole('button',{name:'Brick view',exact:true}).click();
 const svg=page.locator('.brick-diagram-svg');await expect(svg).toBeVisible();
 await expect(page.getByText('Brick diagram ready',{exact:true})).toBeVisible();
 const ahu=svg.locator('.brick-diagram-node[data-source="urn:pid:reference-vav:entity:ahu"]');
 await expect(ahu).toBeVisible();await expect(ahu.locator('.brick-point-row')).toHaveCount(3);await expect(svg.locator('.brick-diagram-node[data-source$=":fan"]')).toHaveCount(0);
 await expect(svg.locator('.brick-diagram-node[data-source$=":vav"]')).toBeVisible();
 await expect(svg.locator('.brick-diagram-node[data-source$=":zone-1"]')).toBeVisible();
 await expect(svg.locator('.brick-diagram-node[data-source="urn:pid:reference-vav:entity:zone-air-space"]')).toContainText('Zone');
 await expect(svg.locator('.brick-diagram-feed[data-from="urn:pid:reference-vav:entity:vav"][data-to="urn:pid:reference-vav:entity:zone-air-space"]')).toHaveCount(1);
 await expect(svg.locator('.brick-point-row').first()).toBeVisible();
 const feeds=svg.locator('.brick-diagram-feed');expect(await feeds.count()).toBeGreaterThan(1);
 expect(await feeds.locator('polyline:not(.feed-hit)').evaluateAll(lines=>lines.every(line=>{const p=(line.getAttribute('points')??'').split(' ').map(pair=>pair.split(',').map(Number));return p.length>=2&&p.every((point,i)=>!i||Math.abs(point[0]-p[i-1][0])<.01||Math.abs(point[1]-p[i-1][1])<.01)}))).toBe(true);
 const header=await ahu.evaluate(node=>{const p=new DOMPoint(20,20).matrixTransform((node as SVGGraphicsElement).getScreenCTM()!);return{x:p.x,y:p.y}});await page.mouse.click(header.x,header.y);await page.getByRole('button',{name:'Expand selected',exact:true}).click();
 await expect(svg.locator('.brick-diagram-frame[data-source="urn:pid:reference-vav:entity:ahu"]')).toBeVisible();
 await expect(ahu).toHaveCount(0);
 await expect(svg.locator('.brick-diagram-frame[data-source="urn:pid:reference-vav:entity:ahu"] .brick-point-row')).toHaveCount(2);
 await expect(svg.locator('.brick-diagram-node[data-source$=":fan"]')).toBeVisible();
 const frame=(await svg.locator('.brick-diagram-frame[data-source="urn:pid:reference-vav:entity:ahu"]>rect').boundingBox())!;
 for(const id of ['vav','chw-pump','zone-air-space']){const box=(await svg.locator(`.brick-diagram-node[data-source="urn:pid:reference-vav:entity:${id}"]>rect`).boundingBox())!;expect(box.x>=frame.x+frame.width||box.x+box.width<=frame.x||box.y>=frame.y+frame.height||box.y+box.height<=frame.y,id).toBe(true)}
 await expect(page.getByRole('button',{name:'Brick view',exact:true})).toHaveAttribute('aria-pressed','true');
 const metrics=await svg.locator('.brick-diagram-node').evaluateAll(nodes=>nodes.flatMap(node=>{const width=Number(node.querySelector(':scope >rect')!.getAttribute('width'));return [...node.querySelectorAll('text')].map(text=>{const box=(text as SVGGraphicsElement).getBBox();return{label:text.textContent,padding:width-box.x-box.width}})}));
 expect(metrics.every(item=>item.padding>=8)).toBe(true);
 await page.screenshot({path:'../verification/b-protocol5-brick-expanded.png',fullPage:true});
 await page.getByRole('button',{name:'Collapse all',exact:true}).click();await expect(svg.locator('.brick-diagram-node[data-source$=":fan"]')).toHaveCount(0);
 await page.getByRole('button',{name:'Edit composition',exact:true}).first().click();await expect(page.locator('.native-canvas')).toBeVisible();await expect(page.locator('.native-brick-overlay').first()).toBeVisible();
});


test('Brick node labels fit actual rendered bounds for long wide-character names',async({page})=>{
 await page.goto('./#editor');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 await page.locator('.model-records').getByRole('button',{name:'AHU AirHandlingUnit',exact:true}).click();
 const name='WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW';
 const field=page.getByRole('complementary',{name:'Selection inspector'}).getByRole('textbox',{name:'Name',exact:true});await field.fill(name);await field.press('Tab');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 await page.getByRole('button',{name:'Brick view',exact:true}).click();const svg=page.locator('.brick-diagram-svg');const node=svg.locator('.brick-diagram-node[data-source="urn:pid:reference-vav:entity:ahu"]');await expect(node.locator('.brick-name')).toHaveText(name);
 const padding=await node.evaluate(node=>{const width=Number(node.querySelector(':scope >rect')!.getAttribute('width'));const text=node.querySelector<SVGGraphicsElement>('.brick-name')!.getBBox();return width-text.x-text.width});expect(padding).toBeGreaterThanOrEqual(8);
 await page.getByRole('button',{name:'Native size',exact:true}).click();await expect(svg).toBeVisible();expect(await node.locator('.brick-name').evaluate(text=>text.getBoundingClientRect().height)).toBeGreaterThanOrEqual(12);
});
