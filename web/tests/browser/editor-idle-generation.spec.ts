import {test} from '@playwright/test';
// Use the current app preview; the test must not start a competing app server.
test.setTimeout(180000);
test('editor activity defers native work through a held drag and commits one final edit',async({page},info)=>{
 const errors:string[]=[];page.on('pageerror',error=>errors.push(error.message));
 await page.addInitScript(()=>{window.__jobs=[];window.__derivedPending=0;const post=Worker.prototype.postMessage;Worker.prototype.postMessage=function(message,...rest){window.__jobs.push({operation:message?.operation,time:performance.now()});if(!message?.operation?.startsWith('simulate_')){window.__derivedPending++;const done=event=>{if(event.data.id===message.id&&!('progress' in event.data)){window.__derivedPending--;this.removeEventListener('message',done)}};this.addEventListener('message',done)}return post.call(this,message,...rest)}});
 await page.goto('./#workspace/example/guideline36-two-zone?layer=hmi');
 await page.waitForFunction(()=>document.querySelector('.native-editor-status')?.textContent==='Editor ready',{timeout:120000});await page.waitForSelector('.graphics-panel .generated-svg svg',{timeout:120000});
 await page.getByRole('button',{name:'Fit model',exact:true}).click();
 const node=page.locator('.native-node .symbol-body').first();await node.scrollIntoViewIfNeeded();const box=await node.boundingBox();if(!box)throw Error('No editable node');
 const start={x:box.x+box.width*.5,y:box.y+box.height*.4};await page.mouse.move(start.x,start.y);await page.mouse.down();await page.mouse.move(start.x+14,start.y+9,{steps:5});await page.waitForTimeout(800);
 const before=await page.evaluate(()=>window.__jobs.length);await page.mouse.move(start.x+24,start.y+14,{steps:5});await page.waitForTimeout(800);
 const blocked=await page.evaluate(n=>window.__jobs.slice(n).filter(j=>['editor_operation','editor_state','compile_project','render_operator','generate_workspace_layer','generate_workspace_layers','default_layer_context'].includes(j.operation)),before);if(blocked.length)throw Error('Native work during drag: '+JSON.stringify(blocked));
 if(!await page.locator('[data-preview-target]').count())throw Error('Missing lightweight drag feedback '+JSON.stringify(await page.evaluate(()=>({status:document.querySelector('.native-editor-status')?.textContent,preview:document.querySelector('.native-placement-preview')?.outerHTML,canvas:document.querySelector('.native-canvas')?.getAttribute('aria-label'),jobs:window.__jobs.slice(-12),hit:document.elementFromPoint(800,700)?.outerHTML.slice(0,100)}))));
 await page.locator('.native-canvas').screenshot({path:info.outputPath('held-drag.png')});
 const editsBefore=await page.evaluate(()=>window.__jobs.filter(j=>j.operation==='editor_operation').length);
 await page.mouse.up();await page.waitForFunction(()=>!document.querySelector('[data-preview-target]')&&document.querySelector('.native-editor-status')?.textContent==='Editor ready');
 const editsAfter=await page.evaluate(()=>window.__jobs.filter(j=>j.operation==='editor_operation').length);if(editsAfter!==editsBefore+1)throw Error('Expected one final native edit, got '+(editsAfter-editsBefore));
 if(await page.locator('[data-preview-target]').count())throw Error('Placement preview remained after commit');
 if(!await page.locator('.native-canvas-svg').isVisible())throw Error('Canvas disappeared');
 if(errors.length)throw Error(errors.join('\n'));
});
