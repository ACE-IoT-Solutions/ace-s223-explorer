// Bind each frontend bundle to the exact WASM binary produced by its build.
import fs from 'node:fs';
import { createHash } from 'node:crypto';
const bytes = fs.readFileSync(new URL('../web/pkg/s223_wasm_bg.wasm', import.meta.url));
const identity = { wasmSha256: createHash('sha256').update(bytes).digest('hex'), bytes: bytes.length };
fs.writeFileSync(new URL('../web/pkg/engine-build.json', import.meta.url), JSON.stringify(identity, null, 2) + '\n');
console.log(`Recorded WASM build identity ${identity.wasmSha256}`);
