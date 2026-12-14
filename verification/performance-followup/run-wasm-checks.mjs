// Run the existing required parity checks with their output isolated from review receipts.
import fs from 'node:fs';
import {execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
const root=new URL('../../',import.meta.url),out=new URL('wasm/',import.meta.url);
fs.mkdirSync(out,{recursive:true});
for(const [source,name] of [['check-wasm.mjs','reference'],['check-branched-wasm.mjs','branched']]){
 const target=new URL(`scripts/.performance-followup-${source}`,root);
 const body=fs.readFileSync(new URL(`scripts/${source}`,root),'utf8').replaceAll('../verification/','../verification/performance-followup/wasm/');
 try{
  fs.writeFileSync(target,body);
  const value=execFileSync(process.execPath,[fileURLToPath(target)],{cwd:fileURLToPath(root),encoding:'utf8',env:{...process.env,S223_NATIVE_CLI:process.env.S223_NATIVE_CLI??fileURLToPath(new URL('target/release/s223-cli',root))},maxBuffer:128*1024*1024});
  fs.writeFileSync(new URL(`${name}.json`,out),value);console.log(`${name}: passed`);
 }finally{fs.rmSync(target,{force:true})}
}
