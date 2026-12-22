import type {LayerManifest} from '../../../contracts/artifacts-generated';
export const consumerIds=['hmi','brick','analytics','simulation','control'] as const;
export type ConsumerId=typeof consumerIds[number];
/** Retain each consumer's last completed baseline across partial native updates. */
export class LayerChangeTracker {
 private revision:number|undefined;
 private previous=new Map<string,{manifest:LayerManifest;fingerprint?:string;signature:string}>();
 changes:Partial<Record<ConsumerId,string>>={};
 dismiss(){this.changes={}}
 reset(){this.previous.clear();this.revision=undefined;this.dismiss()}
 record(layers:LayerManifest[],fingerprints:Record<string,string>={},revision?:number){
  if(revision!==undefined&&revision!==this.revision){this.changes={};this.revision=revision}
  for(const manifest of layers){
   if(manifest.pending||!consumerIds.includes(manifest.id as ConsumerId))continue;
   const id=manifest.id as ConsumerId,old=this.previous.get(id),fingerprint=fingerprints[id];
   const signature=JSON.stringify({consumed:manifest.consumed,coverage:manifest.coverage,context:manifest.addedContext,designerInputs:manifest.designerInputs,diagnostics:manifest.diagnostics});
   if(old&&(old.signature!==signature||(old.fingerprint&&fingerprint&&old.fingerprint!==fingerprint))){
    const names=new Map(old.manifest.consumed.map(item=>[item.iri,item.label]));
    const renamed=manifest.consumed.find(item=>names.has(item.iri)&&names.get(item.iri)!==item.label);
    const added=manifest.consumed.filter(item=>!names.has(item.iri)),removed=old.manifest.consumed.filter(item=>!manifest.consumed.some(next=>next.iri===item.iri));
    const missing=manifest.coverage.missing.length-old.manifest.coverage.missing.length;
    this.changes[id]=renamed?`${names.get(renamed.iri)} renamed to ${renamed.label}`:missing>0?`${missing} model prerequisite${missing===1?'':'s'} missing`:missing<0?`${-missing} model prerequisite${missing===-1?'':'s'} restored`:added.length||removed.length?`${added.length} model inputs added · ${removed.length} removed`:JSON.stringify(old.manifest.addedContext)!==JSON.stringify(manifest.addedContext)?'Calculation settings changed':'Bindings or generated output changed';
   }
   this.previous.set(id,{manifest:structuredClone(manifest),signature,fingerprint:fingerprint??old?.fingerprint});
  }
  return {...this.changes};
 }
}
