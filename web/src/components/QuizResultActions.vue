<script setup lang="ts">
import {computed,ref,useId} from 'vue';
import {AceButton,AceField} from '../vendor/ace';
import type {CompletedRoundReview} from '../lib/quiz-review';
import {practiceSummary} from '../lib/quiz-review';
const props=defineProps<{review:CompletedRoundReview}>();
const status=ref(''),exporting=ref(false),summaryId=useId();
const summary=computed(()=>practiceSummary(props.review));
function save(blob:Blob,name:string){const url=URL.createObjectURL(blob),anchor=document.createElement('a');anchor.href=url;anchor.download=name;anchor.click();setTimeout(()=>URL.revokeObjectURL(url),1000)}
function downloadResult(){save(new Blob([JSON.stringify(props.review,null,2)],{type:'application/json'}),'s223-practice-result.json');status.value='Completed result downloaded.'}
async function copySummary(){try{await navigator.clipboard.writeText(summary.value);status.value='Practice summary copied.'}catch{status.value='Clipboard access is unavailable. Select and copy the summary below.'}}
async function resultPng(){
  await document.fonts.ready;
  const canvas=document.createElement('canvas');canvas.width=1200;canvas.height=630;const context=canvas.getContext('2d');if(!context)throw new Error('Image export is unavailable.');
  const styles=getComputedStyle(document.documentElement),token=(name:string)=>styles.getPropertyValue(name).trim();
  context.fillStyle=token('--ace-bg-elevated');context.fillRect(0,0,1200,630);context.fillStyle=token('--ace-primary');context.fillRect(0,0,1200,12);
  context.fillStyle=token('--ace-secondary');context.font=`700 32px ${token('--ace-font-heading')}`;context.fillText('S223 EXPLORER',64,92);
  context.fillStyle=token('--ace-text');context.font=`700 52px ${token('--ace-font-heading')}`;context.fillText('Practice result',64,180);
  context.font=`700 110px ${token('--ace-font-heading')}`;context.fillText(`${props.review.score} / ${props.review.total}`,64,330);
  context.fillStyle=token('--ace-primary-text');context.font=`700 36px ${token('--ace-font-body')}`;context.fillText(`${props.review.percentage}% correct`,64,400);
  context.fillStyle=token('--ace-text-muted');context.font=`400 25px ${token('--ace-font-body')}`;context.fillText('ASHRAE Standard 223 learning round',64,490);context.fillText(`Completed ${props.review.completedAt.slice(0,10)} · Browser practice`,64,544);
  const blob=await new Promise<Blob>((resolve,reject)=>canvas.toBlob(value=>value?resolve(value):reject(new Error('Image export is unavailable.')),'image/png'));
  return blob;
}
async function exportImage(copy=false){exporting.value=true;status.value='Preparing result image…';try{if(copy&&(!navigator.clipboard?.write||typeof ClipboardItem==='undefined'))throw new Error('Image clipboard is unavailable. Download the PNG instead.');const blob=await resultPng();if(copy){await navigator.clipboard.write([new ClipboardItem({'image/png':blob})]);status.value='Practice result image copied.'}else{save(blob,'s223-practice-result.png');status.value='Practice result PNG downloaded.'}}catch(error){status.value=copy?'Image clipboard is unavailable. Download the PNG instead.':error instanceof Error?error.message:'Image export is unavailable.'}finally{exporting.value=false}}
</script>
<template>
 <section class="result-portability" aria-label="Save or share this practice result"><h3>Save or share this result</h3><p>The summary and downloads contain no email, consent record or receiver details.</p><div class="result-actions"><AceButton variant="secondary" @click="downloadResult">Download completed result</AceButton><AceButton variant="secondary" @click="copySummary">Copy practice summary</AceButton><AceButton variant="secondary" :disabled="exporting" @click="exportImage(true)">Copy result image</AceButton><AceButton variant="secondary" :loading="exporting" @click="exportImage()">Download result PNG</AceButton></div><AceField :for="summaryId" label="Practice result summary"><textarea :id="summaryId" :value="summary" readonly rows="3" /></AceField><p role="status">{{status}}</p></section>
</template>
<style scoped>
.result-portability{margin:1.5rem 0;min-width:0}.result-portability h3{font-size:1.2rem;margin:0 0 .7rem}.result-portability p{margin:.7rem 0;font-size:.9rem}.result-actions{display:flex;gap:.75rem;flex-wrap:wrap;margin:1rem 0}.result-actions :deep(.ace-button){white-space:normal;line-height:1.4}.result-portability textarea{min-height:7rem}
</style>
