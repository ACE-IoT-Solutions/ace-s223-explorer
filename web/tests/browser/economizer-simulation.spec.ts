import {expect,test} from '@playwright/test';

test('economizer example selects explicit balanced flows, runs the native model and restores successful inputs',async({page})=>{
 await page.goto('./#editor/example/economizer-dual-path');
 await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue('Dual-path AHU with economizer relief');
 await expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 await page.getByRole('link',{name:'Generated',exact:true}).click();
 await expect(page.locator('.engine-banner')).toContainText('Generated views ready',{timeout:60000});
 const panel=page.locator('.simulation-panel');
 await panel.getByText('Advanced simulation request',{exact:true}).click();
 const request=JSON.parse(await panel.getByRole('textbox',{name:'Simulation request JSON',exact:true}).inputValue());
 expect(request.network).toMatchObject({boundaryFlowsKgS:{'outdoor-air-damper':.2,'relief-damper':-.2,'zone-air-space':0},splitWeights:{'return-recirculation':.8,'return-relief':.2},nodeThroughflowsKgS:{fan:1},defaultFlowKgS:null});
 const duration=panel.getByRole('spinbutton',{name:'Duration (s)',exact:true});await duration.fill('900');await duration.press('Tab');
 await panel.getByRole('button',{name:'Run simulation',exact:true}).click();
 await expect(panel.getByRole('status')).toHaveText('Simulation complete');
 await expect(panel.getByRole('heading',{name:'Trends from 61 reported samples',exact:true})).toBeVisible();
 await expect(panel.locator('.property-trace').first()).toBeVisible();
 await expect(panel.locator('.network-results')).not.toContainText('UNITLESS');
 await panel.getByText('Latest node temperatures and edge flows',{exact:true}).click();
 const flows=panel.getByRole('region',{name:'Node temperatures and connection flows',exact:true});
 for(const [id,value] of [['c1','0.200000'],['c2','1.000000'],['return-recirculation','0.800000'],['return-relief','0.200000']])await expect(flows.getByRole('row').filter({has:page.getByText(id,{exact:true})}).getByRole('cell').nth(1)).toHaveText(value);
 await panel.getByText('Named boundary exchanges',{exact:true}).click();
 await expect(panel.getByRole('region',{name:'Named boundary exchanges',exact:true}).getByRole('row').filter({has:page.getByText('air / relief-damper',{exact:true})}).getByRole('cell').nth(1)).toHaveText('0.000 / 180.000');
 await page.reload();await expect(page.locator('.engine-banner')).toContainText('Generated views ready',{timeout:60000});
 await expect(panel.getByRole('spinbutton',{name:'Duration (s)',exact:true})).toHaveValue('900');
 await panel.getByText('Advanced simulation request',{exact:true}).click();
 const restored=JSON.parse(await panel.getByRole('textbox',{name:'Simulation request JSON',exact:true}).inputValue());
 expect(restored.network).toEqual(request.network);expect(restored.durationSeconds).toBe(900);
});
