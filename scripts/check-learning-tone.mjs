#!/usr/bin/env node
// Descriptive, reproducible copy audit; the reviewer decides whether the tone invites exploration.
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
const root=new URL('../',import.meta.url);
const read=path=>JSON.parse(readFileSync(new URL(path,root),'utf8'));
const lessons=read('web/src/data/lessons-v2.json'),labs=read('web/src/data/labs-v2.json');
const sentences=[...lessons.flatMap(lesson=>lesson.sections.flatMap(section=>section.body)),...labs.flatMap(lab=>lab.steps)].flatMap(text=>text.split(/(?<=[.!?])\s+/u)).filter(Boolean);
const negation=/\b(?:not|no|never|without|cannot|can't|don't|doesn't|isn't|aren't|won't)\b/iu;
const negative=sentences.filter(text=>negation.test(text));
const conclusions=labs.map(lab=>({id:lab.id,conclusion:lab.steps.at(-1),hasNegation:negation.test(lab.steps.at(-1))}));
const result={scope:'Descriptive sentence-regex and final-lab-step audit; no human acceptance or comparison with a differently measured baseline claimed',sentenceSplit:'(?<=[.!?])\\s+',negationRegex:negation.source,sentences:sentences.length,sentencesWithNegation:negative.length,fractionWithNegation:negative.length/sentences.length,labConclusions:conclusions,negativeLabConclusions:conclusions.filter(item=>item.hasNegation).length};
mkdirSync(new URL('verification/sixth-pass/learning/',root),{recursive:true});
writeFileSync(new URL('verification/sixth-pass/learning/tone.json',root),JSON.stringify(result,null,2)+'\n');
console.log(`Descriptive tone audit: ${negative.length}/${sentences.length} sentences with negation; ${result.negativeLabConclusions}/${conclusions.length} final lab steps with negation.`);
