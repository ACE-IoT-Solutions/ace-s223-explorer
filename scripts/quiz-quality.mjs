import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');

/** Exact binomial upper tail P(X>=k), without a normal approximation. */
export function binomialUpperTail(n,k,p=.25) {
  if(!Number.isInteger(n)||n<0||!Number.isInteger(k)||k<0||p<0||p>1) throw new Error('Invalid binomial parameters');
  if(k===0)return 1;
  if(k>n||p===0)return 0;
  if(p===1)return 1;
  let sum=0;
  for(let successes=k;successes<=n;successes++) {
    const r=Math.min(successes,n-successes);
    let logChoose=0;
    for(let j=1;j<=r;j++)logChoose+=Math.log(n-r+j)-Math.log(j);
    sum+=Math.exp(logChoose+successes*Math.log(p)+(n-successes)*Math.log1p(-p));
  }
  return Math.min(1,sum);
}

export function answerLengthMetrics(bank) {
  let longest=0,shortest=0,tiedLongest=0,longestEligible=0,shortestEligible=0;
  const keyRankCounts={1:0,2:0,3:0,4:0,tied:0};
  for(const q of bank) {
    const lengths=q.choices.map(value=>value.trim().length);
    const key=lengths[q.correctIndex], minimum=Math.min(...lengths),maximum=Math.max(...lengths);
    const uniqueMin=lengths.filter(value=>value===minimum).length===1;
    const uniqueMax=lengths.filter(value=>value===maximum).length===1;
    if(uniqueMin)shortestEligible++;
    if(uniqueMax)longestEligible++;
    if(uniqueMin&&key===minimum)shortest++;
    if(uniqueMax&&key===maximum)longest++;
    if(key===maximum)tiedLongest++;
    if(lengths.filter(value=>value===key).length>1)keyRankCounts.tied++;
    else keyRankCounts[1+lengths.filter(value=>value<key).length]++;
  }
  return {total:bank.length,strictLongest:longest,strictShortest:shortest,longestIncludingTies:tiedLongest,
    strictLongestFraction:longest/bank.length,strictShortestFraction:shortest/bank.length,
    longestEligible,shortestEligible,
    strictLongestEligibleFraction:longestEligible?longest/longestEligible:0,
    strictShortestEligibleFraction:shortestEligible?shortest/shortestEligible:0,
    longestUpperTailP:binomialUpperTail(longestEligible,longest),
    shortestUpperTailP:binomialUpperTail(shortestEligible,shortest),keyRankCounts};
}

export function lengthCueFailures(metrics) {
  const failures=[];
  for(const extreme of ['Longest','Shortest']) {
    if(metrics[`strict${extreme}EligibleFraction`]>.35)failures.push(`${extreme.toLowerCase()} key fraction exceeds 35% of eligible unique-extreme questions`);
    if(metrics[`${extreme.toLowerCase()}UpperTailP`]<.01)failures.push(`${extreme.toLowerCase()} keys are enriched: exact one-sided binomial p<.01 (null .25)`);
  }
  return failures;
}

/** Exact conditional cue test: each question contributes its marked-choice fraction. */
export function choiceCueMetrics(bank, marked) {
  let distribution=[1], eligible=0, keyed=0, markedKeys=0, markedDistractors=0;
  for(const q of bank) {
    const flags=q.choices.map(marked), count=flags.filter(Boolean).length;
    markedKeys+=Number(flags[q.correctIndex]);
    markedDistractors+=count-Number(flags[q.correctIndex]);
    if(count===0||count===flags.length)continue;
    eligible++; keyed+=Number(flags[q.correctIndex]);
    const p=count/flags.length, next=Array(distribution.length+1).fill(0);
    distribution.forEach((probability,k)=>{next[k]+=probability*(1-p);next[k+1]+=probability*p;});
    distribution=next;
  }
  return {total:bank.length,eligible,keyed,markedKeys,markedDistractors,
    lowerTailP:Math.min(1,distribution.slice(0,keyed+1).reduce((a,b)=>a+b,0)),
    upperTailP:Math.min(1,distribution.slice(keyed).reduce((a,b)=>a+b,0))};
}

export function absoluteWordMetrics(bank) {
  const words=new Set(['only','every','all','must','any','always','never']);
  return choiceCueMetrics(bank,text=>(text.toLowerCase().match(/[a-z]+(?:-[a-z]+)*/g)||[]).some(word=>words.has(word)));
}

/** C13 review cues are measured conditionally, not prohibited vocabulary. */
export function omissionWordMetrics(bank) {
  return choiceCueMetrics(bank,text=>/\b(?:without|automatically|solely|alone|independent|merely|blindly)\b/i.test(text));
}
export function displayWordMetrics(bank) {
  return choiceCueMetrics(bank,text=>/\b(?:labels?|diagrams?|geometry|palette|plots?|namespaces?|insertion|colou?rs?|icons?)\b/i.test(text));
}

export function absoluteWordCueFailures(metrics) {
  const failures=[];
  if(metrics.lowerTailP<.01)failures.push('absolute words disproportionately identify distractors: exact conditional lower-tail p<.01');
  if(metrics.upperTailP<.01)failures.push('absolute words disproportionately identify keys: exact conditional upper-tail p<.01');
  return failures;
}

if(process.argv[1]&&path.resolve(process.argv[1])===fileURLToPath(import.meta.url)) {
  const bank=JSON.parse(fs.readFileSync(path.join(root,'web/src/data/questions.json'),'utf8'));
  const metrics=answerLengthMetrics(bank);
  const absolutes=absoluteWordMetrics(bank);
  const omissions=omissionWordMetrics(bank), display=displayWordMetrics(bank);
  console.log(JSON.stringify({length:metrics,absoluteWords:absolutes,omissionWords:omissions,displayWords:display},null,2));
  if(process.argv.includes('--check')) {
    const failures=[...lengthCueFailures(metrics),...absoluteWordCueFailures(absolutes),...absoluteWordCueFailures(omissions).map(reason=>`omission cue: ${reason}`),...absoluteWordCueFailures(display).map(reason=>`display cue: ${reason}`)];
    if(failures.length)throw new Error(`Answer wording cues the key: ${failures.join('; ')}. Rewrite substantive alternatives, not padding.`);
    if(bank.some(q=>!q.sectionIds?.length||!q.topic||!q.difficulty))throw new Error('Every question requires specific teaching sections, topic and difficulty.');
  }
}
