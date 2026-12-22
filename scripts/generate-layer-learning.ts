import {pedagogyLessons,pedagogyLabs} from './pedagogy-review';
import {readFileSync,writeFileSync} from 'node:fs';
import {sourceLessons} from './lessons-source';
import {sourceLabs} from './labs-source';
import {reviewCurriculum} from './review-curriculum';
import {reviewLabs} from './review-labs';
import {layerCurriculum} from './layer-curriculum';
import {layerLabs,positiveLabConclusions} from '../web/src/data/labs-layers';
const lessons=pedagogyLessons(reviewCurriculum(layerCurriculum(sourceLessons)));
const labs=pedagogyLabs(reviewLabs([...sourceLabs.map(lab=>({...lab,steps:positiveLabConclusions[lab.id]?[...lab.steps.slice(0,-1),positiveLabConclusions[lab.id]!]:lab.steps})),...layerLabs]));
for(const [file,value] of [['lessons-v2.json',lessons],['labs-v2.json',labs]] as const){
 const path=new URL(`../web/src/data/${file}`,import.meta.url),text=JSON.stringify(value,null,2)+'\n';
 if(process.argv.includes('--check')){if(readFileSync(path,'utf8')!==text)throw Error(`Stale generated curriculum: ${file}`)}else writeFileSync(path,text);
}
console.log(`${process.argv.includes('--check')?'Checked':'Generated'} ${lessons.length} stable-ID lessons and ${labs.length} labs.`);
