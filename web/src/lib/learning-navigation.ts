import {ref} from 'vue';
import {lessonPresentationOrder} from '../data/layer-learning';
export const learningReturn=ref<{href:string;label:string}|null>(null);
export function readLearningReturn(value:string|null){
 if(!value||!/^learn\/(lesson-\d+(?:\/[\w-]+)?|lab\/lab-[\w-]+(?:\/step-\d+)?)$/.test(value))return null;
 const parts=value.split('/');
 if(parts[1]!=='lab'&&!lessonPresentationOrder.includes(parts[1]!))return null;
 return {href:`#${value}`,label:parts[1]==='lab'?`Back to lab${parts[3]?` · ${parts[3].replace('-',' ')}`:''}`:`Back to lesson ${lessonPresentationOrder.indexOf(parts[1]!)+1}`};
}
