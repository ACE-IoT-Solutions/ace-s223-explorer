#!/usr/bin/env node
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const vendor = resolve(root, 'web/src/vendor/ace');
const manifest = JSON.parse(readFileSync(resolve(vendor, 'manifest.json'), 'utf8'));
const sibling = process.argv.includes('--upstream');
for (const file of manifest.files) {
  const digest = path => createHash('sha256').update(readFileSync(path)).digest('hex');
  if (digest(resolve(vendor, file.path)) !== file.sha256)
    throw new Error(`ACE shared source modified: ${file.path}. Refresh the upstream snapshot and manifest together.`);
  if (sibling && digest(resolve(root, '../ace-visual-system', file.source)) !== file.sha256)
    throw new Error(`ACE upstream drift: ${file.source}. Review and refresh the snapshot.`);
}
console.log(`ACE visual-system snapshot verified: ${manifest.files.length} exact source files${sibling ? ', including upstream comparison' : ''}.`);
