import {chromium} from '@playwright/test';
import fs from 'node:fs/promises';
const port=process.argv[2]??'4183',name=process.argv[3]??'baseline';
const browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1440,height:900}});
await page.addInitScript(()=>{
 const WorkerBase=window.Worker;window.__engineTimings=[];window.__milestones={};
 window.Worker=class extends WorkerBase{constructor(...args){super(...args);this.jobs=new Map();this.addEventListener('message',event=>{const job=this.jobs.get(event.data.id);if(job&&!('progress' in event.data)){job.end=performance.now();job.duration=job.end-job.start;job.error=event.data.error??null}})}postMessage(value,...args){if(value.operation){const job={operation:value.operation,start:performance.now()};this.jobs.set(value.id,job);window.__engineTimings.push(job)}super.postMessage(value,...args)}};
 const ready=new MutationObserver(()=>{for(const [key,selector] of Object.entries({editor:'.native-editor-status',hmi:'.graphics-panel .generated-svg svg',reading:'.spatial-reading[data-quality="good"]'})){const node=document.querySelector(selector);if(node&&!window.__milestones[key]&&(key!=='editor'||node.textContent==='Editor ready')){window.__milestones[key]=performance.now();if(key==='editor')window.__milestones.modelVisible=window.__milestones[key]}if(!window.__milestones.checksComplete&&document.querySelector('.canvas-status')?.textContent?.includes('Compiler ready'))window.__milestones.checksComplete=performance.now()}});ready.observe(document,{subtree:true,childList:true,characterData:true});
});
const errors=[];page.on('pageerror',error=>errors.push(error.message));
await page.goto(`http://127.0.0.1:${port}/#workspace/example/guideline36-two-zone?layer=hmi`);
await page.waitForFunction(()=>document.querySelector('.spatial-reading[data-quality="good"]'),{},{timeout:210000}).catch(()=>{});
const result=await page.evaluate(()=>({milestones:window.__milestones,operations:window.__engineTimings,status:[...document.querySelectorAll('[role=status]')].map(n=>n.textContent),bounds:[...document.querySelectorAll('.native-canvas,.generated-svg')].map(n=>({class:n.className,height:n.getBoundingClientRect().height,width:n.getBoundingClientRect().width}))}));
await page.screenshot({path:`../verification/sixth-pass/web/${name}.png`,fullPage:true});
await fs.writeFile(`../verification/sixth-pass/web/${name}.json`,JSON.stringify({...result,errors},null,2));await browser.close();console.log(JSON.stringify({...result,errors},null,2));
