import type {Scene} from '../types/artifacts';
import type {OperatorOutput} from '../../../contracts/operator-generated';
export type InjectedFault=import('../../../contracts/artifacts-generated').InjectedFault;
/** Presentation-only overlays use native scene positions and native sampled readings. */
export function spatialOperator(scene:Scene,svg:string|null,output:OperatorOutput|null,faults:InjectedFault[]):string{
 const base=output?.spatialSvg||svg;if(!base)return'';const document=new DOMParser().parseFromString(base,'image/svg+xml'),root=document.documentElement,ns='http://www.w3.org/2000/svg';
 if(root.localName!=='svg')return'';

 if(output){
  const operator=new DOMParser().parseFromString(output.svg,'image/svg+xml'),style=document.createElementNS(ns,'style');
  style.textContent='.spatial-equipment.state-running{color:var(--ace-success-text);stroke:var(--ace-success-text)}.spatial-equipment.state-stopped{color:var(--ace-text-muted)}.spatial-equipment.state-unknown{color:var(--ace-text-subtle)}.spatial-equipment.state-running .equipment-mark{transform-box:fill-box;transform-origin:center;animation:spatial-spin 2s linear infinite}@keyframes spatial-spin{to{transform:rotate(360deg)}}@media(prefers-reduced-motion:reduce){.spatial-equipment.state-running .equipment-mark{animation:none}}';root.append(style);
  const decorated=new Set<string>();
  for(const status of operator.querySelectorAll<SVGGElement>('.operator-equipment[data-equipment-id]')){
   const id=status.dataset.equipmentId!;if(decorated.has(id))continue;decorated.add(id);const target=Array.from(root.querySelectorAll<SVGGraphicsElement>('[id]')).find(item=>item.id===id);if(!target)continue;
   const state=Array.from(status.classList).find(name=>name.startsWith('state-'));target.classList.add('operator-equipment','spatial-equipment');if(state)target.classList.add(state);target.dataset.equipmentId=id;
   const mark=target.querySelector('.pid-equipment-mark');if(mark){const group=document.createElementNS(ns,'g');group.setAttribute('class','equipment-mark');while(mark.firstChild)group.append(mark.firstChild);mark.append(group)}
  }
  for(const alarm of operator.querySelectorAll<SVGGElement>('.operator-apar-fault[data-handler-id]')){
   const id=alarm.dataset.handlerId!,frame=scene.groups.find(group=>group.id===id);if(!frame)continue;
   const group=document.createElementNS(ns,'g'),border=document.createElementNS(ns,'rect');group.setAttribute('class','operator-apar-fault');group.dataset.handlerId=id;
   for(const [name,value] of Object.entries({x:frame.x,y:frame.y,width:frame.width,height:frame.height}))border.setAttribute(name,String(value));border.setAttribute('rx','8');border.setAttribute('fill','none');border.setAttribute('stroke','var(--ace-danger-text)');border.setAttribute('stroke-width','3');border.setAttribute('pointer-events','none');group.append(border);root.append(group);
  }
 }

 for(const node of root.querySelectorAll<SVGGElement>('.spatial-reading[data-property-id]')){const fault=faults.find(f=>f.iri===node.dataset.propertyId),title=node.querySelector('title');if(fault&&title)title.textContent+=` · ${fault.description}`}
 return new XMLSerializer().serializeToString(root);
}

export function faultAwareOperatorSvg(svg:string,faults:InjectedFault[]):string{
 if(!faults.length)return svg;const document=new DOMParser().parseFromString(svg,'image/svg+xml');
 for(const node of document.querySelectorAll<SVGGElement>('.operator-reading[data-property-id]')){const fault=faults.find(item=>item.iri===node.dataset.propertyId);if(!fault)continue;node.dataset.quality='fault-injected';node.classList.add('quality-fault-injected');const quality=node.querySelector('.operator-quality');if(quality){quality.textContent='injected fault';quality.setAttribute('fill','var(--ace-danger-text)')}const title=node.querySelector('title');if(title)title.textContent=fault.description}
 return new XMLSerializer().serializeToString(document.documentElement);
}
