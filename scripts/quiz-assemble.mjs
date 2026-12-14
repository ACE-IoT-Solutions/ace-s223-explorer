import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const read=name=>JSON.parse(fs.readFileSync(path.join(root,'web/src/data',name),'utf8'));
const bank=[...read('questions-foundations.json'),...read('questions-applications.json')];
if(new Set(bank.map(q=>q.id)).size!==bank.length)throw new Error('Duplicate question IDs across authored modules');
const output='[\n'+bank.map(q=>'  '+JSON.stringify(q)).join(',\n')+'\n]\n';
const target=path.join(root,'web/src/data/questions.json');
if(process.argv.includes('--check')) {
 if(JSON.stringify(read('questions.json'))!==JSON.stringify(bank))throw new Error('Canonical questions differ from authored modules');
} else fs.writeFileSync(target,output);
console.log(`${process.argv.includes('--check')?'Checked':'Assembled'} ${bank.length} authored questions.`);
