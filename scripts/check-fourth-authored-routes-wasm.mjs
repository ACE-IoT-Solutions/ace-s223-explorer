// Public native geometry audit; no routing domain computation in JavaScript.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {createHash,webcrypto} from 'node:crypto';
import init,{editor_state} from '../web/pkg/s223_wasm.js';
const root=path.resolve(new URL('..',import.meta.url).pathname),folder=path.join(root,'verification/fourth-pass/simulation/routing-authored-layout');
const sha=b=>createHash('sha256').update(b).digest('hex');
const bytes=fs.readFileSync(path.join(root,'web/pkg/s223_wasm_bg.wasm'));globalThis.crypto??=webcrypto;await init({module_or_path:bytes});
const models=[];
for(const name of fs.readdirSync(path.join(root,'examples')).filter(n=>n.endsWith('.json'))){
 const source=fs.readFileSync(path.join(root,'examples',name),'utf8'),doc=JSON.parse(source);if(doc.schema!=='pid-project-v1')continue;
 const state=JSON.parse(editor_state(source,'null'));
 assert.ok(state.lines.every(l=>l.points.length>1),`${name}: physical route absent`);
 assert.ok(state.controls.wires.every(l=>l.points.length>1),`${name}: control route absent`);
 assert.equal(state.diagnostics.filter(d=>['RouteImpossible','ControlNodeOverlap'].includes(d.code)).length,0,name);
 models.push({file:name,sourceSha256:sha(source),physicalConnections:state.lines.length,controlWires:state.controls.wires.length});
}
assert.equal(models.length,14);
fs.writeFileSync(path.join(folder,'replay.json'),JSON.stringify({wasmSha256:sha(bytes),models,blockedPhysical:0,blockedControls:0,controlNodeOverlaps:0},null,2)+'\n');
console.log('All14 shipped authored models: complete native physical/control routes, zero overlaps');
