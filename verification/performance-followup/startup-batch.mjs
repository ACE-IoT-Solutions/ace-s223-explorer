import {execFileSync} from 'node:child_process';
for(const [port,name,edit] of [['4190','baseline-1',true],['4191','candidate-1',true],['4190','baseline-2',false],['4191','candidate-2',false],['4190','baseline-3',false],['4191','candidate-3',false]]){
 console.log(execFileSync(process.execPath,[new URL('startup-probe.mjs',import.meta.url).pathname,port,name,...(edit?['--edit']:[])],{encoding:'utf8',maxBuffer:4*1024*1024}).trim());
}
