import { expect, test, type Page } from '@playwright/test';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';
const ready = (page: Page) => expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
async function document(page: Page) { await page.getByRole('button', { name: 'Project JSON', exact: true }).click(); const doc = JSON.parse(await page.getByRole('textbox', { name: 'Project JSON', exact: true }).inputValue()); await page.getByRole('button', { name: 'Close dialog', exact: true }).click(); return doc; }
async function download(page: Page, name: string) { const [file] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name, exact: true }).click()]); return readFile((await file.path())!, 'utf8'); }
async function record(page: Page, name: string) { await page.locator('.model-records button').filter({ has: page.locator('strong').getByText(name, { exact: true }) }).click(); await ready(page); }
async function add(page: Page, tab: string, search: string, label: string, collection: string) { const before = await document(page); await page.getByRole('tab', { name: tab, exact: true }).click(); await page.getByRole('searchbox', { name: 'Search palette', exact: true }).fill(search); await page.locator('.native-palette-list button').filter({ has: page.locator('strong').getByText(label, { exact: true }) }).click(); await ready(page); return (await document(page))[collection].find((item: {
    id: string;
}) => !before[collection].some((old: {
    id: string;
}) => old.id === item.id)); }
async function declareOpenEnds(page: Page, equipment: {id: string; ports: {id: string}[]}) {
    for (const port of equipment.ports) {
        const target = page.locator(`.native-port[data-endpoint-equipment="${equipment.id}"][data-endpoint-port="${port.id}"]`);
        await target.focus();
        await target.press('Enter');
        await ready(page);
        await page.getByRole('combobox', {name: 'System boundary', exact: true}).selectOption('true');
        await ready(page);
    }
}
async function property(page: Page, owner: string, name: string, command = false) { await record(page, owner); const before = await document(page), inspector = page.getByRole('complementary', { name: 'Selection inspector' }); await inspector.getByRole('button', { name: 'Add property', exact: true }).click(); await ready(page); const created = (await document(page)).properties.find((p: {
    id: string;
}) => !before.properties.some((old: {
    id: string;
}) => old.id === p.id)); const input = inspector.getByRole('textbox', { name: 'Name', exact: true }); await input.fill(name); await input.press('Tab'); await ready(page); if (command) {
    await inspector.getByRole('combobox', { name: 'Quantity kind', exact: true }).selectOption('http://qudt.org/vocab/quantitykind/DimensionlessRatio');
    await ready(page);
    await inspector.getByRole('combobox', { name: 'Unit', exact: true }).selectOption('http://qudt.org/vocab/unit/UNITLESS');
    await ready(page);
    await inspector.getByRole('combobox', { name: 'Behavior', exact: true }).selectOption('actuatable');
    await ready(page);
} return created.id; }
async function drag(page: Page, from: string, to: string) { await page.locator('.native-canvas-svg').scrollIntoViewIfNeeded(); const a = (await page.locator(from).boundingBox())!, b = (await page.locator(to).boundingBox())!; for (const [box, selector] of [[a, from], [b, to]] as const)
    expect(await page.evaluate(({ box, selector }) => { const target = document.querySelector(selector), hit = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2); return !!target && !!hit && (target === hit || target.contains(hit)); }, { box, selector })).toBe(true); await page.mouse.move(a.x + a.width / 2, a.y + a.height / 2); await page.mouse.down(); await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2, { steps: 12 }); await page.mouse.up(); }
const connector = (id: string, port: string) => `[data-control-function="${id}"][data-control-port="${port}"] rect`;
async function bind(page: Page, id: string, port: string, owner: string, label: string) { const context=page.getByRole('button',{name:'Show equipment context',exact:true});if(await context.getAttribute('aria-pressed')!=='true'){await context.click();await ready(page)}await expect(context).toHaveAttribute('aria-pressed','true');await drag(page, connector(id, port), `.native-node[data-target="${owner}"] .symbol-body`); const picker = page.getByRole('region', { name: 'Bind control connector' }); await expect(picker).toContainText('on the selected equipment'); await picker.getByRole('button').filter({ has: page.locator('strong').getByText(label, { exact: true }) }).click(); await ready(page); }
test('B12 blank-canvas authoring wires heating and cooling PID loops, exports exact RDF/CXF and executes both', async ({ page }) => {
    test.setTimeout(120000);
    // Forward the real binary unchanged while recording its bytes outside Chromium's response cache.
    let binaryProof: unknown = null;
    await page.route(/\.wasm(?:\?.*)?$/, async (route) => { const response = await route.fetch(), bytes = await response.body(); expect([...bytes.subarray(0, 4)]).toEqual([0, 97, 115, 109]); binaryProof = { url: route.request().url(), bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex') }; await route.fulfill({ response, body: bytes }); });
    await page.goto('./#editor');
    await ready(page);
    await page.getByRole('button', { name: 'New project', exact: true }).click();
    await ready(page);
    expect((await document(page)).equipment).toHaveLength(0);
    const fan = await add(page, 'equipment', 'Fan', 'Fan', 'equipment');
    await declareOpenEnds(page, fan);
    const measured = [await property(page, 'Fan', 'Heating temperature'), await property(page, 'Fan', 'Cooling temperature')];
    const valves = [];
    for (const name of ['Heating valve', 'Cooling valve']) {
        const valve = await add(page, 'equipment', 'Valve', 'Valve', 'equipment');
        await declareOpenEnds(page, valve);
        await record(page, 'Valve');
        const input = page.getByRole('complementary', { name: 'Selection inspector' }).getByRole('textbox', { name: 'Name', exact: true });
        await input.fill(name);
        await input.press('Tab');
        await ready(page);
        valves.push({ id: valve.id, command: await property(page, name, `${name} command`, true), name });
    }
    const loops = [];
    for (let i = 0; i < 2; i++) {
        await record(page, 'Fan');
        const constant = await add(page, 'controls', 'Reals.Sources.Constant', 'Constant', 'functionBlocks');
        const value = page.locator('.control-parameters').getByRole('spinbutton', { name: 'k real', exact: true });
        await value.fill('21');
        await value.press('Tab');
        await ready(page);
        const pid = await add(page, 'controls', 'CDL.Reals.PID', 'PID', 'functionBlocks');
        const parameters = page.locator('.control-parameters');
        await parameters.getByRole('combobox', { name: 'controllerType enumeration', exact: true }).selectOption('P');
        await ready(page);
        await parameters.getByRole('spinbutton', { name: 'k real', exact: true }).fill('0.1');
        await parameters.getByRole('spinbutton', { name: 'k real', exact: true }).press('Tab');
        await ready(page);
        await parameters.getByRole('combobox', { name: 'reverseActing boolean', exact: true }).selectOption(i === 0 ? 'true' : 'false');
        await ready(page);
        await drag(page, connector(constant.id, 'y'), connector(pid.id, 'u_s'));
        await ready(page);
        await bind(page, pid.id, 'u_m', fan.id, `${i === 0 ? 'Heating' : 'Cooling'} temperature · ${fan.id}`);
        await bind(page, pid.id, 'y', valves[i].id, `${valves[i].name} command · ${valves[i].id}`);
        loops.push({ constant: constant.id, pid: pid.id });
    }
    const nativeInstances = await page.locator('.control-node').evaluateAll(nodes => Object.fromEntries(nodes.map(node => [(node as HTMLElement).dataset.target, (node as HTMLElement).dataset.cdlInstance])));
    const authored = await document(page);
    expect(authored.equipment.flatMap((item: {ports: {isBoundary?: boolean}[]}) => item.ports).every((port: {isBoundary?: boolean}) => port.isBoundary === true)).toBe(true);
    expect(authored.functionBlocks).toHaveLength(4);
    expect(authored.functionWires).toHaveLength(2);
    for (let i = 0; i < 2; i++) {
        expect(authored.functionWires).toContainEqual(expect.objectContaining({ from: { functionId: loops[i].constant, port: 'y' }, to: { functionId: loops[i].pid, port: 'u_s' } }));
        expect(authored.functionBlocks.find((block: {
            id: string;
        }) => block.id === loops[i].pid).bindings).toEqual(expect.arrayContaining([{ port: 'u_m', property: measured[i] }, { port: 'y', property: valves[i].command }]));
    }
    await page.getByRole('button', { name: 'Compile model', exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Conforms to checked shapes', exact: true })).toBeVisible();
    const rdf = await download(page, 'Export S223 Turtle');
    for (const block of authored.functionBlocks)
        expect(rdf).toContain(`entity:${block.id}`);
    for (const property of [...measured, ...valves.map(valve => valve.command)])
        expect(rdf).toContain(`entity:${property}`);
    expect(rdf).toMatch(/s223:hasInput|standard223#hasInput/);
    expect(rdf).toMatch(/s223:hasOutput|standard223#hasOutput/);
    for (const loop of loops) {
        expect(rdf).toContain(`control-signal:${loop.constant}:f_y`);
        expect(rdf).toContain(`cdl-port:${loop.pid}:f_u_5fs`);
    }
    await page.getByRole('link',{name:'Generated',exact:true}).click();
    await expect(page.locator('.engine-banner')).toContainText('Generated views ready');
    const cxf = JSON.parse(await download(page, 'Download CXF JSON-LD'));
    expect(JSON.stringify(cxf).match(/Buildings.Controls.OBC.CDL.Reals.PID/g)).toHaveLength(2);
    for (const loop of loops) {
        const from = cxf['@graph'].find((node: any) => node['@id'].endsWith(`.instance.${nativeInstances[loop.constant]}.y`)), to = cxf['@graph'].find((node: any) => node['@id'].endsWith(`.instance.${nativeInstances[loop.pid]}.u_s`));
        expect(from['S231:isConnectedTo']).toEqual([{ '@id': to['@id'] }]);
    }
    const instanceIds = await page.locator('.binding-table tbody tr').evaluateAll(rows => rows.map(row => [...row.querySelectorAll('td')].map(cell => cell.textContent)));
    for (let i = 0; i < 2; i++)
        for (const property of [measured[i], valves[i].command])
            expect(instanceIds.some(row => row[0] === property && row[1] === loops[i].pid)).toBe(true);
    const modelica = await download(page, 'Download Modelica');
    expect((modelica.match(/connect\(/g) ?? []).length).toBeGreaterThanOrEqual(2);
    const runner = page.getByRole('article', { name: 'Standalone control execution' });
    await runner.getByRole('spinbutton', { name: 'Control steps', exact: true }).fill('3');
    const inputs = { [measured[0]]: [18, 20, 22].map(value => ({ type: 'real', value })), [measured[1]]: [25, 23, 20].map(value => ({ type: 'real', value })) };
    await runner.getByRole('textbox', { name: 'Typed input series JSON', exact: true }).fill(JSON.stringify(inputs));
    await runner.getByRole('button', { name: 'Run control sequence', exact: true }).click();
    await expect(runner.getByRole('status')).toHaveText('Control execution complete');
    const result = JSON.parse(await download(page, 'Download control results'));
    expect(result.diagnostics).toEqual([]);
    expect(result.result.samples).toHaveLength(3);
    for (const sample of result.result.samples)
        for (const property of [...measured, ...valves.map(valve => valve.command)])
            expect(sample.values[property]?.type).toBe('real');
    for (let i = 0; i < 2; i++)
        expect(result.result.samples.map((sample: any) => sample.values[valves[i].command].value)).toEqual([expect.closeTo(i === 0 ? .3 : .4, 6), expect.closeTo(i === 0 ? .1 : .2, 6), 0]);
    const folder = new URL('../../../verification/followups/b12-user-wired-two-loop/', import.meta.url);
    await mkdir(folder, { recursive: true });
    expect(binaryProof).not.toBeNull();
    await writeFile(new URL('binary.json', folder), JSON.stringify(binaryProof, null, 2));
    for (const [name, content] of [['project.json', JSON.stringify(authored, null, 2)], ['model.ttl', rdf], ['control.jsonld', JSON.stringify(cxf, null, 2)], ['control.mo', modelica], ['result.json', JSON.stringify(result, null, 2)]])
        await writeFile(new URL(name, folder), content);
    await page.screenshot({ path: fileURLToPath(new URL('execution.png', folder)), fullPage: true });
});
