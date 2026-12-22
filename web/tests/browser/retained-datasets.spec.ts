import {test,expect} from '@playwright/test';

test('native graph consumers reuse worker-owned datasets and preserve source selection',async({page})=>{
 test.setTimeout(240000);const errors:string[]=[];page.on('pageerror',error=>errors.push(error.message));
 await page.addInitScript(()=>{
  const Base=window.Worker;let workerId=0;Object.assign(window,{__retainedJobs:[]});
  window.Worker=class extends Base{
   channel=++workerId;requests=new Map<number,any>();
   constructor(...args:ConstructorParameters<typeof Worker>){super(...args);this.addEventListener('message',event=>{const job=this.requests.get(event.data.id);if(job&&!('progress'in event.data)){job.done=true;job.error=event.data.error??null;job.handle=event.data.value?.handle??null}})}
   postMessage(message:any,...rest:any[]){
    const job={channel:this.channel,operation:message.operation,args:message.args,retained:message.retainedDataset??false,done:false,error:null};
    this.requests.set(message.id,job);(window as any).__retainedJobs.push(job);super.postMessage(message,...rest as [any]);
   }
  };
 });
 await page.goto('./#workspace/example/guideline36-two-zone?layer=hmi');
 await expect(page.locator('.layers-pane .layer-header').first()).toContainText('Reads: 139 resources',{timeout:120000});
 await page.getByRole('tab',{name:'Control',exact:true}).click();
 const source=page.locator('.source-control-browser');await source.locator('summary').first().click({timeout:120000});
 await expect(source.locator('.shared-cxf-diagram > p[role=status]')).toHaveText('CDL diagram ready',{timeout:120000});
 const bindings=source.locator('.source-model-bindings');await bindings.locator('summary').click();
 const point=bindings.locator('button[data-property-id]').first(),iri=await point.getAttribute('data-property-id');await point.click();
 await expect(page.locator('.native-source')).toHaveText(iri!,{timeout:120000});
 await page.getByRole('tab',{name:'Brick',exact:true}).click();
 await expect(page.locator('.layers-pane .layer-header').first()).toContainText('Reads: 276 resources',{timeout:120000});
 await expect.poll(()=>page.evaluate(()=>(window as any).__retainedJobs.filter((j:any)=>j.operation==='generate_workspace_layer'&&j.done).length),{timeout:120000}).toBeGreaterThanOrEqual(3);
 const jobs=await page.evaluate(()=>(window as any).__retainedJobs as {channel:number;operation:string;args:string[];retained:boolean;done:boolean;error:string|null;handle:string|null}[]);
 const graphJobs=jobs.filter(j=>['generate_workspace_layer','workspace_manifests','inspect_guideline36','simulate_from_graph'].includes(j.operation));
 expect(graphJobs.length).toBeGreaterThanOrEqual(4);
 for(const job of graphJobs){expect(job.retained,job.operation).toBe(true);expect(job.args[0]).toMatch(/^[a-zA-Z0-9-]+:[1-9][0-9]*$/);expect(job.args[0]!.length).toBeLessThan(100);expect(job.error).toBeNull()}
 const registrations=jobs.filter(j=>j.operation==='retain_dataset');expect(registrations.length).toBeGreaterThan(0);
 for(const channel of new Set(registrations.map(j=>j.channel))){
  const live=new Map<string,string>();
  for(const job of jobs.filter(j=>j.channel===channel)){
   if(job.operation==='release_dataset')live.delete(job.args[0]!);
   if(job.operation==='retain_dataset'&&job.handle){expect([...live.values()]).not.toContain(job.args[0]);live.set(job.handle,job.args[0]!);expect(live.size).toBeLessThanOrEqual(3)}
  }
 }
 expect(errors).toEqual([]);
});
