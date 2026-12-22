// Render the installed published WireLayer, then sample actual Chromium screenshots.
// No local routing or drawing implementation is substituted.
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {resolve,join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {createRequire} from 'node:module';
import {createHash} from 'node:crypto';
const root=resolve(import.meta.dirname,'../..');
const packages=resolve(process.env.S223_CDL_PACKAGE_ROOT??join(root,'web'));
const output=resolve(process.env.S223_CDL_VISUAL_OUTPUT??join(root,'target/cdl-012-visual'));
mkdirSync(output,{recursive:true});
const dependencies=createRequire(join(packages,'package.json'));
const web=createRequire(join(root,'web/package.json'));
const {createSSRApp,h}=await import(pathToFileURL(dependencies.resolve('vue')).href);
const {renderToString}=await import(pathToFileURL(dependencies.resolve('@vue/server-renderer')).href);
const {WireLayer}=await import(pathToFileURL(join(packages,'node_modules/@ace-iot/cdl-diagram-vue/dist/index.js')).href);
const {roundedWire,wireBridgeCrossings,signalColor}=await import(pathToFileURL(join(packages,'node_modules/@ace-iot/cdl-diagram/dist/index.js')).href);
const {chromium}=web('playwright');
const fixture=JSON.parse(readFileSync(new URL('./crossings.json',import.meta.url),'utf8'));
const scenes=fixture.cases.map(item=>{
 const visibleEdges=item.wires.map(wire=>({...wire,path:roundedWire(wire.points),x:wire.points.at(-1).x,y:wire.points.at(-1).y}));
 const bridges=wireBridgeCrossings(visibleEdges).map(({x,y,wireIndex})=>({x,y,source:visibleEdges[wireIndex].source,unit:visibleEdges[wireIndex].unit,color:signalColor(visibleEdges[wireIndex].unit)}));
 return {...item,scene:{width:400,height:240,visibleEdges,bridges}};
});
const browser=await chromium.launch({headless:true});
const checks=[],errors=[];
try{
 const page=await browser.newPage({viewport:{width:460,height:1000},deviceScaleFactor:1});
 page.on('pageerror',error=>errors.push(error.message));
 for(const theme of ['dark','light']){
  const background=theme==='dark'?'#171b24':'#ffffff';
  const html=await renderToString(createSSRApp({render:()=>h('main',scenes.map(item=>h('section',{'data-case':item.name},[h('h2',item.name),h(WireLayer,{scene:item.scene})])))}));
  await page.setContent(`<style>body{margin:0;background:${background};color:${theme==='dark'?'white':'black'};font:14px sans-serif}section{margin:12px;position:relative;height:295px}h2{margin:0 0 8px;font-size:16px}svg{display:block;background:${background};--cdl-background:${background}}</style>${html}`);
  const image=await page.screenshot({path:join(output,`${theme}.png`),fullPage:true});
  const samples=[];
  for(const item of scenes){
   const box=await page.locator(`[data-case="${item.name}"] svg`).boundingBox();
   for(const sample of item.samples)samples.push({...sample,case:item.name,x:Math.round(box.x+sample.x),y:Math.round(box.y+sample.y)});
  }
  const pixels=await page.evaluate(async({image,samples})=>{
   const bitmap=new Image();bitmap.src='data:image/png;base64,'+image;await bitmap.decode();
   const canvas=document.createElement('canvas');canvas.width=bitmap.width;canvas.height=bitmap.height;
   const context=canvas.getContext('2d');context.drawImage(bitmap,0,0);
   return samples.map(sample=>({...sample,rgb:[...context.getImageData(sample.x,sample.y,1,1).data].slice(0,3)}));
  },{image:image.toString('base64'),samples});
  for(const sample of pixels){
   // The published strokes use opacity .9. Require their actual blended color,
   // allowing only small rasterization rounding, rather than inspecting SVG markup.
   const color=signalColor(sample.unit),fg=[1,3,5].map(i=>parseInt(color.slice(i,i+2),16));
   const bg=[1,3,5].map(i=>parseInt(background.slice(i,i+2),16));
   const expected=fg.map((value,i)=>Math.round(.9*value+.1*bg[i]));
   const maximumError=Math.max(...sample.rgb.map((value,i)=>Math.abs(value-expected[i])));
   checks.push({...sample,theme,expected,maximumError,pass:maximumError<=8});
  }
 }
 const versions=Object.fromEntries(['cdl-diagram','cdl-diagram-vue'].map(name=>[name,JSON.parse(readFileSync(join(packages,`node_modules/@ace-iot/${name}/package.json`),'utf8')).version]));
 const result={status:checks.every(check=>check.pass)&&!errors.length?'pass':'fail',scope:'installed-shared-CDL-wire-pixel-regression',capturedAt:new Date().toISOString(),packages:versions,browser:browser.version(),fixtureSha256:createHash('sha256').update(readFileSync(new URL('./crossings.json',import.meta.url))).digest('hex'),method:'Server-render the actual published Vue WireLayer, render its SVG in Chromium, then sample full-page screenshot pixels. Checks cover horizontal continuity and vertical loop colors, shared-source overlap, nearby mixed-type crossings, multiple viewers and both themes. Existing application browser acceptance separately exercises live viewer interaction.',checks,errors,independentPhysicalValidation:false,humanLearningValidated:false,publishedVerification:false};
 writeFileSync(join(output,'result.json'),JSON.stringify(result,null,2)+'\n');
 console.log(`${result.status}: ${checks.filter(check=>check.pass).length}/${checks.length} pixel checks; packages ${JSON.stringify(versions)}`);
 if(result.status!=='pass')process.exitCode=1;
}finally{await browser.close()}
