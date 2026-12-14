import { expect, test, type Page } from '@playwright/test';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';
const ready = (page: Page) => expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
async function document(page: Page) { await page.getByRole('button', { name: 'Project JSON', exact: true }).click(); const doc = JSON.parse(await page.getByRole('textbox', { name: 'Project JSON', exact: true }).inputValue()); await page.getByRole('button', { name: 'Close dialog', exact: true }).click(); return doc; }
async function download(page: Page, name: string) { const [file] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name, exact: true }).click()]); return readFile((await file.path())!, 'utf8'); }
const inspector = (page: Page) => page.getByRole('complementary', { name: 'Selection inspector' });
async function select(page: Page, id: string) { const target = page.locator(`.native-node[data-target="${id}"],.native-frame[data-target="${id}"] .native-frame-hit`); await target.focus(); await target.press('Enter'); await ready(page); }
async function port(page: Page, id: string, name: string) { const target = page.locator(`.native-port[data-endpoint-equipment="${id}"][data-endpoint-port="${name}"],.native-frame[data-target="${id}"] .native-frame-port[data-endpoint-port="${name}"]`); await target.focus(); await target.press('Enter'); await ready(page); }
async function position(page: Page, x: number, y: number) { for (const [name, value] of [['Layout X', x], ['Layout Y', y]] as const) {
    const input = inspector(page).getByRole('spinbutton', { name, exact: true });
    await input.fill(String(value));
    await input.press('Enter');
    await ready(page);
} }
async function add(page: Page, tab: string, search: string, label: string, x: number, y: number, parent?: string) { const before = await document(page); await page.getByRole('tab', { name: tab, exact: true }).click(); await page.getByRole('searchbox', { name: 'Search palette', exact: true }).fill(search); await page.locator('.native-palette-list button').filter({ has: page.locator('strong').getByText(label, { exact: true }) }).first().click(); await ready(page); const created = (await document(page)).equipment.find((item: {
    id: string; containedIn?: string;
}) => (tab !== 'Brick' || !item.containedIn) && !before.equipment.some((old: {
    id: string;
}) => old.id === item.id)); if (parent) {
    await inspector(page).getByRole('combobox', { name: 'Contained in', exact: true }).selectOption(parent);
    await ready(page);
} await position(page, x, y); return created.id; }
async function addProperty(page: Page, name: string, command = false) { const before = await document(page); await inspector(page).getByRole('button', { name: 'Add property', exact: true }).click(); await ready(page); const created = (await document(page)).properties.find((p: {
    id: string;
}) => !before.properties.some((old: {
    id: string;
}) => old.id === p.id)); const input = inspector(page).getByRole('textbox', { name: 'Name', exact: true }); await input.fill(name); await input.press('Tab'); await ready(page); if (command) {
    await inspector(page).getByRole('combobox', { name: 'Quantity kind', exact: true }).selectOption('http://qudt.org/vocab/quantitykind/DimensionlessRatio');
    await ready(page);
    await inspector(page).getByRole('combobox', { name: 'Unit', exact: true }).selectOption('http://qudt.org/vocab/unit/UNITLESS');
    await ready(page);
    await inspector(page).getByRole('combobox', { name: 'Behavior', exact: true }).selectOption('actuatable');
    await ready(page);
} return created.id; }
function endpoint(page: Page, id: string, name: string) { return page.locator(`.native-port[data-endpoint-equipment="${id}"][data-endpoint-port="${name}"]>circle:first-child,.native-frame[data-target="${id}"] .native-frame-port[data-endpoint-port="${name}"]>circle:first-child`); }
async function connect(page: Page, a: string, ap: string, b: string, bp: string) { const before = (await document(page)).connections.length; await page.getByRole('button', { name: 'Fit model', exact: true }).click(); await page.locator('.native-canvas-svg').scrollIntoViewIfNeeded(); const start = (await endpoint(page, a, ap).boundingBox())!, end = (await endpoint(page, b, bp).boundingBox())!; for (const box of [start, end])
    expect(await page.evaluate(box => !!document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2)?.closest('.native-port,.native-frame-port'), box)).toBe(true); await page.mouse.move(start.x + start.width / 2, start.y + start.height / 2); await page.mouse.down(); await page.mouse.move(end.x + end.width / 2, end.y + end.height / 2, { steps: 12 }); await page.mouse.up(); await ready(page); expect((await document(page)).connections).toHaveLength(before + 1); }
async function addInterface(page: Page, owner: string, id: string, direction: string) {
    await select(page, owner);
    await inspector(page).getByRole('button', { name: 'Add port', exact: true }).click();
    await ready(page);
    const identifier = inspector(page).getByRole('textbox', { name: 'Identifier', exact: true });
    await identifier.fill(id); await identifier.press('Tab'); await ready(page);
    await port(page, owner, id);
    await inspector(page).getByRole('combobox', { name: 'Medium', exact: true }).selectOption('chilled-water'); await ready(page);
    await inspector(page).getByRole('combobox', { name: 'Direction', exact: true }).selectOption(direction); await ready(page);
    await inspector(page).getByRole('combobox', { name: 'System boundary', exact: true }).selectOption('true'); await ready(page);
}
test('B11 extends a populated AHU preset, wraps its presentation independently, and validates the full reference Brick feed graph', async ({ page }) => {
    test.setTimeout(180000);
    let binaryProof: unknown = null;
    await page.route(/\.wasm(?:\?.*)?$/, async route => { const response = await route.fetch(), bytes = await response.body(); expect([...bytes.subarray(0,4)]).toEqual([0,97,115,109]); binaryProof = { url: route.request().url(), bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex') }; await route.fulfill({ response, body: bytes }); });
    await page.goto('./#editor');
    await ready(page);
    await page.getByRole('button', { name: 'New project', exact: true }).click();
    await ready(page);
    expect((await document(page)).equipment).toHaveLength(0);
    const ahu = await add(page, 'Brick', 'Air handling', 'Air handling unit', 0, 0);
    const preset = await document(page);
    const components = preset.equipment.filter((e: { containedIn?: string }) => e.containedIn === ahu);
    expect(components).toHaveLength(5);
    const component = (suffix: string) => components.find((e: { id: string }) => e.id === `${ahu}-${suffix}`).id;
    const outdoor = component('outdoor-damper'), returned = component('return-damper'), mixing = component('mixing'), filter = component('filter'), fan = component('fan');
    expect(preset.connections).toHaveLength(4);
    for (const [id, x, y] of [[outdoor, 100, 80], [returned, 100, 360], [mixing, 350, 220], [filter, 600, 220], [fan, 1100, 220]] as const) {
        await select(page, id); await position(page, x, y);
    }
    const directFanFeed = preset.connections.find((c: { from: { equipment: string }; to: { equipment: string } }) => c.from.equipment === filter && c.to.equipment === fan);
    const directRoute = page.locator(`.native-connection[data-target="${directFanFeed.id}"]`);
    await directRoute.focus(); await directRoute.press('Delete'); await ready(page);
    expect((await document(page)).connections).toHaveLength(3);
    const coil = await add(page, 'equipment', 'CoolingCoil', 'CoolingCoil', 850, 220, ahu);
    const valve = await add(page, 'equipment', 'TwoWayValve', 'TwoWayValve', 850, 500, ahu);
    const pump = await add(page, 'equipment', 'Pump', 'Pump', 700, 850);
    const vav = await add(page, 'Brick', 'VAV', 'VAV terminal', 1400, 220);
    // The ventilation preset has no invented water service. Author its actual
    // chilled-water interfaces before mapping the added coil/valve circuit.
    await addInterface(page, ahu, 'chilled-water-in', 'inlet');
    await addInterface(page, ahu, 'chilled-water-out', 'outlet');
    const beforeSpace = await document(page);
    await page.getByRole('button', { name: 'Add PhysicalSpace', exact: true }).click();
    await ready(page);
    const space = (await document(page)).equipment.find((e: {
        id: string;
    }) => !beforeSpace.equipment.some((old: {
        id: string;
    }) => old.id === e.id));
    await select(page, space.id);
    await position(page, 1750, 250);
    await port(page, space.id, 'exhaust-out');
    await inspector(page).getByRole('combobox', { name: 'Optional connection point', exact: true }).selectOption('true');
    await ready(page);
    for (const [child, childPort, parentPort] of [[outdoor, 'air-in', 'outdoor-air-in'], [returned, 'air-in', 'return-air-in'], [fan, 'air-out', 'supply-air-out'], [valve, 'water-in', 'chilled-water-in'], [coil, 'water-out', 'chilled-water-out']]) {
        await port(page, child, childPort);
        await inspector(page).getByRole('combobox', { name: 'Maps to parent port', exact: true }).selectOption(JSON.stringify({ equipment: ahu, port: parentPort }));
        await ready(page);
    }
    for (const [a, ap, b, bp] of [[filter, 'air-out', coil, 'air-in'], [coil, 'air-out', fan, 'air-in'], [valve, 'water-out', coil, 'water-in'], [ahu, 'supply-air-out', vav, 'air-in'], [vav, 'air-out', space.id, 'supply-in'], [space.id, 'return-out', ahu, 'return-air-in'], [pump, 'water-out', ahu, 'chilled-water-in'], [ahu, 'chilled-water-out', pump, 'water-in']])
        await connect(page, a, ap, b, bp);
    await port(page, ahu, 'supply-air-out');
    const presetMeasurement = preset.properties.find((property: {owner:string})=>property.owner===`${ahu}:supply-air-out`);
    expect(presetMeasurement).toBeTruthy();
    const measured = presetMeasurement.id;
    await page.locator('.model-records button').filter({has:page.locator('strong').getByText(presetMeasurement.name,{exact:true})}).click();
    await inspector(page).getByRole('textbox',{name:'Name',exact:true}).fill('Supply air temperature');
    await inspector(page).getByRole('textbox',{name:'Name',exact:true}).press('Tab'); await ready(page);
    await select(page, ahu);
    const setpoint = await addProperty(page, 'Supply air temperature setpoint');
    await inspector(page).getByRole('spinbutton', { name: 'Value', exact: true }).fill('21');
    await inspector(page).getByRole('spinbutton', { name: 'Value', exact: true }).press('Enter');
    await ready(page);
    await page.locator('.model-records button').filter({ has: page.locator('strong').getByText('Supply air temperature', { exact: true }) }).click();
    await inspector(page).getByRole('combobox', { name: 'Setpoint', exact: true }).selectOption(setpoint);
    await ready(page);
    await select(page, valve);
    const command = await addProperty(page, 'Cooling valve command', true);
    await page.getByRole('button', { name: 'Add sensor observation', exact: true }).click();
    const form = page.getByRole('region', { name: 'Add sensor observation' });
    await form.getByRole('combobox', { name: 'Sensor class', exact: true }).selectOption({ label: 'TemperatureSensor' });
    await form.getByRole('combobox', { name: 'Observed property', exact: true }).selectOption(measured);
    await form.getByRole('combobox', { name: 'Measurement location', exact: true }).selectOption(`${ahu}:supply-air-out`);
    await form.getByRole('button', { name: 'Create sensor observation', exact: true }).click();
    await ready(page);
    const sensor = (await document(page)).sensors[0].equipment;
    await select(page, sensor);
    await inspector(page).getByRole('combobox', { name: 'Contained in', exact: true }).selectOption(ahu);
    await ready(page);
    await position(page, 850, 360);
    const vavMeasurement=(await document(page)).properties.find((property:{owner:string;behavior?:string})=>property.owner===`${vav}:air-out`&&property.behavior==='observable');
    expect(vavMeasurement).toBeTruthy();
    await page.getByRole('button',{name:'Add sensor observation',exact:true}).click();
    await form.getByRole('combobox',{name:'Sensor class',exact:true}).selectOption({label:'TemperatureSensor'});
    await form.getByRole('combobox',{name:'Observed property',exact:true}).selectOption(vavMeasurement.id);
    await form.getByRole('combobox',{name:'Measurement location',exact:true}).selectOption(`${vav}:air-out`);
    await form.getByRole('button',{name:'Create sensor observation',exact:true}).click(); await ready(page);
    const vavSensor=(await document(page)).sensors.find((observation:{equipment:string})=>observation.equipment!==sensor).equipment;
    await select(page,vavSensor); await inspector(page).getByRole('combobox',{name:'Contained in',exact:true}).selectOption(vav); await ready(page);
    const controller = await add(page,'equipment','Controller','Controller',1100,500,ahu);
    await select(page, controller);
    await page.getByRole('tab', { name: 'controls', exact: true }).click();
    await page.getByRole('searchbox', { name: 'Search palette', exact: true }).fill('CDL.Reals.PID');
    await page.locator('.native-palette-list button').filter({ has: page.locator('strong').getByText('PID', { exact: true }) }).click();
    await ready(page);
    const control = (await document(page)).functionBlocks[0];
    for (const [name, property] of [['u_s', setpoint], ['u_m', measured], ['y', command]]) {
        const connector = page.locator(`[data-control-function="${control.id}"][data-control-port="${name}"]`);
        await connector.focus();
        await connector.press('Enter');
        await page.getByRole('region', { name: 'Bind control connector' }).getByRole('button').filter({ has: page.locator('small').getByText(property, { exact: true }) }).click();
        await ready(page);
    }
    const authored = await document(page);
    expect(authored.connections).toHaveLength(11);
    expect(authored.sensors).toHaveLength(2);
    expect(authored.functionBlocks).toHaveLength(1);
    expect(authored.equipment.find((e: {id:string})=>e.id===control.equipment)).toMatchObject({template:'controller',containedIn:ahu});
    expect(control.equipment).not.toBe(ahu);
    expect(authored.equipment.filter((e: {containedIn?:string})=>e.containedIn===ahu).map((e:{id:string})=>e.id).sort()).toEqual([...components.map((e:{id:string})=>e.id),coil,valve,sensor,control.equipment].sort());
    expect(authored.equipment.filter((e:{containedIn?:string})=>e.containedIn===vav).map((e:{id:string})=>e.id).sort()).toEqual([`${vav}-damper`,vavSensor].sort());
    await page.getByRole('button', { name: 'System diagram', exact: true }).click();
    await expect(page.locator(`.native-frame[data-target="${ahu}"]`)).toBeVisible();
    await select(page, ahu);
    await page.getByRole('tab', { name: 'Brick', exact: true }).click();
    const wrapper = page.getByRole('region', { name: 'Flexible Brick container' });
    await wrapper.getByRole('combobox', { name: 'Brick container class', exact: true }).selectOption('https://brickschema.org/schema/Brick#RTU');
    await wrapper.getByRole('textbox', { name: 'Container name', exact: true }).fill('Reference AHU presentation');
    await wrapper.getByRole('button', { name: 'Wrap selection', exact: true }).click(); await ready(page);
    const wrapped = await document(page);
    expect(wrapped.equipment).toEqual(authored.equipment);
    expect(wrapped.connections).toEqual(authored.connections);
    expect(wrapped.systems).toEqual(authored.systems);
    expect(wrapped.brickGroups).toHaveLength(1);
    expect(wrapped.brickGroups[0]).toMatchObject({ classIri: 'https://brickschema.org/schema/Brick#RTU', name: 'Reference AHU presentation', members: [`urn:pid:${authored.project.id}:entity:${ahu}`] });
    await page.getByRole('button', { name: 'Compile model', exact: true }).click();
    await expect(page.locator('.canvas-status > span').nth(1)).toHaveText('Compiler ready', { timeout: 60000 });
    const report = page.getByRole('region', { name: 'Semantic validation report' });
    await expect(report.getByRole('heading', { name: 'Conforms to checked shapes', exact: true })).toBeVisible({ timeout: 60000 });
    await expect(report).toContainText('0 findings');
    const folder = new URL('../../../verification/followups/third-pass-b11-populated-reference/', import.meta.url);
    await mkdir(folder, { recursive: true });
    expect(binaryProof).not.toBeNull();
    await writeFile(new URL('binary.json', folder), JSON.stringify(binaryProof, null, 2));
    await writeFile(new URL('project.json', folder), JSON.stringify(wrapped, null, 2));
    const s223 = await download(page, 'Export S223 Turtle');
    await writeFile(new URL('model-s223.ttl', folder), s223);
    await page.getByRole('button', { name: 'Brick view', exact: true }).click();
    const brick = await download(page, 'Export Brick Turtle');
    const exported = new URL('model.ttl', folder);
    await writeFile(exported, brick);
    const root = new URL('../../../', import.meta.url);
    execFileSync(process.env.S223_ORACLE_PYTHON ?? 'python3', [fileURLToPath(new URL('scripts/reference_topbraid.py', root)), fileURLToPath(exported), '--profile', 'brick', '--output', fileURLToPath(new URL('topbraid', folder))], { timeout: 180000 });
    execFileSync(process.env.S223_ORACLE_PYTHON ?? 'python3', [fileURLToPath(new URL('scripts/reference_jena.py', root)), fileURLToPath(exported), '--profile', 'brick', '--oracle', fileURLToPath(new URL('topbraid', folder)), '--output', fileURLToPath(new URL('jena', folder))], { timeout: 180000 });
    for (const engine of ['topbraid', 'jena'])
        expect(JSON.parse(await readFile(new URL(`${engine}/result.json`, folder), 'utf8')).conforms).toBe(true);
    await expect(page.locator('.native-brick-canvas [role="status"]')).toHaveText('Brick diagram ready', { timeout: 60000 });
    const prefix = `urn:pid:${authored.project.id}:entity:`;
    const wrapperSource = `urn:pid:${authored.project.id}:brick-group:${wrapped.brickGroups[0].id}`;
    const wrapperNode = page.locator(`.brick-diagram-node[data-source="${wrapperSource}"]`);
    await expect(wrapperNode).toBeVisible();
    await wrapperNode.locator('rect[role="button"]').focus();await wrapperNode.locator('rect[role="button"]').press('Enter'); await ready(page);
    await page.getByRole('button', { name: 'Expand selected', exact: true }).click();
    await expect(page.locator('.native-brick-canvas [role="status"]')).toHaveText('Brick diagram ready');
    await expect(page.locator(`.brick-diagram-frame[data-source="${wrapperSource}"]`)).toBeVisible();
    await expect(page.locator(`.brick-diagram-node[data-source="${prefix + ahu}"]`)).toBeVisible();
    for (const [a, b] of [[ahu, vav], [vav, space.id]])
        await expect(page.locator(`.brick-diagram-feed[data-from="${prefix + a}"][data-to="${prefix + b}"]`)).toBeVisible();
    await page.screenshot({ path: fileURLToPath(new URL('brick.png', folder)), fullPage: true });
});
