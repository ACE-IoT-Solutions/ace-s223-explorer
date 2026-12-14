import {ref} from 'vue';
/** Layer-only evaluation settings; editing these does not alter the authored graph. */
export const aparParameters=ref<Record<string,number|null>>({samplePeriodSeconds:15,smoothing:0.025996253574703254});
export const controlRequest=ref<import('../../../contracts/control-runtime-generated').ControlRunRequest|null>(null);
/** Explicit read-only sequence inspection mode, cleared on detachment. */
export const generatedControlOwner=ref<string|null>(null);
export type ModelContextValue=import('../../../contracts/generated').NumericDesignValue;
export const modelContextValues=ref<Record<string,ModelContextValue>>({});
