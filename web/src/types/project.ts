import type { Diagnostic, ProjectDocument } from '../../../contracts/generated';
export type * from '../../../contracts/generated';

/** JSON response envelopes for the WASM operations, paired with generated project types. */
export interface CompileResult { diagnostics: Diagnostic[]; turtle: string | null; semanticConformance: string }
export interface MigrationResult { document: ProjectDocument | null; diagnostics: Diagnostic[] }
export interface EngineCapabilities { schema: string; validation: string; semanticConformance: string; shaclSupported: string[]; shaclUnsupported: string[]; generators: string[]; simulation: boolean; simulationScope?: string }
