import assert from 'node:assert/strict';
import test from 'node:test';
import protocol from '../../contracts/engine-protocol.json' with { type: 'json' };
import { assertEngineCompatibility } from '../src/lib/engine-compatibility';
test('actual generated protocol is accepted without interpreting project fields', () => {
  assert.doesNotThrow(() => assertEngineCompatibility({ ...protocol, generators: [] }));
});
test('pre-followup cached engine is rejected before it can report unknown project fields', () => {
  assert.throws(() => assertEngineCompatibility({ schema: 'pid-project-v1', validation: 'official-shacl-core-sparql-shacl-af' }), /EngineCompatibilityMismatch.*Reload/);
  assert.throws(() => assertEngineCompatibility({ ...protocol, projectContractFingerprint: 'older-project-contract' }), /EngineCompatibilityMismatch/);
  assert.throws(() => assertEngineCompatibility({ ...protocol, workerProtocolRevision: 0 }), /EngineCompatibilityMismatch/);
});
