import assert from 'node:assert/strict';
import test from 'node:test';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import {createHash} from 'node:crypto';

test('public project schema remains generated from the Rust serialization contract', () => {
  execFileSync(process.execPath, ['scripts/generate-public-schema.mjs', '--check'], { cwd: new URL('../../', import.meta.url), stdio: 'pipe' });
  const schema = JSON.parse(readFileSync(new URL('../public/project-schema.json', import.meta.url), 'utf8'));
  assert.equal(schema.$ref, '#/$defs/ProjectDocument');
  assert.equal(schema.$defs.ProjectDocument.additionalProperties, false);
  assert.ok(schema.$defs.Port.properties.semanticRole);
  assert.ok(schema.$defs.Property.properties.setpoint);
});

test('public coverage remains a deterministic projection of the A13 report', () => {
  const coverage = JSON.parse(readFileSync(new URL('../public/supported-subset.json', import.meta.url), 'utf8'));
  const source = JSON.parse(readFileSync(new URL('../../verification/a13-catalog.json', import.meta.url), 'utf8'));
  assert.equal(coverage.sourcePath, 'verification/a13-catalog.json');
  for (const [key, value] of Object.entries(coverage)) {
    if (key !== 'sourcePath') assert.deepEqual(value, source[key], `Coverage drift: ${key}`);
  }
});

test('packaged published RDF is byte-identical to the pinned external source',()=>{
 const metadata=JSON.parse(readFileSync(new URL('../public/models/published-open223-vav.source.json',import.meta.url),'utf8'));
 const graph=readFileSync(new URL('../public/models/published-open223-vav.ttl',import.meta.url));
 assert.equal(createHash('sha256').update(graph).digest('hex'),metadata.sha256);
 assert.deepEqual(graph,readFileSync(new URL('../../verification/corpus/open223-g36-A-2.ttl',import.meta.url)));
 assert.match(metadata.source,/models\.open223\.info\/blob\/[a-f0-9]{40}/);
});
