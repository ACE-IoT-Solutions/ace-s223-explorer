import {expect,type Page} from '@playwright/test';
/** Measure rendered screen positions independently of the native routing implementation. */
export async function assertNativeAttachments(page:Page){
 const geometry=await page.locator('.native-canvas-svg').evaluate(svg=>{
  const point=(element:SVGGraphicsElement,x:number,y:number)=>{const p=new DOMPoint(x,y).matrixTransform(element.getScreenCTM()!);return{x:p.x,y:p.y}};
  const ports=[...svg.querySelectorAll<SVGGElement>('.native-port,.native-frame-port')].map(group=>{
   const circle=group.querySelector<SVGCircleElement>('circle')!,center=point(circle,circle.cx.baseVal.value,circle.cy.baseVal.value);
   const aliases=group.dataset.aliasEndpoints?JSON.parse(group.dataset.aliasEndpoints):[];
   return{...center,endpoints:[{equipment:group.dataset.endpointEquipment,port:group.dataset.endpointPort},...aliases]};
  });
  const cards=[...svg.querySelectorAll<SVGGElement>('.native-node')].map(node=>{
   const body=node.querySelector<SVGRectElement>('.symbol-body')!.getBoundingClientRect();
   return{id:node.dataset.target,body:{left:body.left,right:body.right,top:body.top,bottom:body.bottom},ports:[...node.querySelectorAll<SVGCircleElement>('.native-port>circle:first-child')].map(circle=>point(circle,circle.cx.baseVal.value,circle.cy.baseVal.value))};
  });
  const lines=[...svg.querySelectorAll<SVGGElement>('.native-connection')].map(group=>{
   const poly=group.querySelector<SVGPolylineElement>('.native-connection-path')!,points=[...poly.points].map(point=>({x:point.x,y:point.y}));
   const hit=group.querySelector<SVGPolylineElement>('.native-connection-hit')!;
   return{id:group.dataset.target,hitLength:hit.getTotalLength(),blocked:group.classList.contains('blocked'),points,ends:points.length?['from','to'].map((end,index)=>{const p=points.at(index===0?0:-1)!;return{...point(poly,p.x,p.y),equipment:group.dataset[`${end}Equipment`],port:group.dataset[`${end}Port`]}}):[]};
  });
  return{ports,cards,lines,routeErrors:Number(svg.closest<HTMLElement>('.native-canvas')!.dataset.routeErrorCount)};
 });
 expect(geometry.routeErrors).toBe(0);
 for(const card of geometry.cards)for(const port of card.ports){expect(port.y,card.id).toBeGreaterThan(card.body.top);expect(port.y,card.id).toBeLessThan(card.body.bottom);expect(Math.min(Math.abs(port.x-card.body.left),Math.abs(port.x-card.body.right)),card.id).toBeLessThan(.1)}
 for(const line of geometry.lines){expect(line.hitLength,`${line.id} pointer hit segment`).toBeGreaterThan(0);expect(line.blocked,line.id).toBe(false);expect(line.points.length,line.id).toBeGreaterThanOrEqual(2);for(let i=1;i<line.points.length;i++)expect(line.points[i-1].x===line.points[i].x||line.points[i-1].y===line.points[i].y,line.id).toBe(true);for(const end of line.ends)expect(geometry.ports.some(port=>port.endpoints.some((endpoint:{equipment:string;port:string})=>endpoint.equipment===end.equipment&&endpoint.port===end.port)&&Math.hypot(port.x-end.x,port.y-end.y)<.1),`${line.id} ${end.equipment}.${end.port}`).toBe(true)}
 return geometry;
}
export async function savedProject(page:Page){return page.evaluate(()=>JSON.parse(localStorage.getItem('ace-s223-project-v1')!))}
