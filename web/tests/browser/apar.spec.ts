import {expect,test} from '@playwright/test';

test('APAR library and evaluator show native applicability separately from missing evidence',async({page})=>{
 await page.goto('./#generated');
 const panel=page.getByRole('article',{name:'AHU performance assessment',exact:true});
 await expect(panel).toBeVisible({timeout:60000});
 await expect(panel.getByText('NIST TN1924 Table 2 · 28 rules',{exact:true})).toBeVisible();
 await panel.getByText('Browse the 28 published rules',{exact:true}).click();
 await expect(panel.locator('.apar-library>li')).toHaveCount(28);
 await panel.getByLabel('APAR point series JSON',{exact:true}).fill('[]');
 await panel.getByRole('button',{name:'Evaluate APAR',exact:true}).click();
 await expect(panel.getByRole('status')).toHaveText('APAR evaluation complete',{timeout:60000});
 await expect(panel.locator('.apar-results>li')).toHaveCount(28);
 await expect(panel.locator('.apar-results>li.fault')).toHaveCount(0);
 await expect(panel.locator('.apar-results>li')).toContainText(['Rule 1','Rule 2','Rule 3']);
 expect(await panel.locator('.apar-results>li').filter({hasText:/Not applicable|Applicability unknown/}).count()).toBeGreaterThan(0);
 await expect(panel.getByText('These examples are not the APAR library.',{exact:true})).not.toBeVisible();
});
