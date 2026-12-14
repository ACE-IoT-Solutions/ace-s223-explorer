import { expect, test, type Page } from '@playwright/test';
import { existsSync, readFileSync } from 'node:fs';
import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
const referenceRequest = JSON.parse(readFileSync(new URL('../../../examples/simulation-request.json', import.meta.url), 'utf8'));
const expectedSamples = Math.floor(referenceRequest.durationSeconds / referenceRequest.timestepSeconds) + 1;
const branchedRequest=JSON.parse(readFileSync(new URL('../../../examples/branched-air-water-plant-request.json',import.meta.url),'utf8'));
const expectedBranchedSamples=Math.floor(branchedRequest.durationSeconds/branchedRequest.timestepSeconds)+1;
import { readFile, writeFile } from 'node:fs/promises';
import {assertNativeAttachments} from './native-geometry';

async function loadReference(page: Page) {
  await page.goto('#editor');
  await expect(page.getByRole('button', { name: 'Load reference', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Load reference', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Project name', exact: true })).toHaveValue('Single duct VAV with chilled water');
}

async function generated(page: Page) {
  await page.getByRole('link',{name:'Generated',exact:true}).click();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
}

test('lab: recover the supported model and preserve an arbitrary imported graph', async ({ page }) => {
  await loadReference(page);
  await page.getByRole('button', { name: 'View output', exact: true }).click();
  const preview = await page.locator('.output-modal').innerText();
  expect(preview).toContain('supply-temp');
  expect(preview).toContain('http://data.ashrae.org/standard223#connectedTo');
  await page.getByRole('button', { name: 'Close dialog', exact: true }).click();
  const [editable] = await Promise.all([page.waitForEvent('download'),page.getByRole('button',{name:'Export editable dataset (.trig)',exact:true}).click()]);
  const model=await readFile((await editable.path())!,'utf8');expect(model).toContain('sourceProject');
  await page.getByRole('button', { name: 'New project', exact: true }).click();
  await page.getByRole('button', { name: 'Import RDF', exact: true }).click();
  await page.getByRole('textbox', { name: 'Turtle or TriG source', exact: true }).fill(model);
  await page.getByRole('button', { name: 'Import source', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Project name', exact: true })).toHaveValue('Single duct VAV with chilled water');
  await expect(page.getByRole('region', { name: 'Preserved RDF graph' })).toHaveCount(0);
  await expect(page.getByRole('heading', { name: 'Conforms to checked shapes', exact: true })).toBeVisible();

  const opaque = '<urn:lab:source> <urn:lab:note> "preserve the unrecognized statement" .';
  await page.getByRole('button', { name: 'Import RDF', exact: true }).click();
  await page.getByRole('textbox', { name: 'Turtle or TriG source', exact: true }).fill(opaque);
  await page.getByRole('button', { name: 'Import source', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Preserved RDF dataset', exact: true })).toHaveValue(/preserve the unrecognized statement/);
  await expect(page.getByRole('button', { name: 'Compile model', exact: true })).toBeDisabled();
  await page.getByRole('button', { name: 'Validate RDF', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'No supported S223 model found', exact: true })).toBeVisible();
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'Download S223 Turtle', exact: true }).click()]);
  expect(await readFile((await download.path())!, 'utf8')).toContain('preserve the unrecognized statement');
  await page.reload();
  await expect(page.getByRole('textbox', { name: 'Preserved RDF dataset', exact: true })).toHaveValue(/preserve the unrecognized statement/);
  await page.getByRole('button', { name: 'Return to editor', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Compile model', exact: true })).toBeEnabled();
});

test('lab: load the reference and trace graph topology independently of layout', async ({ page }) => {
  await loadReference(page);
  await page.getByRole('button', { name: 'Compile model', exact: true }).click();
  const report = page.getByRole('region', { name: 'Semantic validation report' });
  await expect(report.getByRole('heading', { name: 'Conforms to checked shapes', exact: true })).toBeVisible();
  await expect(report).toContainText('0 findings');
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click();
  const json = page.getByRole('textbox', { name: 'Project JSON', exact: true });
  const before = JSON.parse(await json.inputValue());
  await page.getByRole('button', { name: 'Close dialog', exact: true }).click();
  const inspectorToggle=page.getByRole('button',{name:'Inspector',exact:true});if(await inspectorToggle.getAttribute('aria-expanded')!=='true')await inspectorToggle.click();
  await page.locator('.model-records button').filter({has:page.locator('strong').getByText('Chilled water coil',{exact:true})}).click();
  await page.getByRole('spinbutton', { name: 'Layout X', exact: true }).fill('900');
  await page.getByRole('spinbutton', { name: 'Layout X', exact: true }).press('Tab');
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click();
  const after = JSON.parse(await json.inputValue());
  expect(after.equipment.find((item: { id: string }) => item.id === 'coil').layout.x).toBe(900);
  expect(after.connections).toEqual(before.connections);
  await page.getByRole('button', { name: 'Close dialog', exact: true }).click();
  const coil=(await page.locator('.native-node[data-target="coil"] .symbol-body').boundingBox())!;
  for(const id of ['filter','fan']){const neighbor=(await page.locator(`.native-node[data-target="${id}"] .symbol-body`).boundingBox())!;expect(coil.x>=neighbor.x+neighbor.width||neighbor.x>=coil.x+coil.width||coil.y>=neighbor.y+neighbor.height||neighbor.y>=coil.y+coil.height,`coil must not overlap ${id}`).toBe(true)}
  await assertNativeAttachments(page);
  await page.getByRole('button', { name: 'Compile model', exact: true }).click();
  await expect(report).toContainText('0 findings');
  await page.getByRole('link',{name:'Generated',exact:true}).click();
  await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
  const graph = page.getByLabel('Model Turtle graph');
  await expect(graph).toContainText('contains');
  await expect(graph).toContainText('mapsTo');
  await expect(graph).toContainText('hasObservationLocation');
  await expect(graph).toContainText('hasInput');
  await expect(graph).toContainText('hasOutput');
});

test('lab: inspect authored, inferred, and report RDF as separate downloads', async ({ page },testInfo) => {
  await loadReference(page);
  await page.getByRole('button', { name: 'Compile model', exact: true }).click();
  const report = page.getByRole('region', { name: 'Semantic validation report' });
  await expect(report).toContainText('0 findings');

  const outputs: Record<string, string> = {};
  for (const [button, file] of [
    ['Authored RDF', 'asserted-model.ttl'],
    ['Inferred RDF', 'inferred-model.ttl'],
    ['SHACL report', 'validation-report.ttl'],
  ]) {
    const [download] = await Promise.all([
      page.waitForEvent('download'),
      report.getByRole('button', { name: button, exact: true }).click(),
    ]);
    expect(download.suggestedFilename()).toBe(file);
    outputs[file] = await readFile((await download.path())!, 'utf8');
    expect(outputs[file].trim().length).toBeGreaterThan(30);
  }
  expect(outputs['asserted-model.ttl']).toContain('http://data.ashrae.org/standard223#');
  expect(outputs['inferred-model.ttl']).toContain('http://data.ashrae.org/standard223#connectedTo');
  const views:Record<string,string>={};
  for(const [summary,label,file] of [['View authored RDF','Authored RDF graph','asserted-model.ttl'],['View inferred RDF','Inferred RDF graph','inferred-model.ttl'],['View SHACL report','SHACL validation report','validation-report.ttl']]){
    await report.getByText(summary,{exact:true}).click();const viewed=report.getByLabel(label,{exact:true});await expect(viewed).toContainText('@prefix');views[file]=await viewed.innerText();
    await writeFile(testInfo.outputPath(file),outputs[file]);await writeFile(testInfo.outputPath(`view-${file}`),views[file]);
  }
  const localPython=fileURLToPath(new URL('../../../.venv/bin/python',import.meta.url));
  const python=process.env.S223_ORACLE_PYTHON??(existsSync(localPython)?localPython:'python3');
  const compared=spawnSync(python,['-c',`import sys,json,rdflib
from pathlib import Path
from rdflib import Graph,Namespace,RDF
from rdflib.compare import isomorphic
rdflib.NORMALIZE_LITERALS=False
root=Path(sys.argv[1]);graphs={}
for name in ['asserted-model.ttl','inferred-model.ttl','validation-report.ttl']:
 graph=Graph().parse(root/name,format='turtle');view=Graph().parse(root/('view-'+name),format='turtle')
 assert isomorphic(graph,view),name+' prefix viewer changed RDF terms'
 graphs[name]=graph
s=Namespace('http://data.ashrae.org/standard223#');e=Namespace('urn:pid:reference-vav:entity:');sh=Namespace('http://www.w3.org/ns/shacl#')
assert (e.ahu,s.connectedTo,e.vav) in graphs['inferred-model.ttl']
assert (e.vav,s.connectedFrom,e.ahu) in graphs['inferred-model.ttl']
assert (e.ahu,s.connectedThrough,e.c5) in graphs['inferred-model.ttl']
assert (e.ahu,s.connectedTo,e.vav) not in graphs['asserted-model.ttl']
reports=list(graphs['validation-report.ttl'].subjects(RDF.type,sh.ValidationReport))
assert len(reports)==1
assert graphs['validation-report.ttl'].value(reports[0],sh.conforms).toPython() is True
print(json.dumps({'allViewsPreserveExactRdfTerms':True,'triples':{name:len(graph)for name,graph in graphs.items()}}))`,testInfo.outputDir],{encoding:'utf8'});
  expect(compared.status,compared.stderr).toBe(0);await testInfo.attach('download-view-rdf-comparison',{body:compared.stdout,contentType:'application/json'});
  expect(outputs['validation-report.ttl']).toContain('ValidationReport');
  expect(outputs['asserted-model.ttl']).not.toBe(outputs['inferred-model.ttl']);
});

test('lab: trace Brick, FDD, graphics, and function bindings to the loaded graph', async ({ page }) => {
  await loadReference(page);
  await generated(page);
  const brick = page.locator('.artifact-panel').filter({ has: page.getByRole('heading', { name: 'Mapped building view', exact: true }) });
  await page.getByRole('button', { name: 'Expand members', exact: true }).click();
  await expect(page.locator('.brick-members')).not.toHaveCount(0);
  const mappedMembers = (await page.locator('.brick-members').allTextContents()).join('\n');
  expect(mappedMembers).toContain('vav-damper');
  expect(mappedMembers).toContain('coil');
  await expect(brick).toContainText('https://brickschema.org/schema/Brick');
  await expect(page.locator('.generated-svg')).toContainText('Supply air temperature');
  await page.getByRole('button',{name:'Engineering P&ID',exact:true}).click();
  await expect(page.locator('.generated-svg')).toContainText('Supply air temperature sensor');
  await expect(page.locator('.binding-list')).toContainText('supply-temp');

  const apar=page.getByRole('article',{name:'AHU performance assessment',exact:true});
  await apar.getByLabel('APAR point series JSON',{exact:true}).fill('[]');await apar.getByRole('button',{name:'Evaluate APAR',exact:true}).click();
  await expect(apar.locator('.apar-results>li')).toHaveCount(28);await expect(apar.locator('.apar-results>li.fault')).toHaveCount(0);await expect(apar).toContainText('Not applicable');
  const bindings = page.locator('.binding-table');
  await expect(bindings).toContainText('u_s');
  await expect(bindings).toContainText('u_m');
  await expect(bindings).toContainText('y');
  await expect(bindings).toContainText('cooling-valve-command');
  await expect(brick.locator('.brick-container > .brick-row').filter({has:page.locator('code').filter({hasText:/^urn:pid:reference-vav:entity:ahu$/})}).locator('span')).toHaveText('AHU');
  await expect(brick).toContainText('1.5.0');
});

test('lab: run the physical reference simulation and change the outdoor-air fraction', async ({ page }) => {
  await loadReference(page);
  await generated(page);
  const simulation = page.locator('.simulation-panel');
  await simulation.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(simulation.getByRole('status')).toHaveText('Simulation complete');
  await expect(simulation.getByRole('heading', { name: `Trends from ${expectedSamples} reported samples` })).toBeVisible();
  await expect(simulation.getByRole('img', { name: 'Supply air: °C versus time in seconds' })).toBeVisible();
  await expect(simulation.getByRole('img', { name: 'Coil water: °C versus time in seconds' })).toBeVisible();
  await expect(simulation.getByRole('img', { name: 'Cooling command: fraction versus time in seconds' })).toBeVisible();
  for(const chart of await simulation.locator('.trend-row .trend-chart').all())await expect(chart).toContainText('Time (s)');
  await expect(simulation).toContainText('Air energy balance residual');
  await expect(simulation).toContainText('Water balance residual');
  await expect(simulation).toContainText('Combined energy residual');
  const firstRange = await simulation.locator('.trend-row').first().locator('small').textContent();

  await simulation.getByLabel('Outdoor air fraction', { exact: true }).fill('0.5');
  await simulation.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(simulation.getByRole('status')).toHaveText('Simulation complete');
  const changedRange = await simulation.locator('.trend-row').first().locator('small').textContent();
  expect(changedRange).not.toBe(firstRange);
  await expect(simulation).toContainText('UA divided by the lower air or water heat capacity rate');
  await expect(simulation).toContainText('return-air temperature is a prescribed boundary');
});

test('lab: run the branched example and change an explicit air split', async ({ page }) => {
  await page.goto('#editor');
  await page.getByRole('button', { name: 'Load branched example', exact: true }).click();
  await expect(page.getByRole('textbox', { name: 'Project name', exact: true })).toHaveValue('Parallel coil air and water network');
  await generated(page);
  const simulation = page.locator('.simulation-panel');
  await expect(simulation.getByRole('heading', { name: 'Air and water network run', exact: true })).toBeVisible();
  await simulation.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(simulation.getByRole('status')).toHaveText('Simulation complete');
  const network = simulation.getByRole('region', { name: 'Network property traces and balances' });
  for (const id of ['supply-temp', 'branch-2-temp', 'cooling-valve-command', 'valve-2-command']) {
    const trace = network.locator(`.property-trace[data-property="${id}"]`);
    await expect(trace).toBeVisible();
    expect((await trace.locator('polyline').getAttribute('points'))?.trim().split(/\s+/)).toHaveLength(expectedBranchedSamples);
  }
  await network.getByText('Latest node temperatures and edge flows', { exact: true }).click();
  const flowTable = network.getByRole('table').filter({ has: page.getByRole('columnheader', { name: 'Connection', exact: true }) });
  const flow = async (id: string) => Number(await flowTable.getByRole('row').filter({ has: page.getByText(id, { exact: true }) }).getByRole('cell').nth(1).innerText());
  expect(await flow('air-to-coil-a') / await flow('air-to-coil-b')).toBeCloseTo(1, 3);

  await simulation.getByText('Network assumptions and local overrides', { exact: true }).click();
  const explicitInputs=simulation.getByRole('checkbox',{name:'Use explicit network inputs',exact:true});
  if(!await explicitInputs.isChecked()){await explicitInputs.focus();await explicitInputs.press('Space')}
  await expect(explicitInputs).toBeChecked();
  async function addInput(groupLabel:string,id:string,value:number){
    const group=simulation.locator('.network-input-group').filter({has:page.getByRole('heading',{name:groupLabel,exact:true})});
    await group.getByRole('textbox',{name:`New ${groupLabel} identifier`,exact:true}).fill(id);
    await group.getByRole('spinbutton',{name:`New ${groupLabel} value`,exact:true}).fill(String(value));
    await group.getByRole('button',{name:'Add',exact:true}).click();
    await expect(group.getByRole('spinbutton',{name:`${groupLabel}: ${id}`,exact:true})).toHaveValue(String(value));
  }
  // The current closed-loop preset has no contradictory prescribed branch flows.
  // Add the comparison constraints deliberately before testing their conflict.
  for(const [id,value] of [['fan',0.5],['fan-2',0.5],['air-merge',1]] as const)await addInput('Prescribed air throughflows (kg/s)',id,value);
  for(const [id,value] of [['air-to-coil-a',3],['air-to-coil-b',1]] as const)await addInput('Air split weights',id,value);
  await simulation.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(simulation.getByRole('status')).toHaveText('Simulation needs attention');
  await expect(simulation.locator('.artifact-diagnostics')).toContainText('InconsistentFlowConstraints');
  // The authored request prescribes both fan throughflows. Change them explicitly
  // with the branch weights rather than silently overriding conflicting inputs.
  for(const [id,value] of [['fan',0.75],['fan-2',0.25],['air-merge',1]] as const){const field=simulation.getByRole('spinbutton',{name:`Prescribed air throughflows (kg/s): ${id}`,exact:true});await field.fill(String(value));await field.press('Tab')}
  await simulation.getByRole('button', { name: 'Run simulation', exact: true }).click();
  await expect(simulation.getByRole('status')).toHaveText('Simulation complete');
  const latestFlows = network.getByText('Latest node temperatures and edge flows', { exact: true });
  if (!(await latestFlows.locator('..').evaluate(element => (element as HTMLDetailsElement).open))) await latestFlows.click();
  await expect.poll(async () => await flow('air-to-coil-a') / await flow('air-to-coil-b')).toBeCloseTo(3, 3);
  expect(await flow('air-to-coil-a')).toBeCloseTo(0.75, 6);
  expect(await flow('air-to-coil-b')).toBeCloseTo(0.25, 6);
  await network.getByText('Local conservation balances', { exact: true }).click();
  const balances = network.getByRole('table').filter({ has: page.getByRole('columnheader', { name: 'Mass residual (kg)', exact: true }) });
  await expect(balances).toContainText('air / coil');
  await expect(balances).toContainText('water / coil-2');
  for (const row of await balances.locator('tbody tr').all()) {
    const mass = Number(await row.getByRole('cell').nth(1).innerText());
    const energy = Number(await row.getByRole('cell').nth(2).innerText());
    expect(Number.isFinite(mass) && Math.abs(mass) < 1e-4).toBe(true);
    expect(Number.isFinite(energy) && Math.abs(energy) < 1e-2).toBe(true);
  }
  await network.getByText('Named boundary exchanges', { exact: true }).click();
  const boundaries = network.getByRole('table').filter({ has: page.getByRole('columnheader', { name: 'Boundary energy (J)', exact: true }) });
  expect(await boundaries.locator('tbody tr').count()).toBeGreaterThan(0);
});
