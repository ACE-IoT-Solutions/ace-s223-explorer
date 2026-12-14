import { expect, test, type Page } from '@playwright/test';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
const repositoryPython=fileURLToPath(new URL('../../../.venv/bin/python',import.meta.url));
const oraclePython=process.env.S223_ORACLE_PYTHON??(existsSync(repositoryPython)?repositoryPython:'python3');
const ready = (page: Page) => expect(page.locator('.native-editor-status')).toHaveText('Editor ready');
async function download(page: Page, name: string) { const [file] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name, exact: true }).click()]); return readFile((await file.path())!, 'utf8'); }
async function document(page: Page) { await page.getByRole('button', { name: 'Project JSON', exact: true }).click(); const model = JSON.parse(await page.getByRole('textbox', { name: 'Project JSON', exact: true }).inputValue()); await page.getByRole('button', { name: 'Close dialog', exact: true }).click(); return model; }
async function importDocument(page: Page, model: unknown) { await page.getByRole('button', { name: 'Project JSON', exact: true }).click(); await page.getByRole('textbox', { name: 'Project JSON', exact: true }).fill(JSON.stringify(model)); await page.getByRole('button', { name: 'Import JSON', exact: true }).click(); await expect(page.getByRole('dialog')).toHaveCount(0); await ready(page); await page.getByRole('button', { name: 'Compile model', exact: true }).click(); await expect(page.getByRole('heading', { name: 'Conforms to checked shapes', exact: true })).toBeVisible(); }
async function generated(page: Page) { await page.getByRole('link',{name:'Generated',exact:true}).click(); await expect(page.locator('.engine-banner')).toContainText('Generated views ready'); await expect(page.getByRole('status').filter({ hasText: 'Operator display ready' })).toBeVisible(); await page.getByRole('button',{name:'Engineering P&ID',exact:true}).click(); return { svg: await download(page, 'Download SVG'), turtle: await page.getByLabel('Model Turtle graph', { exact: true }).textContent() }; }
test('A19 generated drawing ignores editor placement and waypoints but responds to actual RDF topology', async ({ page }) => {
    test.setTimeout(60000);
    let binaryProof: unknown = null;
    await page.route(/\.wasm(?:\?.*)?$/, async (route) => { const response = await route.fetch(), bytes = await response.body(); expect([...bytes.subarray(0, 4)]).toEqual([0, 97, 115, 109]); binaryProof = { url: route.request().url(), bytes: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex') }; await route.fulfill({ response, body: bytes }); });
    await page.goto('./#editor');
    await ready(page);
    const original = await document(page);
    const removedBaseline = original.connections.find((connection:any) => connection.id === 'c5');
    for (const endpoint of [removedBaseline.from, removedBaseline.to]) original.equipment.find((equipment:any) => equipment.id === endpoint.equipment).ports.find((port:any) => port.id === endpoint.port).isOptional = true;
    await importDocument(page, original);
    const before = await generated(page);
    const removedIri = `urn:pid:${original.project.id}:entity:c5`;
    await expect(page.locator(`.generated-svg .engineering-line[id="${removedIri}"]`)).toHaveCount(1);
    const layout = structuredClone(original);
    for (const [equipment, index] of layout.equipment.map((value: any, index: number) => [value, index]))
        equipment.layout = { x: equipment.layout.x * 2 + 1000 + (index % 3) * 130, y: equipment.layout.y * 1.7 - 900 + (index % 2) * 220 };
    for (const [index, connection] of layout.connections.entries())
        connection.route = [{ x: 4000 + index * 40, y: -1400 - index * 50 }, { x: 4200 + index * 40, y: -1400 - index * 50 }];
    for (const [index, block] of layout.functionBlocks.entries())
        block.layout = { x: 4000 + index * 400, y: 2000 };
    await page.getByRole('link',{name:'Editor',exact:true}).click();
    await importDocument(page, layout);
    const afterLayout = await generated(page);
    expect(afterLayout.svg).toBe(before.svg);

    const topology = structuredClone(layout);
    topology.connections = topology.connections.filter((connection: any) => connection.id !== 'c5');

    await page.getByRole('link',{name:'Editor',exact:true}).click();
    await importDocument(page, topology);
    const afterTopology = await generated(page);
    expect(afterTopology.svg).not.toBe(before.svg);

    await expect(page.locator(`.generated-svg .engineering-line[id="${removedIri}"]`)).toHaveCount(0);
    const folder = new URL('../../../verification/followups/a19-rdf-diagram-browser/', import.meta.url);
    await mkdir(folder, { recursive: true });
    for (const [name, value] of [['original-project.json', JSON.stringify(original, null, 2)], ['layout-project.json', JSON.stringify(layout, null, 2)], ['topology-project.json', JSON.stringify(topology, null, 2)], ['binary.json', JSON.stringify(binaryProof, null, 2)], ['original.svg', before.svg], ['layout.svg', afterLayout.svg], ['topology.svg', afterTopology.svg], ['original.ttl', before.turtle!], ['layout.ttl', afterLayout.turtle!], ['topology.ttl', afterTopology.turtle!]])
        await writeFile(new URL(name, folder), value);
    const graphs=JSON.parse(execFileSync(oraclePython,['-c',`import json,sys
from rdflib import Graph
from rdflib.compare import to_canonical_graph
print(json.dumps([sorted(' '.join(term.n3() for term in triple) for triple in to_canonical_graph(Graph().parse(path,format='turtle'))) for path in sys.argv[1:]]))`,...['original.ttl','layout.ttl','topology.ttl'].map(name=>fileURLToPath(new URL(name,folder)))],{encoding:'utf8'}));
    expect(graphs[1]).toEqual(graphs[0]);expect(graphs[2]).not.toEqual(graphs[0]);expect(graphs[0].some((triple:string)=>triple.includes(`<${removedIri}>`))).toBe(true);expect(graphs[2].some((triple:string)=>triple.includes(`<${removedIri}>`))).toBe(false);await writeFile(new URL('result.json',folder),JSON.stringify({scope:'Bounded reference with both c5 endpoints declared optional in every snapshot',layout:{sameCanonicalDefaultGraph:true,sameSvg:true},topology:{removedConnection:removedIri,changedCanonicalDefaultGraph:true,changedSvg:true,removedLineAbsent:true},defaultGraphTriples:graphs.map((graph:string[])=>graph.length)},null,2));
});
