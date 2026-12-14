<script setup lang="ts">
import {BlockSymbol} from '@ace-iot/cdl-diagram-vue';
import '@ace-iot/cdl-diagram-vue/style.css';
import {onUnmounted,ref} from 'vue';
import type {EditorControlDiagram,EditorControlNode,EditorControlPort,EditorOperation,EditorTarget} from '../../../../contracts/editor-generated';
import type {ControlEndpoint,Point} from '../../../../contracts/generated';
import {pointInWorld} from './native-canvas-camera';
import NativeRouteMarks from './NativeRouteMarks.vue';
const props=defineProps<{diagram:EditorControlDiagram;selection:EditorTarget|null;selections?:EditorTarget[];canGroupTranslate?:boolean;disabled?:boolean;showPhysicalBindings?:boolean}>();
const emit=defineEmits<{toggle:[target:EditorTarget];select:[target:EditorTarget];begin:[];preview:[operation:EditorOperation];commit:[operation:EditorOperation];cancel:[];bind:[port:EditorControlPort,owner:string|null]}>();
function portLines(port:EditorControlPort){return (port as EditorControlPort&{labelLines?:string[]}).labelLines??[port.label]}
function readOnly(node:EditorControlNode){return (node as EditorControlNode&{readOnly?:boolean}).readOnly??false}
function locked(id:string){return props.diagram.nodes.some(node=>node.target.id===id&&readOnly(node))}

type Gesture={kind:'move';node:EditorControlNode;start:Point;targets:EditorTarget[];moved:boolean}|{kind:'wire';port:EditorControlPort;start:Point;moved:boolean};
const cursor=ref<Point|null>(null),wireStart=ref<Point|null>(null);
let gesture:Gesture|null=null,svg:SVGSVGElement|null=null,world:SVGGElement|null=null;
function coordinate(event:PointerEvent){return world?pointInWorld(world,event.clientX,event.clientY):null}
function capture(event:PointerEvent){svg=(event.currentTarget as SVGElement).ownerSVGElement;world=svg?.querySelector('.native-world')??null;if(!svg||!world)return false;svg.setPointerCapture(event.pointerId);svg.addEventListener('pointermove',move);svg.addEventListener('pointerup',finish);svg.addEventListener('pointercancel',cancel);svg.addEventListener('keydown',escape);return true}
function cleanup(){svg?.removeEventListener('pointermove',move);svg?.removeEventListener('pointerup',finish);svg?.removeEventListener('pointercancel',cancel);svg?.removeEventListener('keydown',escape);gesture=null;cursor.value=null;wireStart.value=null}
function cancel(){cleanup();emit('cancel')}
function escape(event:KeyboardEvent){if(event.key==='Escape'&&gesture){event.preventDefault();event.stopPropagation();cancel()}}
function startNode(event:PointerEvent,node:EditorControlNode){event.stopPropagation();if(props.disabled||readOnly(node)){emit('select',node.target);return}if(event.button!==0||event.shiftKey)return;const included=(props.selections??[]).some(target=>same(target,node.target));const targets=included?props.selections!:[node.target];if(targets.some(target=>locked(target.id))||targets.length>1&&!props.canGroupTranslate)return;if(!capture(event))return;const start=coordinate(event);if(!start)return;if(!included)emit('select',node.target);emit('begin');gesture={kind:'move',node,start,targets,moved:false}}
function startPort(event:PointerEvent,port:EditorControlPort){event.stopPropagation();if(props.disabled||locked(port.endpoint.functionId)||event.button!==0||!capture(event))return;const start=coordinate(event);if(!start)return;emit('begin');gesture={kind:'wire',port,start,moved:false};wireStart.value=port.point;cursor.value=port.point}
function movement(node:EditorControlNode,start:Point,point:Point,targets:EditorTarget[]):EditorOperation{if(targets.length>1)return{op:'translate',ids:targets.map(target=>target.id),delta:{x:point.x-start.x,y:point.y-start.y},snap:false};return{op:'moveTo',id:node.target.id,point:{x:node.bounds.x+point.x-start.x,y:node.bounds.y+point.y-start.y},snap:false}}
function move(event:PointerEvent){if(!gesture)return;const point=coordinate(event);if(!point)return;gesture.moved ||= Math.hypot(point.x-gesture.start.x,point.y-gesture.start.y)>2;if(gesture.kind==='move'&&gesture.moved)emit('preview',movement(gesture.node,gesture.start,point,gesture.targets));else if(gesture.kind==='wire')cursor.value=point}
function finish(event:PointerEvent){
 if(!gesture)return;const active=gesture,point=coordinate(event);const element=document.elementFromPoint(event.clientX,event.clientY);cleanup();
 if(active.kind==='move'){if(active.moved&&point){emit('commit',movement(active.node,active.start,point,active.targets))}else{emit('cancel');emit('select',active.node.target)};return}
 const port=element?.closest<SVGElement>('[data-control-function][data-control-port]');
 if(active.moved&&port){const to:ControlEndpoint={functionId:port.dataset.controlFunction!,port:port.dataset.controlPort!};if(locked(to.functionId)){emit('cancel');return}emit('commit',{op:'wire',from:active.port.endpoint,to,property:null});return}
 emit('cancel');emit('bind',active.port,active.moved?element?.closest<SVGElement>('.native-node,.native-frame')?.dataset.target??null:null)
}
function keyNode(event:KeyboardEvent,node:EditorControlNode){
 if(event.key==='Enter'||event.key===' '){event.preventDefault();event.stopPropagation();if(event.shiftKey)emit('toggle',node.target);else emit('select',node.target)}
 if((props.disabled||readOnly(node))&&event.key!=='Enter'&&event.key!==' ')return;
 if(event.key==='Delete'||event.key==='Backspace'){event.preventDefault();event.stopPropagation();emit('commit',{op:'delete',target:node.target,cascade:event.shiftKey})}
 if(['ArrowLeft','ArrowRight','ArrowUp','ArrowDown'].includes(event.key)){event.preventDefault();event.stopPropagation();emit('commit',{op:'moveTo',id:node.target.id,point:{x:node.bounds.x+(event.key==='ArrowLeft'?-10:event.key==='ArrowRight'?10:0),y:node.bounds.y+(event.key==='ArrowUp'?-10:event.key==='ArrowDown'?10:0)},snap:false})}
}
function keyPort(event:KeyboardEvent,port:EditorControlPort){if(props.disabled||locked(port.endpoint.functionId))return;if(event.key==='Enter'||event.key===' '){event.preventDefault();event.stopPropagation();emit('bind',port,null)}}
function same(a:EditorTarget,b:EditorTarget){return a.kind===b.kind&&a.id===b.id&&a.owner===b.owner}
function selectNode(event:MouseEvent,node:EditorControlNode){if(event.shiftKey)emit('toggle',node.target);else if(event.detail===0)emit('select',node.target)}
function selected(node:EditorControlNode){return !!props.selection&&same(props.selection,node.target)||(props.selections??[]).some(target=>same(target,node.target))}
onUnmounted(cleanup);
</script>
<template>
 <g class="control-layer">
  <g v-for="binding in showPhysicalBindings ? diagram.bindings : []" :key="binding.id" class="control-property-binding" :data-property="binding.property" :data-location="binding.locationId"><path :d="binding.path"/><title>{{ binding.endpoint.functionId }} · {{ binding.endpoint.port }} · {{ binding.property }} at {{ binding.locationId }}</title></g>
  <g v-for="wire in diagram.wires" :key="wire.id" class="control-wire" :class="{selected:selection?.kind==='controlWire'&&selection.id===wire.id}" :data-target="wire.id" role="button" tabindex="0" :aria-label="`Control wire ${wire.id}, ${wire.from.functionId} ${wire.from.port} to ${wire.to.functionId} ${wire.to.port}`" @pointerdown.stop @click.stop="emit('select',{kind:'controlWire',id:wire.id,owner:null})" @keydown.enter.stop="emit('select',{kind:'controlWire',id:wire.id,owner:null})" @keydown.delete.stop.prevent="!disabled&&!locked(wire.from.functionId)&&!locked(wire.to.functionId)&&emit('commit',{op:'delete',target:{kind:'controlWire',id:wire.id,owner:null},cascade:false})"><path class="control-wire-hit" :d="wire.path"/><path class="control-wire-path" :d="wire.path"/><NativeRouteMarks :marks="wire.marks"/><title>{{ wire.sourceId }}</title></g>
  <g v-for="node in diagram.nodes" :key="node.target.id" class="control-node" :class="{selected:selected(node)}" :data-target="node.target.id" :data-cdl-instance="node.cdlInstanceId" :data-read-only="readOnly(node)" :transform="`translate(${node.bounds.x} ${node.bounds.y})`">
   <path class="control-block" :d="`M 12 0 H ${node.bounds.width-12} L ${node.bounds.width} 12 V ${node.bounds.height-12} L ${node.bounds.width-12} ${node.bounds.height} H 12 L 0 ${node.bounds.height-12} V 12 Z`" role="button" tabindex="0" :aria-label="`Control ${node.label}`" @pointerdown="startNode($event,node)" @click.stop="selectNode($event,node)" @keydown="keyNode($event,node)"/>
   <foreignObject x="10" y="5" width="36" height="36" pointer-events="none"><BlockSymbol :type="node.cdlId"/></foreignObject>
   <text class="control-title" x="52" y="20" pointer-events="none">{{node.blockType ?? node.label}}</text><text class="control-instance-name" x="52" y="37" pointer-events="none">{{node.label}}</text><text v-if="node.instrumentTag" class="control-instrument-tag" :x="node.bounds.width-16" y="20" text-anchor="end" pointer-events="none">{{node.instrumentTag}}</text><path class="control-divider" :d="`M 1 45 H ${node.bounds.width-1}`" pointer-events="none"/><title>{{ node.classIri }} · {{ node.sourceId }}</title>
   <g v-for="port in node.ports" :key="port.endpoint.port" class="control-port" :data-control-function="port.endpoint.functionId" :data-control-port="port.endpoint.port" :data-control-direction="port.direction" role="button" tabindex="0" :aria-label="`${node.label} ${port.label}, ${port.direction}, ${port.typeLabel}`" @pointerdown="startPort($event,port)" @click.stop @keydown="keyPort($event,port)">
    <rect :x="port.local.x-5" :y="port.local.y-5" width="10" height="10" rx="2" :class="{bound:port.boundProperty}"/><text :x="port.local.x+(port.direction==='input'?13:-13)" :y="port.local.y+4" :text-anchor="port.direction==='input'?'start':'end'"><tspan v-for="(line,index) in portLines(port)" :key="index" :x="port.local.x+(port.direction==='input'?13:-13)" :y="port.local.y+4+(index-(portLines(port).length-1)/2)*14">{{line}}</tspan></text><title>{{ port.typeLabel }}{{ port.boundProperty ? ` · ${port.boundProperty}` : '' }}</title>
   </g>
  </g>
  <path v-if="wireStart&&cursor" class="control-wire-preview" :d="`M ${wireStart.x} ${wireStart.y} L ${cursor.x} ${cursor.y}`" pointer-events="none"/>
 </g>
</template>
<style scoped>
.control-block{fill:var(--ace-bg-panel);stroke:var(--ace-secondary);stroke-width:1.5;cursor:move}.control-node.selected .control-block,.control-block:focus{stroke:var(--ace-primary-text);stroke-width:3;outline:none}.control-title{fill:var(--ace-text);font:600 14px var(--ace-font-body,system-ui)}.control-instance-name{fill:var(--ace-text-muted);font:12px var(--ace-font-body)}.control-instrument-tag{fill:var(--ace-text-muted);font:14px var(--ace-font-body)}.control-divider{stroke:var(--ace-border)}.control-port{cursor:crosshair;outline:none}.control-port rect{fill:var(--ace-bg);stroke:var(--ace-secondary);stroke-width:1.5}.control-port:focus rect{stroke-width:3}.control-port rect.bound{fill:var(--ace-secondary)}.control-port text{font:14px var(--ace-font-body,system-ui);fill:var(--ace-text-muted);pointer-events:none}.control-wire-path,.control-property-binding path,.control-wire-preview{fill:none;stroke:var(--ace-secondary);stroke-width:1.8}.control-property-binding path{stroke-dasharray:6 5;opacity:.7}.control-wire-hit{fill:none;stroke:transparent;stroke-width:15;cursor:pointer}.control-wire.selected .control-wire-path,.control-wire:focus .control-wire-path{stroke-width:3}.control-wire-preview{stroke-dasharray:4 4;opacity:.6}
</style>
