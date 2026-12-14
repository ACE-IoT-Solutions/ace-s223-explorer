import {shallowRef} from 'vue';
import type {ServedZone} from '../../../contracts/g36-generated';
/** Exact serving paths supplied by the native recognizer; geometry stays in native editor lines. */
export const g36RequestPaths=shallowRef<ServedZone[]>([]);
