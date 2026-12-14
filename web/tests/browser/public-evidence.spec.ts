import {createHash} from 'node:crypto';
import {get as httpGet} from 'node:http';
import {get as httpsGet} from 'node:https';
import {gunzipSync} from 'node:zlib';
async function encodedBody(url:string):Promise<Buffer>{return new Promise((resolve,reject)=>{const get=url.startsWith('https:')?httpsGet:httpGet;get(url,{headers:{'Accept-Encoding':'identity'}},response=>{if(response.statusCode!==200){response.resume();reject(new Error(`Encoded evidence HTTP ${response.statusCode}: ${url}`));return}const chunks:Buffer[]=[];response.on('data',chunk=>chunks.push(Buffer.from(chunk)));response.on('end',()=>resolve(Buffer.concat(chunks)));response.on('error',reject)}).on('error',reject)})}
import {expect,test} from '@playwright/test';

test('public independent evidence serves exact historical receipts with explicit limits and working claim links',async({page,request})=>{
 test.setTimeout(180000);
 await page.goto('./model-basis.html');
 await page.getByRole('link',{name:'captured evidence and SHA256 manifest',exact:true}).click();
 await expect(page.getByRole('heading',{name:'Captured independent evidence',exact:true})).toBeVisible();
 await expect(page.locator('main')).toContainText('Jena did not independently execute the AF rules');
 await expect(page.locator('main')).toContainText('not plant execution equivalence');
 const manifest=await(await request.get('./evidence/manifest.json')).json();
 expect(manifest.nativeCliSha256).toBe('cc3129aab618385a117504d9f957870fa572c3abf493d968daf80214f1dcfd85');
 expect(manifest.nativeWasmCheckpointSha256).toBe('657040aed91af34b5f49f5c7f3d038cbcc0eef372169b3fd597343e24e2cf7dc');
 expect(manifest.tools.jena.scope).toContain('not a second independent AF engine');
 expect(manifest.files).toHaveLength(629);
 expect(manifest.files.filter((file:{path:string})=>!file.path.startsWith('current-physics/'))).toHaveLength(461);
 expect(manifest.files.filter((file:{path:string})=>file.path.startsWith('current-physics/'))).toHaveLength(168);
 expect(manifest.currentIndependentPhysics.caseCount).toBe(8);expect(manifest.currentIndependentPhysics.targetC).toBe(13);expect(manifest.currentIndependentPhysics.unreachableTargetC).toBe(6);
 expect(manifest.currentIndependentPhysics.reference15sMaximumAllNodeErrorC).toBeCloseTo(0.4322175882,9);expect(manifest.currentIndependentPhysics.regulatedContinuousVsSampledMaximumErrorC).toBeCloseTo(2.82664398673,9);
 expect(manifest.currentIndependentPhysics.wasmReplay.cases).toBe(8);expect(manifest.currentIndependentPhysics.wasmReplay.allFullNativeTracesMatch).toBe(true);
 expect(manifest.independentPhysics.caseCount).toBe(8);expect(manifest.independentPhysics.reference15sMaximumAllNodeErrorC).toBeCloseTo(1.22077760045,9);expect(manifest.independentPhysics.regulatedContinuousVsSampledMaximumErrorC).toBeCloseTo(3.91437470777,9);expect(manifest.browserReproduction.wasmSha256).toBe('c31864c77357aa6cb800f6383bae8a37183e8d84add72b76f878ce80b197c6d0');
 await expect(page.getByRole('heading',{name:'Current13°C reference: independently executed balances',exact:true})).toBeVisible();
 await expect(page.locator('main')).toContainText('not exact transient agreement');
 const currentResult=await(await request.get('./evidence/current-physics/result.json')).json();expect(currentResult.caseCount).toBe(8);expect(currentResult.fullCaseSet).toBe(true);
 const wasmResult=await(await request.get('./evidence/current-physics/wasm/result.json')).json();expect(wasmResult.wasmSha256).toBe(manifest.currentIndependentPhysics.wasmReplay.wasmSha256);expect(wasmResult.independentResultSha256).toBe(createHash('sha256').update(await(await request.get('./evidence/current-physics/result.json')).body()).digest('hex'));
 await expect(page.locator('main')).toContainText('Transient trajectories are not identical');await expect(page.locator('main')).toContainText('Both models settle to 21');
 for(let index=0;index<manifest.files.length;index+=8){
  await Promise.all(manifest.files.slice(index,index+8).map(async(file:{path:string;sha256:string;bytes:number})=>{
   expect(file.path).not.toMatch(/(^|\/)\.\.|\.(wasm|zip|env|so|dylib|dll|exe)$/);
   const response=await request.get(`./evidence/${file.path}`);expect(response.ok(),file.path).toBe(true);
   const decoded=await response.body(),body=file.path.endsWith('.gz')?await encodedBody(response.url()):decoded;expect(body.length,file.path).toBe(file.bytes);expect(createHash('sha256').update(body).digest('hex'),file.path).toBe(file.sha256);if(file.path.endsWith('.gz')&&response.headers()['content-encoding']==='gzip')expect(decoded.equals(gunzipSync(body)),file.path).toBe(true);
  }));
 }
 const result=await(await request.get('./evidence/corpus/result.json')).json();expect(result.projectCount).toBe(12);expect(result.controlArtifactCount??result.controlsActuallyValidatedAndTranslated).toBe(10);
 for(const engine of ['topbraid','jena'])expect((await(await request.get(`./evidence/negative/${engine}/result.json`)).json()).conforms).toBe(false);
 const links=await page.locator('main a').evaluateAll(anchors=>anchors.map(anchor=>(anchor as HTMLAnchorElement).href));
 for(const link of links)expect((await request.get(link)).ok(),link).toBe(true);
 for(const theme of ['light','dark'] as const){await page.emulateMedia({colorScheme:theme});await expect(page.locator('html')).toHaveAttribute('data-ace-theme',theme);await page.setViewportSize({width:320,height:900});expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true)}
 await page.goto('./agent-guide.html');await expect(page.getByRole('link',{name:'independent-tool evidence index',exact:true})).toHaveAttribute('href','./evidence/index.html');
 const llms=await(await request.get('./llms.txt')).text();expect(llms).toContain('./evidence/corpus/matrix.json');expect(llms).toContain('not independent AF execution');
});
