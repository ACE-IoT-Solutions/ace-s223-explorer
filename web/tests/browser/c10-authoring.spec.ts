import { expect, test, type Page } from '@playwright/test';
import { existsSync, readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { readFile, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
const localPython=fileURLToPath(new URL('../../../.venv/bin/python',import.meta.url));
const oraclePython=process.env.S223_ORACLE_PYTHON??(existsSync(localPython)?localPython:'python3');
const fixture=(name:string)=>readFileSync(new URL(`../../../web/public/models/${name}`,import.meta.url),'utf8');
const ready=(page:Page)=>expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
async function document(page:Page){await page.getByRole('button',{name:'Project JSON',exact:true}).click();const value=JSON.parse(await page.getByRole('textbox',{name:'Project JSON',exact:true}).inputValue());await page.getByRole('button',{name:'Close dialog',exact:true}).click();return value;}
async function download(page:Page,name:string){const [file]=await Promise.all([page.waitForEvent('download'),page.getByRole('button',{name,exact:true}).click()]);return readFile((await file.path())!,'utf8');}
async function panel(page:Page,name:'Palette'|'Inspector'){const button=page.getByRole('button',{name,exact:true});if(await button.getAttribute('aria-expanded')!=='true')await button.click();}
async function add(page:Page,search:string,label:string){await panel(page,'Palette');await page.getByRole('searchbox',{name:'Search palette',exact:true}).fill(search);await page.locator('.native-palette-list button').filter({has:page.locator('strong').filter({hasText:new RegExp(`^${label}$`)})}).click();await ready(page);}
async function drag(page:Page,from:string,to:string){
 await page.locator('.native-canvas-svg').scrollIntoViewIfNeeded();
 const a=await page.locator(from).boundingBox(),b=await page.locator(to).boundingBox();expect(a).not.toBeNull();expect(b).not.toBeNull();
 for(const [box,selector] of [[a!,from],[b!,to]] as const)expect(await page.evaluate(({box,selector})=>{const target=document.querySelector(selector),hit=document.elementFromPoint(box.x+box.width/2,box.y+box.height/2);return !!target&&!!hit&&(target===hit||target.contains(hit))},{box,selector})).toBe(true);
 await page.mouse.move(a!.x+a!.width/2,a!.y+a!.height/2);await page.mouse.down();await page.mouse.move(b!.x+b!.width/2,b!.y+b!.height/2,{steps:12});await page.mouse.up();await ready(page);
}

test('C10 Brick lab creates one physical AHU with actual ventilation contents, mapped boundaries and both vocabulary exports',async({page})=>{
 await page.setViewportSize({width:1600,height:1100});await page.goto('./#editor');await ready(page);await page.getByRole('button',{name:'New project',exact:true}).click();await ready(page);
 await panel(page,'Palette');await page.getByRole('tab',{name:'Brick',exact:true}).click();await add(page,'Air handling','Air handling unit');
 await expect.poll(async()=>(await document(page)).equipment.length).toBe(6);
 const d=await document(page);expect(d.systems??[]).toHaveLength(0);
 const children=d.equipment.filter((item:{containedIn?:string})=>item.containedIn==='ahu');expect(children).toHaveLength(5);expect(d.connections).toHaveLength(4);
 const fan=children.find((item:{template:string})=>item.template==='fan');expect(fan.id).toBe('ahu-fan');
 expect(d.equipment.find((item:{id:string})=>item.id==='ahu').ports.map((port:{id:string})=>port.id).sort()).toEqual(['outdoor-air-in','return-air-in','supply-air-out']);
 for(const [owner,parent] of [['ahu-fan','supply-air-out'],['ahu-outdoor-damper','outdoor-air-in'],['ahu-return-damper','return-air-in']]){
  const port=parent==='supply-air-out'?'air-out':'air-in';const endpoint=page.locator(`.native-node[data-target="${owner}"] .native-port[data-endpoint-port="${port}"]`);
  await endpoint.focus();await endpoint.press('Enter');await ready(page);await panel(page,'Inspector');
  await expect(page.getByLabel('Maps to parent port',{exact:true})).toHaveValue(JSON.stringify({equipment:'ahu',port:parent}));
 }
 await page.getByRole('button',{name:'Compile model',exact:true}).click();const report=page.getByRole('region',{name:'Semantic validation report',exact:true});
 await expect(report.getByRole('heading',{name:'Validation findings',exact:true})).toBeVisible();
 for(const label of ['Evaluation complete','Profile applicable'])await expect(report.locator('.semantic-flags>div').filter({has:page.locator('dt').filter({hasText:new RegExp(`^${label}$`)})}).locator('dd')).toHaveText('Yes');
 await report.getByText('Report details',{exact:true}).click();await expect(report.locator('li')).toHaveCount(1);await expect(report.locator('li')).toContainText('Warning');await expect(report.locator('li')).toContainText('ObservableProperty');await expect(report.locator('li')).toContainText('ahu-point');
 const graph=await download(page,'Export S223 Turtle');expect(graph).toMatch(/s223:contains|standard223#contains/);expect(graph).toMatch(/s223:mapsTo|standard223#mapsTo/);expect(graph).toContain('entity:ahu-fan');
 await page.getByRole('button',{name:'Brick view',exact:true}).click();const diagram=page.locator('.brick-diagram-svg');await expect(diagram).toBeVisible();
 const ahu=diagram.locator('.brick-diagram-node[data-source$=":ahu"]'),visibleFan=diagram.locator('.brick-diagram-node[data-source$=":ahu-fan"]');
 await expect(ahu).toContainText('AHU');await expect(visibleFan).toHaveCount(0);
 const entityPrefix=`urn:pid:${d.project.id}:entity:`;await expect(ahu).toHaveAttribute('data-source',`${entityPrefix}ahu`);
 const header=await ahu.evaluate(node=>{const point=new DOMPoint(20,20).matrixTransform((node as SVGGraphicsElement).getScreenCTM()!);return{x:point.x,y:point.y}});await page.mouse.click(header.x,header.y);
 await page.getByRole('button',{name:'Expand selected',exact:true}).click();await expect(visibleFan).toHaveAttribute('data-source',`${entityPrefix}ahu-fan`);await expect(diagram.locator('.brick-diagram-frame[data-source$=":ahu"]')).toBeVisible();
 await page.getByRole('button',{name:'Collapse all',exact:true}).click();await expect(visibleFan).toHaveCount(0);await expect(ahu).toBeVisible();
 const brick=await download(page,'Export Brick Turtle');expect(brick).toContain('Brick#AHU');expect(brick).toContain('Brick#hasPart');expect(brick).toContain('entity:ahu-fan');
 await page.screenshot({path:fileURLToPath(new URL('../../../verification/c10-brick-lab.png',import.meta.url)),fullPage:true});
});

test('C10 control lab wires Constant to two Add inputs and reads the real Function/shared-property and composite exports',async({page})=>{
 await page.goto('./#editor/example/reference');await expect(page.getByRole('region',{name:'Model examples',exact:true}).getByRole('status')).toHaveText('Reference example loaded');await ready(page);
 await panel(page,'Inspector');await page.locator('.model-records').getByRole('button',{name:'AHU AirHandlingUnit',exact:true}).click();await panel(page,'Palette');await page.getByRole('tab',{name:'controls',exact:true}).click();
 await add(page,'Reals.Sources.Constant','Constant');const c=(await document(page)).functionBlocks.find((item:{classIri:string})=>item.classIri.endsWith('Reals.Sources.Constant'));
 await page.locator('.control-parameters').getByRole('spinbutton',{name:'k real',exact:true}).fill('3.5');
 await expect.poll(async()=>(await document(page)).functionBlocks.find((item:{id:string})=>item.id===c.id).parameters.k).toEqual({type:'real',value:3.5});
 await panel(page,'Inspector');await page.locator('.model-records').getByRole('button',{name:'AHU AirHandlingUnit',exact:true}).click();await ready(page);await add(page,'CDL.Reals.Add','Add');const a=(await document(page)).functionBlocks.find((item:{classIri:string})=>item.classIri.endsWith('CDL.Reals.Add'));
 for(const input of ['u1','u2'])await drag(page,`[data-control-function="${c.id}"][data-control-port="y"] rect`,`[data-control-function="${a.id}"][data-control-port="${input}"] rect`);
 await expect(page.locator('.control-wire')).toHaveCount(2);const wired=await document(page);expect(new Set(wired.functionWires.map((wire:{property:string})=>wire.property)).size).toBe(1);
 await page.getByRole('button',{name:'Update CDL composite',exact:true}).click();const composite=page.getByRole('region',{name:'Generated control composite',exact:true});await expect(composite).toContainText('Generated views ready');await expect(composite).toContainText('connect(');
 await page.getByRole('button',{name:'Compile model',exact:true}).click();const turtle=await download(page,'Export S223 Turtle');for(const term of ['s223:Function','s223:hasInput','s223:hasOutput',c.id,a.id])expect(turtle).toContain(term);
 await composite.getByRole('combobox',{name:'Source format',exact:true}).selectOption('CXF JSON-LD');const cxf=await download(page,'Download CXF JSON-LD');expect(cxf).toContain('Reals.Sources.Constant');expect(cxf).toContain('Reals.Add');
 await page.screenshot({path:fileURLToPath(new URL('../../../verification/c10-controls-lab.png',import.meta.url)),fullPage:true});
});

test('C10 APAR lab traces graph bindings then distinguishes a healthy, persistent synthetic fault and missing evidence',async({page})=>{
 await page.goto('./#editor/example/apar-instrumented-ahu');await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue('Instrumented heating/cooling AHU with graph-bound APAR');await ready(page);
 await page.getByRole('link',{name:'Generated',exact:true}).click();await expect(page.locator('.engine-banner')).toContainText('Generated views ready',{timeout:60000});
 const panel=page.getByRole('article',{name:'AHU performance assessment',exact:true});await panel.getByText('Model bindings and prerequisites',{exact:true}).click();
 const manifest=JSON.parse(readFileSync(new URL('../../../verification/fourth-pass/c10-apar-fixtures.json',import.meta.url),'utf8'));
 const current=JSON.parse(readFileSync(new URL('../../../examples/apar-instrumented-ahu.json',import.meta.url),'utf8'));
 expect(manifest.instance.handlerId).toBe(`urn:pid:${current.project.id}:entity:ahu`);
 for(const property of Object.values(manifest.instance.bindings))await expect(panel.locator('dl')).toContainText(String(property));
 await panel.getByText('Browse the 28 published rules',{exact:true}).click();await expect(panel.locator('.apar-library>li[value="27"]')).toContainText('max');
 await panel.getByText('APAR evaluation parameters',{exact:true}).click();await panel.getByLabel('APAR parameters JSON',{exact:true}).fill(fixture('apar-lab-parameters.json'));
 for(const [name,state,reason] of [['healthy','healthy','Applicable expression is false'],['mixed-air-high','fault','condition persisted 180s; requires 120s'],['missing','unknown','No aligned finite observations']]){
  await panel.getByLabel('APAR point series JSON',{exact:true}).fill(fixture(`apar-lab-${name}.json`));await panel.getByRole('button',{name:'Evaluate APAR',exact:true}).click();await expect(panel.getByRole('status')).toHaveText('APAR evaluation complete');
  const result=panel.locator('.apar-results>li[value="27"]');await expect(result.locator('.ace-badge').last()).toHaveText(state);await expect(result).toContainText(reason);
 }
 await page.screenshot({path:fileURLToPath(new URL('../../../verification/c10-apar-lab.png',import.meta.url)),fullPage:true});
});

test('C10 published lab recovers editable pinned A-2 resources while preserving exact original identifiers',async({page})=>{
 await page.goto('./#editor');await page.getByRole('button',{name:'Load published VAV RDF',exact:true}).click();await expect(page.getByRole('region',{name:'Model examples',exact:true}).getByRole('status')).toHaveText('Published RDF imported');await ready(page);
 await expect(page.getByRole('region',{name:'Preserved RDF graph',exact:true})).toHaveCount(0);await expect(page.locator('.native-node').first()).toBeVisible();
 const source=fixture('published-open223-vav.ttl'),originalIri='http://data.ashrae.org/standard223/1.0/data/guideline36-2021-A-2#VAVWithReheat';
 const model=await document(page);expect(model.rdfSource).toBeTruthy();expect(model.rdfSource.dataset).toContain(originalIri);
 expect(Object.values(model.rdfSource.resources)).toContain(originalIri);
 await page.getByRole('button',{name:'Compile model',exact:true}).click();await expect(page.getByRole('button',{name:'Export editable dataset (.trig)',exact:true})).toBeEnabled({timeout:60000});
 const saved=await download(page,'Export editable dataset (.trig)');expect(saved).toContain(originalIri);
 const originalIris=[...new Set([...source.matchAll(/\bmysystem:([A-Za-z][\w-]*)/g)].map(match=>`http://data.ashrae.org/standard223/1.0/data/guideline36-2021-A-2#${match[1]}`))];expect(originalIris.length).toBeGreaterThan(10);
 const identity=JSON.parse(execFileSync(oraclePython,['-c',`import json,sys
from rdflib import Dataset,Graph,URIRef,BNode
source,saved=json.load(sys.stdin)
original=Graph().parse(data=source,format='turtle')
dataset=Dataset().parse(data=saved,format='trig'); graph=dataset.default_context
terms={str(t) for triple in graph for t in triple if isinstance(t,URIRef)}
subjects={str(s) for s in graph.subjects() if isinstance(s,URIRef)}
named=lambda g:{tuple(t.n3() for t in triple) for triple in g if not any(isinstance(t,BNode) for t in triple)}
print(json.dumps({'terms':sorted(terms),'subjects':sorted(subjects),'originalSubjects':sorted({str(s) for s in original.subjects() if isinstance(s,URIRef)}),'missingNamedAssertions':sorted(named(original)-named(graph))}))`],{input:JSON.stringify([source,saved]),encoding:'utf8'}));
 expect(identity.missingNamedAssertions).toEqual([]);
 for(const iri of identity.originalSubjects)expect(identity.subjects,`original semantic subject ${iri}`).toContain(iri);
 for(const iri of originalIris)expect(identity.terms,`original semantic term ${iri}`).toContain(iri);
 for(const [key,iri] of Object.entries(model.rdfSource.resources) as [string,string][]){
  if(iri.startsWith('http://data.ashrae.org/standard223/1.0/data/guideline36-2021-A-2#')){
   expect(identity.terms,`original mapped resource ${key}`).toContain(iri);
   if(key!==iri)expect(identity.terms,`no rebased semantic identity for ${key}`).not.toContain(key);
  }
 }
 await writeFile(fileURLToPath(new URL('../../../verification/c10-published-export.trig',import.meta.url)),saved);
 await page.getByRole('link',{name:'Generated',exact:true}).click();await expect(page.locator('.engine-banner')).toContainText('Generated views ready',{timeout:60000});
 await expect(page.getByText('Imported graph is read-only',{exact:true})).toHaveCount(0);await page.getByRole('button',{name:'Engineering P&ID',exact:true}).click();
 await expect(page.locator('.generated-svg').locator(`[id="${originalIri}"]`)).toBeVisible();await expect(page.locator('.turtle-panel')).toContainText('VAVWithReheat');
 const svg=await download(page,'Download SVG');expect(svg).toContain(originalIri);
});

test('C10 plant examples load through authored routes with taught space, property and equipment context',async({page})=>{
 for(const id of ['hot-water-plant','chilled-water-plant','economizer-dual-path']){
  const model=JSON.parse(readFileSync(new URL(`../../../examples/${id}.json`,import.meta.url),'utf8'));await page.goto(`./#editor/example/${id}`);
  await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue(model.project.name);await ready(page);const actual=await document(page);
  expect(actual.equipment.map((item:{id:string})=>item.id).sort()).toEqual(model.equipment.map((item:{id:string})=>item.id).sort());
  await page.getByRole('button',{name:'Compile model',exact:true}).click();await expect(page.getByRole('heading',{name:'Conforms to checked shapes',exact:true})).toBeVisible({timeout:60000});
 }
});

test('C10 learner cards expose actual packaged evidence and working model links on a narrow screen',async({page})=>{
 await page.setViewportSize({width:390,height:844});await page.goto('./#learn');await expect(page.locator('.lab-card')).toHaveCount(10);
 const apar=page.locator('.lab-card').filter({has:page.getByRole('heading',{name:'Inject synthetic APAR evidence and trace a fault',exact:true})});
 const parameters=apar.getByRole('link',{name:'Open tutorial parameters JSON',exact:true});expect(new URL((await parameters.getAttribute('href'))!,page.url()).pathname).toBe('/models/apar-lab-parameters.json');
 const response=await page.request.get((await parameters.getAttribute('href'))!);expect(response.ok()).toBe(true);expect(await response.json()).toHaveProperty('ruleDelaySeconds',120);
 await expect.poll(()=>page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
 await apar.getByRole('link',{name:'Load instrumented AHU',exact:true}).click();await expect(page.getByRole('textbox',{name:'Project name',exact:true})).toHaveValue('Instrumented heating/cooling AHU with graph-bound APAR');
});
