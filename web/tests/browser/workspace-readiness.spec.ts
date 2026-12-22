import {test,expect} from '@playwright/test';

async function holdNativeReply(page:import('@playwright/test').Page,operation:string){
 await page.addInitScript(kind=>{
  const Base=window.Worker,held:{worker:Worker;data:unknown}[]=[],datasets=new Map<string,number>();
  window.__readinessJobs=[];window.__heldNativeCount=0;let hold=kind;
  window.__holdNativeOperation=(operation:string)=>{hold=operation};
  window.__releaseNativeReply=()=>{hold='';for(const item of held.splice(0))item.worker.dispatchEvent(new MessageEvent('message',{data:item.data}));window.__heldNativeCount=0};
  window.Worker=class extends Base{
   requests=new Map<number,string>();
   constructor(...args){super(...args);this.addEventListener('message',event=>{if(this.requests.get(event.data.id)===hold&&!('progress'in event.data)){event.stopImmediatePropagation();held.push({worker:this,data:event.data});window.__heldNativeCount=held.length}})}
   postMessage(message,...args){if(message.operation){this.requests.set(message.id,message.operation);const source=message.args?.[0]??'';if(!datasets.has(source))datasets.set(source,datasets.size);window.__readinessJobs.push({operation:message.operation,source:datasets.get(source)})}return super.postMessage(message,...args)}
  };
 },operation);
}

test('workspace reports the running physical stage until its actual result arrives',async({page})=>{
 test.setTimeout(180000);
 await holdNativeReply(page,'simulate_from_graph');
 await page.goto('./#workspace/example/guideline36-two-zone?layer=hmi');
 await expect.poll(()=>page.evaluate(()=>window.__heldNativeCount),{timeout:120000}).toBeGreaterThan(0);
 await expect(page.locator('.workspace-status')).toContainText('Running physical simulation');
 await expect(page.locator('.workspace-status')).not.toContainText(/ready|complete/i);
 await expect(page.locator('.graphics-panel .generated-svg svg')).toBeVisible();
 await page.evaluate(()=>window.__releaseNativeReply());
 await expect(page.locator('.workspace-status')).toContainText('simulation complete',{timeout:120000});
 await page.evaluate(()=>window.__holdNativeOperation('render_operator'));
 await page.locator('.sample-clock>summary').click();
 const clock=page.getByRole('spinbutton',{name:'Current sample-clock time (seconds)',exact:true});
 await clock.fill('14400');await clock.press('Tab');
 await expect.poll(()=>page.evaluate(()=>window.__heldNativeCount),{timeout:120000}).toBeGreaterThan(0);
 await expect(page.locator('.workspace-status')).toContainText('Updating HMI display');
 await expect(page.locator('.workspace-status')).not.toContainText(/ready|complete/i);
 await page.evaluate(()=>window.__releaseNativeReply());
 await expect(page.locator('.workspace-status')).toContainText('simulation complete',{timeout:120000});
 await page.getByRole('tab',{name:'Simulation',exact:true}).click();
 await expect(page.getByRole('button',{name:'Reset',exact:true})).toBeVisible({timeout:120000});
 await page.getByRole('button',{name:'Reset',exact:true}).click();
 await expect(page.locator('.workspace-status')).toContainText('No simulation run',{timeout:120000});
 await expect(page.locator('.workspace-status')).not.toContainText(/ready|complete/i);
});

test('control recognition remains pending and inspects each exact dataset once',async({page})=>{
 test.setTimeout(180000);
 await holdNativeReply(page,'inspect_guideline36');
 await page.goto('./#workspace/example/guideline36-two-zone?layer=control');
 await expect.poll(()=>page.evaluate(()=>window.__heldNativeCount),{timeout:120000}).toBeGreaterThan(0);
 await expect(page.locator('.workspace-status')).toContainText('Preparing control configuration');
 await expect(page.locator('.workspace-status')).not.toContainText(/ready|complete/i);
 await page.evaluate(()=>window.__releaseNativeReply());
 await expect(page.getByRole('article',{name:'Equipment-generated control'})).toContainText('Equipment configurations read from the model',{timeout:120000});
 await expect(page.locator('.workspace-status')).toContainText('simulation complete',{timeout:120000});
 const counts=await page.evaluate(()=>{const counts:Record<number,number>={};for(const job of window.__readinessJobs.filter(job=>job.operation==='inspect_guideline36'))counts[job.source]=(counts[job.source]??0)+1;return Object.values(counts)});
 expect(counts.length).toBeGreaterThan(0);expect(counts.every(count=>count===1)).toBe(true);
});
