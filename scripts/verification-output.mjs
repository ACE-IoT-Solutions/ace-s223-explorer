// Optional dated output for local checks; CI's established default stays intact.
import {mkdirSync} from 'node:fs';
import {basename,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
const directory=process.env.S223_VERIFICATION_OUTPUT
 ? resolve(process.env.S223_VERIFICATION_OUTPUT)
 : fileURLToPath(new URL('../verification/',import.meta.url));
export function verificationFile(name){mkdirSync(directory,{recursive:true});return resolve(directory,basename(name));}
