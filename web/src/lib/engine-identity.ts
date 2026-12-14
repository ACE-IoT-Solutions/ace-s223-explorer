import protocol from '../../../contracts/engine-protocol.json' with { type: 'json' };
import binary from '../../pkg/engine-build.json' with { type: 'json' };

/** Mechanical request/reply identity, independent of model semantics. */
export type EngineIdentity = typeof protocol & { wasmSha256: string };
export const expectedEngineIdentity: EngineIdentity = Object.freeze({ ...protocol, wasmSha256: binary.wasmSha256 });
const mismatch = 'EngineCompatibilityMismatch: Model engine update required. Reload this page. Saved models are preserved.';

/** Reject cached workers or binaries even when their Project schema is unchanged. */
export function assertWorkerIdentity(value: unknown, expected: EngineIdentity = expectedEngineIdentity): void {
  const actual = value && typeof value === 'object' ? value as Record<string, unknown> : {};
  if (!/^[a-f0-9]{64}$/.test(expected.wasmSha256)
    || actual.wasmSha256 !== expected.wasmSha256
    || actual.schema !== expected.schema
    || actual.workerProtocolRevision !== expected.workerProtocolRevision
    || actual.projectContractFingerprint !== expected.projectContractFingerprint) throw new Error(mismatch);
}
