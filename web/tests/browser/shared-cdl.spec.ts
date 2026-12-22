import {test,expect} from '@playwright/test';

test('exported CXF uses the published viewer, selection, camera and local inspection worker',async({page},info)=>{
 test.setTimeout(180000);
 let documentLoads=0;page.on('load',()=>{documentLoads+=1;});
 const errors:string[]=[];page.on('pageerror',error=>errors.push(error.message));
 await page.goto('./#workspace/example/reference?layer=control');
 const exportDetails=page.locator('details').filter({has:page.locator('summary',{hasText:'Inspect exported CXF block diagram'})});
 await exportDetails.locator('summary').click({timeout:120000});
 const viewer=exportDetails.locator('.shared-cxf-diagram');
 await expect(viewer.locator(':scope > p[role=status]')).toHaveText('CDL diagram ready',{timeout:120000});
 await expect(viewer.locator('.cdl-node').first()).toBeVisible();
 await viewer.locator('.cdl-node').first().focus();await page.keyboard.press('Enter');
 await expect(viewer.locator('.cdl-instance-details')).toBeVisible();
 const canvas=viewer.locator('.cdl-canvas');const initial=await canvas.getAttribute('style');
 await viewer.getByRole('button',{name:'Zoom in',exact:true}).click();expect(await canvas.getAttribute('style')).not.toBe(initial);
 await viewer.getByRole('button',{name:'Fit',exact:true}).click();
 await viewer.screenshot({path:info.outputPath('exported-cxf.png')});
 await page.getByRole('combobox',{name:'Appearance'}).selectOption('light');
 await expect(viewer.locator('.cdl-node').first()).toBeVisible();
 const themed=await viewer.locator('.cdl-viewport').evaluate(element=>getComputedStyle(element).backgroundColor);expect(themed).not.toBe('rgb(23, 27, 36)');
 expect(errors).toEqual([]);expect(documentLoads).toBe(1);
});

test('generated source uses shared composite navigation and retains model Property and Function provenance',async({page},info)=>{
 test.setTimeout(180000);
 let documentLoads=0;page.on('load',()=>{documentLoads+=1;});
 const errors:string[]=[];page.on('pageerror',error=>errors.push(error.message));
 await page.goto('./#workspace/example/guideline36-two-zone?layer=control');
 const source=page.locator('.source-control-browser');
 await source.locator('summary').first().click({timeout:120000});
 const viewer=source.locator('.shared-cxf-diagram');
 await expect(viewer.locator(':scope > p[role=status]')).toHaveText('CDL diagram ready',{timeout:120000});
 const open=viewer.getByRole('button',{name:'Open composite ↗'}).first();await open.click();
 await expect(viewer.getByRole('button',{name:'Back',exact:true})).toBeVisible({timeout:120000});
 await expect(viewer.locator(':scope > p[role=status]')).toHaveText('CDL diagram ready',{timeout:120000});
 await viewer.getByRole('button',{name:'Back',exact:true}).click();
 await expect(viewer.locator(':scope > p[role=status]')).toHaveText('CDL diagram ready',{timeout:120000});
 const port=viewer.locator('.cdl-node .cdl-ports button').first();await port.click();
 await expect(viewer.locator('.cdl-instance-details')).toBeVisible();
 const bindings=source.locator('.source-model-bindings');await bindings.locator('summary').click();const point=bindings.locator('button[data-property-id]').first();const iri=await point.getAttribute('data-property-id');await point.click();await expect(page.locator('.native-source')).toHaveText(iri!,{timeout:120000});
 await viewer.screenshot({path:info.outputPath('generated-source.png')});
 expect(await source.textContent()).toContain('generated instance');
 expect(errors).toEqual([]);expect(documentLoads).toBe(1);
});
