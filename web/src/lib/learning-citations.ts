import { sourceCatalog } from '../data/sources';
/** Copy source records for instructional content; no model semantics are interpreted. */
export const lessonSources = (...ids: string[]) => ids.map(id => ({ ...sourceCatalog[id] }));
