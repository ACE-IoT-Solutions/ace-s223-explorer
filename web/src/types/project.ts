import type { Diagnostic, ImportResult as BaseImportResult, ProjectDocument } from '../../../contracts/generated';
import type { SemanticReport } from '../../../contracts/semantic-generated';
export type * from '../../../contracts/generated';

/** JSON response envelopes for the WASM operations, paired with generated project types. */
export interface CompileResult { document?:ProjectDocument|null; diagnostics: Diagnostic[]; turtle: string | null; dataset?: string | null; semanticConformance: string; semantic: SemanticReport | null }
export type ImportResult = BaseImportResult & { semantic: SemanticReport | null; semanticConformance: string; semanticError?: string }
export interface MigrationResult { document: ProjectDocument | null; diagnostics: Diagnostic[] }
export interface EngineCapabilities { schema: string; workerProtocolRevision: number; projectContractFingerprint: string; validation: string; semanticConformance: string; shaclSupported: string[]; shaclUnsupported: string[]; generators: string[]; simulation: boolean; simulationScope?: string }
