import assert from 'node:assert/strict';
import test from 'node:test';
import { assertWorkerIdentity, expectedEngineIdentity } from '../src/lib/engine-identity';

test('accepts only the exact binary implementation and protocol in both RPC directions', () => {
  assert.doesNotThrow(() => assertWorkerIdentity({ ...expectedEngineIdentity }));
  for (const stale of [
    undefined,
    { ...expectedEngineIdentity, wasmSha256: '0'.repeat(64) },
    { ...expectedEngineIdentity, workerProtocolRevision: expectedEngineIdentity.workerProtocolRevision - 1 },
    { ...expectedEngineIdentity, projectContractFingerprint: 'old-contract' },
  ]) assert.throws(() => assertWorkerIdentity(stale), /EngineCompatibilityMismatch.*Saved models are preserved/);
});

test('an implementation-only rebuild is incompatible despite identical Project schema', () => {
  const rebuilt = { ...expectedEngineIdentity, wasmSha256: 'a'.repeat(64) };
  assert.throws(() => assertWorkerIdentity(expectedEngineIdentity, rebuilt), /EngineCompatibilityMismatch/);
});
