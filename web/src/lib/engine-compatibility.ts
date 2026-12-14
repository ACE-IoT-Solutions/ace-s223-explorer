import protocol from '../../../contracts/engine-protocol.json' with { type: 'json' };
/** Reject stale cached engines before they receive a project document. */
export function assertEngineCompatibility(value: unknown): void {
  const actual = value && typeof value === 'object' ? value as Record<string, unknown> : {};
  if (actual.schema !== protocol.schema || actual.workerProtocolRevision !== protocol.workerProtocolRevision || actual.projectContractFingerprint !== protocol.projectContractFingerprint) {
    throw new Error('EngineCompatibilityMismatch: Model engine update required. Reload this page. If the problem persists, the site needs a matching engine update. Saved models are preserved.');
  }
}
