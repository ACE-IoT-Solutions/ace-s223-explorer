// Separate-process cold measurements; no preparation occurs before the compile timer.
import fs from 'node:fs';
import { performance } from 'node:perf_hooks';
import { webcrypto, createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';
import { pathToFileURL, fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkg = resolve(process.argv[2] ?? `${root}/web/pkg`);
if (process.argv[3] !== 'single') {
  const runs = Array.from({ length: Number(process.argv[3] ?? 3) }, () => JSON.parse(execFileSync(process.execPath, [fileURLToPath(import.meta.url), pkg, 'single'], { encoding: 'utf8' })));
  console.log(JSON.stringify({ node: process.version, platform: process.platform, arch: process.arch, runs }, null, 2));
} else {
  globalThis.crypto ??= webcrypto;
  const engine = await import(pathToFileURL(`${pkg}/s223_wasm.js`));
  const bytes = fs.readFileSync(`${pkg}/s223_wasm_bg.wasm`);
  const initStart = performance.now();
  await engine.default({ module_or_path: bytes });
  const initializeMs = performance.now() - initStart;
  const project = fs.readFileSync(`${root}/examples/single-duct-vav.json`, 'utf8');
  const started = performance.now();
  const result = JSON.parse(engine.compile_project(project));
  const coldMs = performance.now() - started;
  if (!result.semantic?.conforms || !result.semantic.complete || result.semantic.issues.length) throw new Error('Reference validation failed');
  const warmStarted = performance.now();
  const warm = JSON.parse(engine.validate_turtle(result.semantic.assertedTurtle));
  const warmMs = performance.now() - warmStarted;
  if (!warm.semantic?.conforms || warm.semantic.issues.length) throw new Error('Warm validation failed');
  console.log(JSON.stringify({ initializeMs, coldMs, warmMs, inferred: result.semantic.inferredTurtle.trim().split('\n').length, wasmSha256: createHash('sha256').update(bytes).digest('hex') }));
}
