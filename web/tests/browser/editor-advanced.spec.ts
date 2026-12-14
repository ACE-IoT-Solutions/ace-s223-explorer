import { expect, test, type Page } from '@playwright/test'
import { readFile } from 'node:fs/promises'

async function readProject(page: Page) {
  await page.getByRole('button', { name: 'Project JSON', exact: true }).click()
  const source = await page.getByRole('textbox', { name: 'Project JSON', exact: true }).inputValue()
  await page.getByRole('button', { name: 'Close dialog', exact: true }).click()
  return JSON.parse(source)
}

test('author properties, typed control bindings, spaces, connections and routes through native operations',async({page})=>{
 const ready=()=>expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
 await page.goto('./#editor');await ready();await page.getByRole('button',{name:'New project',exact:true}).click();await ready();
 for(const name of ['Fan','Damper']){await page.getByRole('searchbox',{name:'Search palette'}).fill(name);await page.locator('.native-palette-list button').filter({has:page.locator('strong').getByText(name,{exact:true})}).click();await ready()}
 await page.locator('.native-canvas-svg').scrollIntoViewIfNeeded();const from=page.locator('.native-port[data-endpoint-equipment="fan"][data-endpoint-port="air-out"] circle').first(),to=page.locator('.native-port[data-endpoint-equipment="damper"][data-endpoint-port="air-in"] circle').first(),a=(await from.boundingBox())!,b=(await to.boundingBox())!;await page.mouse.move(a.x+a.width/2,a.y+a.height/2);await page.mouse.down();await page.mouse.move(b.x+b.width/2,b.y+b.height/2,{steps:10});await page.mouse.up();await ready();await expect(page.locator('.native-connection')).toHaveCount(1);
 await page.locator('.model-records button').filter({has:page.locator('strong').getByText('Fan',{exact:true})}).click();const inspector=page.getByRole('complementary',{name:'Selection inspector'});await inspector.getByRole('button',{name:'Add property',exact:true}).click();await ready();const name=inspector.getByRole('textbox',{name:'Name',exact:true});await name.fill('Zone temperature');await name.press('Tab');await ready();const before=await readProject(page),property=before.properties.find((p:{name:string})=>p.name==='Zone temperature');expect(property.owner).toBe('fan');await expect(inspector.getByRole('combobox',{name:'Quantity kind',exact:true})).toBeVisible();await expect(inspector.getByRole('combobox',{name:'Unit',exact:true})).toBeVisible();
 await page.getByRole('tab',{name:'controls',exact:true}).click();await page.getByRole('searchbox',{name:'Search palette'}).fill('CDL.Reals.PID');await page.locator('.native-palette-list button').filter({has:page.locator('strong').getByText('PID',{exact:true})}).click();await ready();const control=(await readProject(page)).functionBlocks[0];await page.getByRole('button',{name:'Show equipment context',exact:true}).click();await page.locator(`[data-control-function="${control.id}"][data-control-port="u_m"]`).focus();await page.locator(`[data-control-function="${control.id}"][data-control-port="u_m"]`).press('Enter');const picker=page.getByRole('region',{name:'Bind control connector'});await picker.getByRole('button').filter({has:page.locator('strong').getByText('Zone temperature · fan',{exact:true})}).click();await ready();expect((await readProject(page)).functionBlocks[0].bindings).toContainEqual({port:'u_m',property:property.id});await expect(page.locator(`.control-property-binding[data-property="${property.id}"]`)).toHaveCount(1);
 // Rebind through the actual connector-to-equipment drop path; compatible candidates are native-owned.
 const connector=page.locator(`[data-control-function="${control.id}"][data-control-port="u_m"]`);await connector.focus();await connector.press('Enter');await picker.getByRole('button',{name:'Remove external binding',exact:true}).click();await ready();await page.locator('.native-canvas-svg').scrollIntoViewIfNeeded();
 const start=(await connector.locator('rect').boundingBox())!,end=(await page.locator('.native-node[data-target="fan"] .symbol-body').boundingBox())!;for(const box of [start,end])expect(await page.evaluate(box=>!!document.elementFromPoint(box.x+box.width/2,box.y+box.height/2)?.closest('[data-target],[data-control-function]'),box)).toBe(true);await page.mouse.move(start.x+start.width/2,start.y+start.height/2);await page.mouse.down();await page.mouse.move(end.x+end.width/2,end.y+end.height/2,{steps:12});await page.mouse.up();await expect(picker).toContainText('on the selected equipment');await picker.getByRole('button').filter({has:page.locator('strong').getByText('Zone temperature · fan',{exact:true})}).click();await ready();expect((await readProject(page)).functionBlocks[0].bindings).toContainEqual({port:'u_m',property:property.id});await expect(page.locator(`.control-property-binding[data-property="${property.id}"]`)).toHaveCount(1);

 await page.getByRole('button',{name:'Add PhysicalSpace',exact:true}).click();await ready();const withSpace=await readProject(page);expect(withSpace.zones).toHaveLength(1);expect(withSpace.equipment.some((e:{id:string})=>e.id===withSpace.zones[0].airSpace)).toBe(true);
 await page.getByRole('button',{name:'System diagram',exact:true}).click();await page.locator('.native-connection').focus();await page.locator('.native-connection').press('Enter');await inspector.getByRole('button',{name:'Add waypoint',exact:true}).click();await ready();const routed=await readProject(page);expect(routed.connections[0].route).toHaveLength(1);await page.locator('.native-connection').focus();await page.locator('.native-connection').press('Delete');await ready();expect((await readProject(page)).connections).toHaveLength(0);await page.getByRole('button',{name:'Undo',exact:true}).click();await ready();expect((await readProject(page)).connections).toEqual(routed.connections);
 const world=page.locator('.native-world'),initial=await world.getAttribute('transform');await page.getByRole('button',{name:'Pan left',exact:true}).click();await expect(world).not.toHaveAttribute('transform',initial!);await page.getByRole('button',{name:'Zoom in',exact:true}).click();await page.getByRole('button',{name:'Fit model',exact:true}).click();const fits=await page.locator('.native-canvas-svg').evaluate(svg=>{const viewport=svg.getBoundingClientRect();return [...svg.querySelectorAll('.native-node')].every(node=>{const b=node.getBoundingClientRect();return b.left>=viewport.left&&b.right<=viewport.right&&b.top>=viewport.top&&b.bottom<=viewport.bottom})});expect(fits).toBe(true);
});

test('uneditable Turtle remains visible and downloadable as a read-only graph', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await page.getByRole('button', { name: 'Import RDF', exact: true }).click()
  const turtle = '@prefix ex: <urn:example:> .\nex:opaque ex:customPredicate "keep this graph" .\n'
  await page.getByRole('textbox', { name: 'Turtle or TriG source', exact: true }).fill(turtle)
  await page.getByRole('button', { name: 'Import source', exact: true }).click()
  await expect(page.getByRole('region', { name: 'Preserved RDF graph' })).toBeVisible()
  await expect(page.getByRole('textbox', { name: 'Preserved RDF dataset', exact: true })).toHaveValue(/keep this graph/)
  await expect(page.getByRole('button', { name: 'Compile model', exact: true })).toBeDisabled()
  await page.getByRole('button', { name: 'Validate RDF', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'No supported S223 model found', exact: true })).toBeVisible()
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'Download S223 Turtle', exact: true }).click()])
  expect(download.suggestedFilename()).toBe('imported-graph.ttl')
  const path = await download.path()
  expect(path).not.toBeNull()
  const exported = await readFile(path!, 'utf8')
  expect(exported).toContain('keep this graph')
  expect(exported).toContain('customPredicate')
  await page.reload()
  await expect(page.getByRole('region', { name: 'Preserved RDF graph' })).toBeVisible()
  await expect(page.getByRole('textbox', { name: 'Preserved RDF dataset', exact: true })).toHaveValue(/keep this graph/)
  await expect(page.getByRole('button', { name: 'Compile model', exact: true })).toBeDisabled()
  await page.getByRole('button', { name: 'Return to editor', exact: true }).click()
  await expect(page.getByRole('button', { name: 'Compile model', exact: true })).toBeEnabled()
})


test('compiled editable TriG dataset reimports without losing physical or control authoring data', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  // Use the real import normalizer once so optional nulls and record ordering
  // are compared in the same native serialization, without a TS model normalizer.
  await page.getByRole('button',{name:'Project JSON',exact:true}).click()
  await page.getByRole('button',{name:'Import JSON',exact:true}).click()
  await expect(page.getByRole('dialog')).toHaveCount(0)
  await expect(page.getByText('Compiler ready',{exact:true}).first()).toBeVisible()
  const before=await readProject(page)
  const [download]=await Promise.all([page.waitForEvent('download'),page.getByRole('button',{name:'Export editable dataset (.trig)',exact:true}).click()])
  expect(download.suggestedFilename()).toBe('reference-vav.trig')
  const path=await download.path();const dataset=await readFile(path!,'utf8')
  expect(dataset).toContain('sourceProject')
  await page.getByRole('button',{name:'New project',exact:true}).click()
  await expect.poll(async()=>(await readProject(page)).equipment.length).toBe(0)
  await page.getByRole('button',{name:'Import RDF',exact:true}).click()
  await page.getByRole('textbox',{name:'Turtle or TriG source',exact:true}).fill(dataset)
  await page.getByRole('button',{name:'Import source',exact:true}).click()
  await expect(page.locator('.workspace')).toBeVisible()
  const restored=await readProject(page)
  for(const key of ['equipment','connections','properties','sensors','functionBlocks','zones'])expect(restored[key],key).toEqual(before[key])
  expect(restored.functionWires??[]).toEqual(before.functionWires??[])
  await expect(page.getByRole('region',{name:'Preserved RDF graph'})).toHaveCount(0)
  await expect(page.getByRole('heading',{name:'Conforms to checked shapes',exact:true})).toBeVisible()
})


test('readonly RDF runs official semantic constraints and exports the report', async ({ page }) => {
  await page.goto('./#editor')
  await expect(page.getByText('Compiler ready', { exact: true }).first()).toBeVisible()
  await expect(page.getByRole('heading', { name: 'Conforms to checked shapes', exact: true })).toBeVisible()
  await page.getByRole('button', { name: 'Import RDF', exact: true }).click()
  await page.getByRole('textbox', { name: 'Turtle or TriG source', exact: true }).fill('@prefix s223: <http://data.ashrae.org/standard223#> . <urn:test:missing-ports> a s223:AirHandlingUnit ; s223:hasConnectionPoint <urn:test:ambiguous-port> . <urn:test:ambiguous-port> a s223:InletConnectionPoint ; s223:hasMedium s223:Fluid-Air, s223:Fluid-Water .')
  await page.getByRole('button', { name: 'Import source', exact: true }).click()
  await page.getByRole('button', { name: 'Validate RDF', exact: true }).click()
  await expect(page.getByRole('heading', { name: 'Validation findings', exact: true })).toBeVisible()
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'SHACL report', exact: true }).click()])
  const path = await download.path()
  const report = await readFile(path!, 'utf8')
  expect(report).toContain('ValidationResult')
  expect(report).toContain('urn:test:missing-ports')
  await expect(page.getByRole('textbox', { name: 'Preserved RDF dataset', exact: true })).toHaveValue(/missing-ports/)
})
