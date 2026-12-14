import {shallowRef} from 'vue';
import type {EditorChoice} from '../../../contracts/editor-generated';
/** Presentation labels from the editor's existing native QUDT catalogue request. */
const labels=shallowRef<Record<string,string>>({});
export function registerUnitLabels(choices:EditorChoice[]){labels.value=Object.fromEntries(choices.flatMap(choice=>[[choice.value,choice.label],...(choice.sourceId?[[choice.sourceId,choice.label]]:[])]))}
export function nativeUnitLabel(iri:string){return labels.value[iri]??'Unit label unavailable'}
