import {expect,test} from '@playwright/test';
import {assertNativeAttachments} from './native-geometry';

test('native inspector offers authoritative port vocabulary and exact property observation location',async({page})=>{
 await page.goto('./#editor');
 await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 await assertNativeAttachments(page);
 await page.locator('.native-port[data-endpoint-equipment="coil"][data-endpoint-port="water-in"]').click();
 const inspector=page.getByRole('complementary',{name:'Selection inspector'});
 await expect(inspector.getByRole('combobox',{name:'Medium',exact:true})).toBeVisible();
 const media=await inspector.getByRole('combobox',{name:'Medium',exact:true}).locator('option').evaluateAll(options=>options.map(option=>(option as HTMLOptionElement).value));
 expect(media).toEqual(expect.arrayContaining(['air','water','chilled-water','hot-water','mix-fluid','electricity']));expect(media).not.toContain('control');
 await expect(inspector.getByRole('combobox',{name:'Direction',exact:true})).toBeVisible();
 await expect(inspector.getByRole('combobox',{name:'Semantic role',exact:true})).toBeVisible();
 await page.locator('.model-records').getByRole('button',{name:'Supply air temperature Property',exact:true}).click();
 await expect(inspector.getByRole('combobox',{name:'Quantity kind',exact:true})).toBeVisible();
 await expect(inspector.getByRole('combobox',{name:'Unit',exact:true})).toBeVisible();
 await expect(inspector.getByRole('combobox',{name:'Owner',exact:true})).toHaveValue('ahu:supply-air-out');
 await page.locator('.model-records').getByRole('button',{name:'sat-sensor Sensor observation',exact:true}).click();
 await expect(inspector.getByRole('combobox',{name:'Measurement location',exact:true})).toHaveValue('ahu:supply-air-out');
 await expect(inspector.getByRole('combobox',{name:'Reference location',exact:true})).toBeVisible();
});

test('Brick source navigation retains the active projection mode',async({page})=>{
 await page.goto('./#editor');await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 const tab=page.getByRole('button',{name:'Brick view',exact:true});await tab.click();
 const source=page.locator('.brick-artifact-list .brick-source').first();await expect(source).toBeVisible();await source.click();
 await expect(tab).toHaveAttribute('aria-pressed','true');await expect(page.locator('.brick-diagram-svg')).toBeVisible();
 await expect(page.getByRole('complementary',{name:'Selection inspector'}).locator('h2')).not.toHaveText('Select a model element');
 const download=page.waitForEvent('download');await page.getByRole('button',{name:'Export Brick Turtle',exact:true}).click();
 const exported=await download;expect(exported.suggestedFilename()).toBe('reference-vav-brick.ttl');
 const stream=await exported.createReadStream();const chunks:Buffer[]=[];for await(const chunk of stream!)chunks.push(chunk);const turtle=Buffer.concat(chunks).toString('utf8');
 expect(turtle).toContain('https://brickschema.org/schema/Brick#');expect(turtle).toContain('<urn:pid:reference-vav:entity:ahu> a <https://brickschema.org/schema/Brick#AHU>');

});

test('native setpoint, semantic role and explicit boundary fields persist exact edits and undo',async({page})=>{
 const ready=()=>expect(page.locator('.native-editor-status')).toHaveText('Editor ready');const document=async()=>{await page.getByRole('button',{name:'Project JSON',exact:true}).click();const model=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());await page.getByRole('button',{name:'Close dialog',exact:true}).click();return model};
 await page.goto('./#editor');await ready();const before=await document(),inspector=page.getByRole('complementary',{name:'Selection inspector'});
 await page.locator('.model-records').getByRole('button',{name:'Supply air temperature Property',exact:true}).click();const setpoint=inspector.getByRole('combobox',{name:'Setpoint',exact:true});await expect(setpoint).toHaveValue('supply-temp-setpoint');await setpoint.selectOption('');await ready();expect((await document()).properties.find((p:{id:string})=>p.id==='supply-temp').setpoint).toBeFalsy();await page.getByRole('button',{name:'Undo',exact:true}).click();await ready();expect(await document()).toEqual(before);
 const intake=page.locator('.native-frame[data-target="ahu"] .native-frame-port[data-endpoint-port="outdoor-air-in"]');await intake.focus();await intake.press('Enter');await ready();const role=inspector.getByRole('combobox',{name:'Semantic role',exact:true});await expect(role).toHaveValue('Role-OutdoorAirIntake');await role.selectOption('');await ready();expect((await document()).equipment.find((e:{id:string})=>e.id==='ahu').ports.find((p:{id:string})=>p.id==='outdoor-air-in').semanticRole).toBeFalsy();await page.getByRole('button',{name:'Undo',exact:true}).click();await ready();expect(await document()).toEqual(before);
 const boundary=inspector.getByRole('combobox',{name:'System boundary',exact:true});await expect(boundary).toHaveValue('true');await boundary.selectOption('false');await ready();expect((await document()).equipment.find((e:{id:string})=>e.id==='ahu').ports.find((p:{id:string})=>p.id==='outdoor-air-in').isBoundary).toBe(false);await page.getByRole('button',{name:'Undo',exact:true}).click();await ready();expect(await document()).toEqual(before);await page.getByRole('button',{name:'Compile model',exact:true}).click();await expect(page.getByRole('heading',{name:'Conforms to checked shapes',exact:true})).toBeVisible();
});
