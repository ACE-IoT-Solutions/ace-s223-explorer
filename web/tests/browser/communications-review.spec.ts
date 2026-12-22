import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import evidence from '../../src/data/layer-learning-evidence.json' with {type:'json'};

test('learning and workspace share native input counts and explain the running-model limits',async({page})=>{
 test.setTimeout(240000);
 await page.goto('./#learn/lesson-6');
 await expect(page.locator('.lesson-article')).toContainText('Opposite aggregate aliases');
 await expect(page.locator('.lesson-article')).not.toContainText('public commit');
 await page.goto('./#workspace/example/guideline36-two-zone?layer=hmi');
 for(const id of ['hmi','brick','analytics','simulation','control'] as const){
  await page.getByRole('tab',{name:id==='hmi'?'HMI':id[0]!.toUpperCase()+id.slice(1),exact:true}).click();
  const header=page.locator('.layers-pane .layer-header').first();
  await expect(header).toContainText(`Reads: ${evidence.layerCounts[id].reads} resources`,{timeout:120000});
  await expect(header).toContainText(`You add: ${evidence.layerCounts[id].designerInputs} required inputs`,{timeout:120000});
  if(id==='analytics'){
   await expect(page.getByRole('region',{name:'About the analytics checks'})).toContainText('NIST APAR');
   const conditions=page.locator('.guideline-ahu-analytics .conditions');
   await expect(conditions.locator('li').first()).toBeVisible({timeout:120000});
   await expect(conditions).not.toContainText('notApplicable');
   const result=await new AxeBuilder({page}).include('#layer-panel-analytics').withTags(['wcag2a','wcag2aa','wcag21aa']).analyze();expect(result.violations).toEqual([]);
  }
 }
});

test('two rapid committed edits produce one current unopened-layer summary',async({page})=>{
 test.setTimeout(180000);
 await page.addInitScript(()=>{
  Object.assign(window,{__summaryLabels:[]});const Base=window.Worker;
  window.Worker=class extends Base {
   registrations=new Map<number,string>();sources=new Map<string,string>();
   constructor(...args:ConstructorParameters<typeof Worker>){super(...args);this.addEventListener('message',event=>{const source=this.registrations.get(event.data.id);if(source&&event.data.value?.handle)this.sources.set(event.data.value.handle,source)})}
   postMessage(message:any,...rest:any[]){
    if(message.operation==='retain_dataset')this.registrations.set(message.id,message.args[0]);
    if(message.operation==='workspace_manifests'){
     const source=message.retainedDataset?this.sources.get(message.args[0])??'':message.args[0];
     (window as any).__summaryLabels.push(source.includes('Second training label')?'second':source.includes('First training label')?'first':'baseline');
    }
    super.postMessage(message,...rest as [any]);
   }
  };
 });
 await page.goto(`./#workspace/example/guideline36-two-zone?layer=hmi&select=${encodeURIComponent(evidence.propertyIri)}`);
 await expect(page.locator('.native-source')).toHaveText(evidence.propertyIri,{timeout:120000});
 await expect(page.locator('.lineage-panel')).not.toContainText('Not evaluated yet',{timeout:120000});
 const field=page.getByRole('complementary',{name:'Selection inspector'}).getByRole('textbox',{name:'Name',exact:true});
 const elapsed=await field.evaluate(element=>{const input=element as HTMLInputElement,start=performance.now();for(const value of ['First training label','Second training label']){input.value=value;input.dispatchEvent(new Event('change',{bubbles:true}))}return performance.now()-start});
 expect(elapsed).toBeLessThan(1500);
 await expect.poll(()=>page.evaluate(()=>JSON.parse(localStorage.getItem('ace-s223-project-v1')??'null')?.properties?.find((p:any)=>p.id==='supply-temp')?.name),{timeout:120000}).toBe('Second training label');
 for(const id of ['brick','simulation','control']){const badge=page.locator(`#layer-change-${id}`);await expect(badge).toContainText('Second training label',{timeout:120000});await expect(badge).toHaveCount(1)}
 await expect(page.locator('.edit-impact')).not.toContainText('First training label');
 const labels=await page.evaluate(()=>(window as any).__summaryLabels as string[]);expect(labels.filter(value=>value==='first')).toHaveLength(0);expect(labels.filter(value=>value==='second')).toHaveLength(1);
});

test('real SHACL findings name their source and focus a preserved model resource',async({page})=>{
 test.setTimeout(180000);
 const source='@prefix s223:<http://data.ashrae.org/standard223#>. @prefix rdfs:<http://www.w3.org/2000/01/rdf-schema#>. <urn:review:sensor> a s223:TemperatureSensor; rdfs:label "Training supply sensor"; s223:observes <urn:review:temperature> .';
 await page.addInitScript(source=>{localStorage.setItem('ace-s223-readonly-graph-v1',source);localStorage.setItem('ace-s223-readonly-dataset-v1',source)},source);
 await page.goto('./#workspace?layer=rdf');
 await page.getByRole('button',{name:'Check preserved model facts',exact:true}).click();
 const report=page.locator('#layer-panel-rdf').getByRole('region',{name:'Semantic validation report'});
 await expect(report).toContainText('Validation findings',{timeout:120000});
 await report.getByText('Report details',{exact:true}).click();
 const focus=report.getByRole('button',{name:'Focus Training supply sensor',exact:true}).first();
 await expect(focus).toBeVisible();await focus.click();
 await page.locator('.lineage-panel').getByText('Source identity',{exact:true}).click();
 await expect(page.locator('.lineage-panel code')).toHaveText('urn:review:sensor');
 await expect(report).toContainText('hasObservationLocation');
});
