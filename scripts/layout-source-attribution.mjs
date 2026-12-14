// Strict receipt attribution for coordinate-only authored-example edits.
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
const hash=b=>createHash('sha256').update(b).digest('hex');
function semanticData(source){
 const d=JSON.parse(source);
 for(const key of ['equipment','functionBlocks'])for(const e of d[key]??[])delete e.layout;
 for(const c of d.connections??[])delete c.route;
 return d;
}
export function sourceAttribution(root,file,nativeHash){
 const current=fs.readFileSync(path.join(root,file));const currentHash=hash(current);
 if(currentHash===nativeHash)return{file,nativeSha256:nativeHash,currentSha256:currentHash,unchanged:true};
 const folder=path.join(root,'verification/fourth-pass/simulation/routing-authored-layout');
 const proof=JSON.parse(fs.readFileSync(path.join(folder,'result.json'))),row=proof.changed.find(r=>r.file===file);
 assert.ok(row,`${file}: changed outside explicit authored-coordinate audit`);
 assert.equal(row.beforeSha256,nativeHash,`${file}: native source is not the audited predecessor`);
 assert.equal(row.currentSha256,currentHash,`${file}: current source differs from audited layout`);
 const before=fs.readFileSync(path.join(folder,'before',path.basename(file)));
 assert.equal(hash(before),nativeHash);assert.deepEqual(semanticData(before),semanticData(current),`${file}: non-coordinate source changed`);
 return{file,nativeSha256:nativeHash,currentSha256:currentHash,unchanged:false,onlyAuthoredCoordinatesChanged:true,layoutAuditSha256:hash(fs.readFileSync(path.join(folder,'result.json'))),artifactInvarianceSha256:hash(fs.readFileSync(path.join(folder,'artifact-invariance.json')))};
}
