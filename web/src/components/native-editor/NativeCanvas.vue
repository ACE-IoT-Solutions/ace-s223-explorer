<script setup lang="ts">
import { computed, ref, watch, useId, onMounted, onUnmounted } from 'vue'
import {AceButton,AceNumberInput} from '../../vendor/ace'
import NativeRequestLayer from './NativeRequestLayer.vue'
import CanvasGrid from '../editor/CanvasGrid.vue'
import type { CreateOptions, EditorFrame, EditorNode, EditorOperation, EditorState, EditorTarget } from '../../../../contracts/editor-generated'
import type { BrickArtifact } from '../../types/artifacts'
import type { Endpoint, Point } from '../../types/project'
import { panFrom, pointInSvg, pointInWorld, viewBoxFor, zoomAt, type Camera } from './native-canvas-camera'

const props = defineProps<{ state: EditorState; previewOperation?:EditorOperation|null; selection: EditorTarget | null; selections?:EditorTarget[]; canGroupTranslate?:boolean; styles: string; busy?: boolean; brick?: BrickArtifact | null; controlView?: boolean; equipmentContext?:boolean }>()
const emit = defineEmits<{
  toggle:[target:EditorTarget]
  palette:[operation:EditorOperation]
  select: [target: EditorTarget | null]
  begin: []
  preview: [operation: EditorOperation]
  commit: [operation: EditorOperation]
  cancel: []
  undo: []
  redo: []
}>()

const zoomId = useId()
const svg = ref<SVGSVGElement | null>(null)
const world = ref<SVGGElement | null>(null)
const fitBounds = computed(() => {
 const physical=props.state.bounds,controls=props.state.controlBounds;
 if(!props.controlView||!controls)return physical;
 if(!props.equipmentContext)return controls;
 const x=Math.min(physical.x,controls.x),y=Math.min(physical.y,controls.y);
 return{x,y,width:Math.max(physical.x+physical.width,controls.x+controls.width)-x,height:Math.max(physical.y+physical.height,controls.y+controls.height)-y};
})
const camera = ref<Camera>({ viewBox: viewBoxFor(fitBounds.value), pan: { x: 0, y: 0 }, zoom: 1 })
const zoomPercent = computed(() => `${Math.round(camera.value.zoom * 100)}%`)
const semanticNode=computed(()=>props.state.nodes.find(node=>node.target.id===(props.selection?.owner??props.selection?.id))??null)
const showEquipment=computed(()=>!props.controlView||!!props.equipmentContext)
const drawingFrames = computed(() => [...props.state.frames].reverse())
const brickOutlines = computed(() => props.brick ? [...props.state.frames, ...props.state.nodes.filter(node => !node.hidden)].flatMap(item => { const entity = props.brick!.entities.find(entity => entity.sourceId === item.sourceId); return entity ? [{ target:item.target,bounds:item.bounds,entity }] : [] }) : [])

const lastValid = new Map<string, EditorState['lines'][number]>()
const routeKey = (line: EditorState['lines'][number]) => JSON.stringify([line.sourceId, line.from, line.to])
watch(() => props.state.lines, lines => {
  const active = new Set(lines.map(routeKey))
  for (const key of lastValid.keys()) if (!active.has(key)) lastValid.delete(key)
  for (const line of lines) if (line.points.length >= 2) lastValid.set(routeKey(line), line)
}, { immediate: true })
const displayLines = computed(() => props.state.lines.map(line => {
  if (line.points.length >= 2) return { ...line, blocked: false }
  const previous = lastValid.get(routeKey(line))
  return { ...line, points: previous?.points ?? [], marks: [], blocked: true }
}))
const blockedLines = computed(() => displayLines.value.filter(line => line.blocked))

// Reserve endpoint hit areas for the port controls beneath the line layer.
function lineHitPoints(points:Point[]) {
 if(points.length<2)return ''
 const values=points.map(point=>({...point}))
 for(const [index,next] of [[0,1],[values.length-1,values.length-2]]) {
  const a=values[index]!,b=values[next]!,length=Math.hypot(b.x-a.x,b.y-a.y),inset=Math.min(12,length/3)
  if(length){a.x+=(b.x-a.x)*inset/length;a.y+=(b.y-a.y)*inset/length}
 }
 return pathPoints(values)
}

const visibleNodes = computed(() => props.state.nodes.filter(node => !node.hidden))
// Placement feedback uses only the bounds already supplied by Rust. It does
// not predict containment, port locations or routes while the pointer is held.
const placementPreview = computed(() => {
 const op=props.previewOperation;
 if(!op || (op.op!=='translate' && op.op!=='moveTo'))return [];
 const items=[...props.state.nodes,...props.state.frames,...props.state.controls.nodes];
 return items.filter(item=>op.op==='translate'?op.ids.includes(item.target.id):item.target.id===op.id).map(item=>({
  id:item.target.id,label:item.label,bounds:{...item.bounds,
   x:op.op==='translate'?item.bounds.x+op.delta.x:op.point.x,
   y:op.op==='translate'?item.bounds.y+op.delta.y:op.point.y}
 }));
})
const waypointPreview=computed(()=>props.previewOperation?.op==='waypoint'?props.previewOperation.point:null)
const wireCursor = ref<Point | null>(null)
type Gesture =
  | { kind: 'pan'; pointer: number; origin: Point; pan: Point }
  | { kind: 'move'; pointer: number; origin: Point; target: EditorTarget; moved: boolean; operation: EditorOperation | null }
  | { kind: 'waypoint'; pointer:number; id:string; index:number }
  | { kind: 'wire'; pointer: number; origin: Point; endpoint: Endpoint; moved: boolean }
const gesture = ref<Gesture | null>(null)

function targetEqual(a: EditorTarget, b: EditorTarget | null) {
  return !!b && a.kind === b.kind && a.id === b.id && a.owner === b.owner
}
function selected(target: EditorTarget) {
 if(targetEqual(target,props.selection)||(props.selections??[]).some(item=>targetEqual(item,target)))return true
 const entity=props.state.entities.find(entity=>targetEqual(entity.target,props.selection))
 return entity?.focus===target.id
}
function endpointTarget(endpoint: Endpoint): EditorTarget { return { kind: 'port', id: endpoint.port, owner: endpoint.equipment } }
function pointerWorld(event: PointerEvent): Point | null {
  return world.value ? pointInWorld(world.value, event.clientX, event.clientY) : null
}
function pointerSvg(event: PointerEvent): Point | null {
  return svg.value ? pointInSvg(svg.value, event.clientX, event.clientY) : null
}
function translate(target: EditorTarget, start: Point, point: Point): EditorOperation {
  return { op: 'translate', ids: (props.selections?.some(item=>targetEqual(item,target))?props.selections:[target]).map(item=>item.id), delta: { x: point.x - start.x, y: point.y - start.y }, snap: false }
}
function capture(event: PointerEvent) {
  if (svg.value?.setPointerCapture) svg.value.setPointerCapture(event.pointerId)
}
function startMove(event: PointerEvent, target: EditorTarget) {
  event.stopPropagation()
  if (props.busy || event.button !== 0 || event.shiftKey) return
  if((props.selections?.length??0)>1&&props.selections?.some(item=>targetEqual(item,target))&&!props.canGroupTranslate)return
  const origin = pointerWorld(event)
  if (!origin) return
  if(!(props.selections??[]).some(item=>targetEqual(item,target)))emit('select',target)
  emit('begin')
  capture(event)
  gesture.value = { kind: 'move', pointer: event.pointerId, origin, target, moved: false, operation: null }
}
function startWire(event: PointerEvent, endpoint: Endpoint) {
  event.stopPropagation()
  if (props.busy || event.button !== 0) return
  const origin = pointerWorld(event)
  if (!origin) return
  emit('begin')
  capture(event)
  gesture.value = { kind: 'wire', pointer: event.pointerId, origin, endpoint, moved: false }
  wireCursor.value = origin
}
function beginPan(event: PointerEvent) {
  if (props.busy || event.button !== 0) return
  const origin = pointerSvg(event)
  if (!origin) return
  capture(event)
  gesture.value = { kind: 'pan', pointer: event.pointerId, origin, pan: { ...camera.value.pan } }
}
function pointerMove(event: PointerEvent) {
  if (!gesture.value || gesture.value.pointer !== event.pointerId) return
  if (gesture.value.kind === 'pan') {
    const point = pointerSvg(event)
    if (point) camera.value = panFrom({ ...camera.value, pan: gesture.value.pan }, gesture.value.origin, point)
    return
  }
  const point = pointerWorld(event)
  if (!point) return
  if (gesture.value.kind === 'waypoint') { emit('preview',{op:'waypoint',id:gesture.value.id,index:gesture.value.index,point}); return }
  const dx = point.x - gesture.value.origin.x, dy = point.y - gesture.value.origin.y
  if (gesture.value.kind === 'wire') {
    gesture.value.moved ||= Math.hypot(dx, dy) > 2
    wireCursor.value = point
    return
  }
  gesture.value.moved ||= Math.hypot(dx, dy) > 2
  if (gesture.value.moved) {
    gesture.value.operation = translate(gesture.value.target, gesture.value.origin, point)
    emit('preview', gesture.value.operation)
  }
}
function createConnection(from: Endpoint, to: Endpoint): EditorOperation {
  const options: CreateOptions = { id: null, template: null, owner: null, name: null, point: null, from, to, location: null, reference: null, observes: null, implementation: null, members: [], boundaries: [], assembly: null }
  return { op: 'create', kind: 'connection', options }
}
function endpointAt(event: PointerEvent): Endpoint | null {
  const element = document.elementFromPoint(event.clientX, event.clientY)?.closest<SVGElement>('[data-endpoint-equipment][data-endpoint-port]')
  if (!element) return null
  return { equipment: element.dataset.endpointEquipment!, port: element.dataset.endpointPort! }
}
function finish(event: PointerEvent, cancelled = false) {
  if (!gesture.value || gesture.value.pointer !== event.pointerId) return
  const active = gesture.value
  gesture.value = null
  wireCursor.value = null
  if (active.kind === 'pan') {
    if (!cancelled && Math.abs(camera.value.pan.x - active.pan.x) + Math.abs(camera.value.pan.y - active.pan.y) < 1) emit('select', null)
    return
  }
  if (cancelled) { emit('cancel'); return }
  if (active.kind === 'waypoint') { const point=pointerWorld(event); if(point)emit('commit',{op:'waypoint',id:active.id,index:active.index,point}); else emit('cancel'); return }
  if (active.kind === 'move') {
    const point = pointerWorld(event)
    if (point && active.moved) {emit('commit', translate(active.target, active.origin, point))}
    else { emit('cancel'); emit('select', active.target) }
    return
  }
  const target = endpointAt(event)
  if (active.moved && target) emit('commit', createConnection(active.endpoint, target))
  else { emit('cancel'); emit('select', endpointTarget(active.endpoint)) }
}
function selectTarget(event: PointerEvent, target: EditorTarget) { event.stopPropagation();if (!gesture.value) {if(event.shiftKey)emit('toggle',target);else if(event.detail===0)emit('select', target)} }
function onWheel(event: WheelEvent) {
  if (!svg.value || props.busy) return
  camera.value = zoomAt(camera.value, svg.value, event.clientX, event.clientY, event.deltaY < 0 ? 1.08 : 0.92,{min:.05,max:4})
}
function fitBoundsTo(bounds:{x:number;y:number;width:number;height:number}){
 if(!svg.value)return
 const box=svg.value.viewBox.baseVal,zoom=Math.max(.05,Math.min(1,(box.width-64)/(bounds.width||1),(box.height-64)/(bounds.height||1)))
 camera.value={viewBox:camera.value.viewBox,zoom,pan:{x:box.x+box.width/2-(bounds.x+bounds.width/2)*zoom,y:box.y+box.height/2-(bounds.y+bounds.height/2)*zoom}}
}
function nativeSize(){if(!svg.value)return;const box=svg.value.getBoundingClientRect();camera.value={viewBox:`${fitBounds.value.x-24} ${fitBounds.value.y-24} ${Math.max(1,box.width)} ${Math.max(1,box.height)}`,pan:{x:0,y:0},zoom:1}}
function fitModel() {if(props.controlView&&!props.equipmentContext){fitControlBlocks();return}fitBoundsTo(fitBounds.value)}
function fitControlBlocks() {
 const rectangles=[...(props.state.controls?.nodes.map(node=>node.bounds)??[]),...(props.state.controls?.wires.flatMap(wire=>wire.points.map(point=>({...point,width:0,height:0})))??[])]
 if(!rectangles.length)return
 const left=Math.min(...rectangles.map(rect=>rect.x)),top=Math.min(...rectangles.map(rect=>rect.y))
 const right=Math.max(...rectangles.map(rect=>rect.x+rect.width)),bottom=Math.max(...rectangles.map(rect=>rect.y+rect.height))
 fitBoundsTo({x:left,y:top,width:right-left,height:bottom-top})
}

function panButton(direction: 'left' | 'right' | 'up' | 'down') {
  const delta = { left: { x: 44, y: 0 }, right: { x: -44, y: 0 }, up: { x: 0, y: 44 }, down: { x: 0, y: -44 } }[direction]
  camera.value = { ...camera.value, pan: { x: camera.value.pan.x + delta.x, y: camera.value.pan.y + delta.y } }
}
function zoomButton(factor: number) {
  if (!svg.value) return
  const rect = svg.value.getBoundingClientRect()
  camera.value = zoomAt(camera.value, svg.value, rect.left + rect.width / 2, rect.top + rect.height / 2, factor,{min:.05,max:4})
}
let viewportObserver:ResizeObserver|null=null,viewportReady=false
onMounted(()=>{
 viewportObserver=new ResizeObserver(()=>{
  if(!svg.value)return
  const {width,height}=svg.value.getBoundingClientRect();if(!width||!height)return
  const old=svg.value.viewBox.baseVal
  camera.value={...camera.value,viewBox:`${viewportReady?old.x:fitBounds.value.x-24} ${viewportReady?old.y:fitBounds.value.y-24} ${width} ${height}`}
  viewportReady=true
 });if(svg.value)viewportObserver.observe(svg.value)
})
onUnmounted(()=>viewportObserver?.disconnect())
watch(()=>[props.controlView,props.equipmentContext],fitModel)
watch(()=>props.state.controls.nodes.length,(count,previous)=>{if(props.controlView&&count>0&&previous===0)fitModel()},{flush:'post'})
function pastePoint(){if(!svg.value||!world.value)return null;const box=svg.value.getBoundingClientRect();return pointInWorld(world.value,box.x+box.width/2,box.y+box.height/2)}
function focusEntity(id:string){
 const item=[...props.state.frames,...props.state.nodes,...props.state.controls.nodes].find(item=>item.target.id===id)
 if(!item||!svg.value)return
 const box=svg.value.viewBox.baseVal,bounds=item.bounds
 camera.value={...camera.value,pan:{x:box.x+box.width/2-(bounds.x+bounds.width/2)*camera.value.zoom,y:box.y+box.height/2-(bounds.y+bounds.height/2)*camera.value.zoom}}
 const element=svg.value.querySelector<SVGElement>(`[data-target="${CSS.escape(item.target.id)}"]`);(element?.matches('[tabindex]')?element:element?.querySelector<SVGElement>('[tabindex]'))?.focus({preventScroll:true})
}
defineExpose({ fitModel,nativeSize,pastePoint,focusEntity })

function setZoom(value: string) { const percent = Number(value); if (Number.isFinite(percent) && percent > 0) zoomButton(percent / 100 / camera.value.zoom) }
function pathPoints(points: Point[]) { return points.map(p => `${p.x},${p.y}`).join(' ') }
function markPath(mark: { vertical: boolean }) { return mark.vertical ? 'M0 -7 Q10 0 0 7' : 'M-7 0 Q0 -10 7 0' }
function selectLine(event: PointerEvent, id: string) { event.stopPropagation(); emit('select', { kind: 'connection', id, owner: null }) }
function selectSensor(event: PointerEvent, id: string) { event.stopPropagation(); emit('select', { kind: 'sensor', id, owner: null }) }
function keyTarget(event: KeyboardEvent, target: EditorTarget) {
  if ((event.metaKey || event.ctrlKey) && ['c', 'v'].includes(event.key.toLowerCase())) return
  event.stopPropagation()
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'z') { event.preventDefault(); event.shiftKey ? emit('redo') : emit('undo'); return }
  if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); emit('select', target); return }
  if (event.key === 'Delete' || event.key === 'Backspace') { event.preventDefault(); emit('commit', { op: 'delete', target, cascade: event.shiftKey }); return }
  const directions: Record<string, Point> = { ArrowLeft: { x: -10, y: 0 }, ArrowRight: { x: 10, y: 0 }, ArrowUp: { x: 0, y: -10 }, ArrowDown: { x: 0, y: 10 } }
  const delta = directions[event.key]
  if (delta) { event.preventDefault(); emit('begin'); emit('commit', { op: 'translate', ids: [target.id], delta, snap: false }) }
}
function onCanvasKey(event: KeyboardEvent) {
  if ((event.metaKey || event.ctrlKey) && ['c', 'v'].includes(event.key.toLowerCase())) return
  event.stopPropagation()
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'z') { event.preventDefault(); event.shiftKey ? emit('redo') : emit('undo'); return }
  if (event.key === 'Escape') {
    event.preventDefault()
    if (gesture.value?.kind === 'pan') gesture.value = null
    else if (gesture.value) { gesture.value = null; wireCursor.value = null; emit('cancel') }
    else emit('cancel')
  }
  if ((event.key === 'Delete' || event.key === 'Backspace') && props.selection) { event.preventDefault(); emit('commit', { op: 'delete', target: props.selection, cascade: event.shiftKey }) }
}
function startNode(event: PointerEvent, node: EditorNode) { startMove(event, node.target) }
function startWaypoint(event:PointerEvent,id:string,index:number) { event.stopPropagation();if(props.busy||event.button!==0)return;emit('begin');capture(event);gesture.value={kind:'waypoint',pointer:event.pointerId,id,index} }
function waypointKey(event:KeyboardEvent,id:string,index:number,point:Point) {event.stopPropagation(); if(event.key==='Delete'||event.key==='Backspace'){event.preventDefault();emit('commit',{op:'waypoint',id,index,point:null})}else if(['ArrowLeft','ArrowRight','ArrowUp','ArrowDown'].includes(event.key)){event.preventDefault();emit('commit',{op:'waypoint',id,index,point:{x:point.x+(event.key==='ArrowLeft'?-10:event.key==='ArrowRight'?10:0),y:point.y+(event.key==='ArrowUp'?-10:event.key==='ArrowDown'?10:0)}})} }
function startFrame(event: PointerEvent, frame: EditorFrame) { startMove(event, frame.target) }
function startNodePort(event: PointerEvent, endpoint: Endpoint) { startWire(event, endpoint) }
function targetFromEndpoint(endpoint: Endpoint) { return endpointTarget(endpoint) }
function paletteOver(event:DragEvent){if(event.dataTransfer?.types.includes('application/x-ace-s223-operation'))event.preventDefault()}
function paletteDrop(event:DragEvent){
 const data=event.dataTransfer?.getData('application/x-ace-s223-operation');if(!data||props.busy||!world.value)return
 event.preventDefault();const point=pointInWorld(world.value,event.clientX,event.clientY);if(!point)return
 try{const operation:EditorOperation=JSON.parse(data);if(operation.op==='create')emit('palette',{...operation,options:{...operation.options,point}});else if(operation.op==='preset')emit('palette',{...operation,point})}catch{/* Rust receives only successfully decoded drag envelopes. */}
}
</script>

<template>
  <section :data-route-error-count="state.diagnostics.filter(item => item.code.startsWith('Route')).length" class="native-canvas" :class="{'with-controls':controlView}" :aria-label="controlView ? 'Native control diagram editor' : 'Native system diagram editor'">
    <div class="native-canvas-toolbar" role="toolbar" aria-label="Canvas controls">
      <AceButton variant="ghost" size="sm" type="button" aria-label="Pan left" @click="panButton('left')">Pan left</AceButton><AceButton variant="ghost" size="sm" type="button" aria-label="Pan right" @click="panButton('right')">Pan right</AceButton><AceButton variant="ghost" size="sm" type="button" aria-label="Pan up" @click="panButton('up')">Pan up</AceButton><AceButton variant="ghost" size="sm" type="button" aria-label="Pan down" @click="panButton('down')">Pan down</AceButton>
      <AceButton variant="ghost" size="sm" type="button" aria-label="Zoom out" :disabled="busy" @click="zoomButton(.9)">Zoom out</AceButton><div class="native-zoom-label"><label class="sr-only" :for="zoomId">Zoom percent</label><AceNumberInput :id="zoomId" class="native-zoom-input" aria-label="Zoom percent" :min="5" :max="400" :step="5" unit="%" :model-value="Math.round(camera.zoom * 100)" @update:model-value="setZoom(String($event??100))" /></div><AceButton variant="ghost" size="sm" type="button" aria-label="Zoom in" :disabled="busy" @click="zoomButton(1.1)">Zoom in</AceButton><AceButton variant="ghost" size="sm" type="button" aria-label="Fit model" :disabled="busy" @click="fitModel">Fit model</AceButton><AceButton v-if="controlView && state.controls.nodes.length" variant="ghost" size="sm" :disabled="busy" @click="fitControlBlocks">Fit control blocks</AceButton>
    </div>
    <p v-if="controlView&&equipmentContext&&state.controls.diagnostics.some(item=>item.code==='ControlContextRouteUnavailable')" class="context-information" role="status">Some equipment-context leaders are obstructed at these authored positions. Exact Property bindings remain available in the binding picker.</p>
    <svg ref="svg" class="native-canvas-svg" :viewBox="camera.viewBox" preserveAspectRatio="xMidYMid meet" role="application" tabindex="0" aria-label="System diagram. Drag nodes or frames to move them. Drag between ports to create a connection." @dragover="paletteOver" @drop="paletteDrop" @pointerdown="beginPan" @pointermove="pointerMove" @pointerup="finish" @pointercancel="finish($event, true)" @wheel.prevent="onWheel" @keydown="onCanvasKey">
      <defs><component :is="'style'">{{ styles }}</component><marker id="native-flow-arrow" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto-start-reverse" markerUnits="userSpaceOnUse"><path d="M0 0L8 4L0 8Z" fill="context-stroke" /></marker></defs>
      <CanvasGrid :view-box="camera.viewBox" :pan="camera.pan" :zoom="camera.zoom" />
      <g ref="world" class="native-world" :transform="`translate(${camera.pan.x} ${camera.pan.y}) scale(${camera.zoom})`">
        <g v-for="frame in showEquipment ? drawingFrames : []" :key="`${frame.target.kind}-${frame.target.id}`" class="native-frame" :data-target="frame.target.id" :class="[`frame-${frame.kind}`, { selected: selected(frame.target) }]">
          <rect class="native-frame-hit" :x="frame.bounds.x" :y="frame.bounds.y" :width="frame.bounds.width" :height="frame.bounds.height" rx="10" role="button" tabindex="0" :aria-label="`${frame.typeLabel} ${frame.label}`" @pointerdown="startFrame($event, frame)" @click.stop="selectTarget($event, frame.target)" @keydown="keyTarget($event, frame.target)" />
          <text class="native-frame-label" :x="frame.bounds.x + 12" :y="frame.bounds.y + 23" pointer-events="none"><tspan v-for="(line,index) in (frame.headerLines ?? [`${frame.label} · ${frame.typeLabel}`])" :key="index" :x="frame.bounds.x + 12" :dy="index ? 21 : 0">{{ line }}</tspan></text>
          <g v-for="(boundary, index) in frame.boundaries" :key="`${boundary.sourceId}-${index}`">
            <polyline v-for="(path, pathIndex) in boundary.paths" :key="pathIndex" class="native-frame-continuation" :points="pathPoints(path)" pointer-events="none" />
            <g class="native-frame-port" :data-alias-endpoints="JSON.stringify(boundary.aliases)" :data-endpoint-equipment="boundary.endpoint.equipment" :data-endpoint-port="boundary.endpoint.port" role="button" tabindex="0" :aria-label="`Boundary port ${boundary.endpoint.equipment} ${boundary.endpoint.port}, ${boundary.direction}`" @pointerdown="startNodePort($event, boundary.endpoint)" @click.stop="selectTarget($event, targetFromEndpoint(boundary.endpoint))" @keydown="keyTarget($event, targetFromEndpoint(boundary.endpoint))">
              <circle :cx="boundary.point.x" :cy="boundary.point.y" r="7"/><text :x="boundary.point.x + boundary.normal.x * 10 + (boundary.normal.y ? 10 : 0)" :y="boundary.point.y + (boundary.normal.y ? 18 : 4)" :text-anchor="boundary.normal.x < 0 ? 'end' : 'start'">{{ boundary.endpoint.port }}</text><title>{{ boundary.endpoint.equipment }} · {{ boundary.endpoint.port }} · {{ boundary.direction }}</title>
            </g>
          </g>
        </g>
        <g v-for="line in showEquipment ? displayLines : []" :key="line.id" class="native-connection" :class="[line.lineClass, { blocked: line.blocked, selected: selection?.kind === 'connection' && selection.id === (line.connectionId ?? line.id) }]" :data-target="line.connectionId ?? line.id" :data-segment="line.id" :data-source-id="line.sourceId" :data-from-equipment="line.from.equipment" :data-from-port="line.from.port" :data-to-equipment="line.to.equipment" :data-to-port="line.to.port" role="button" tabindex="0" :aria-label="`Connection ${line.id}, ${line.from.equipment} ${line.from.port} to ${line.to.equipment} ${line.to.port}`" @pointerdown.stop @click="selectLine($event, line.connectionId ?? line.id)" @keydown="keyTarget($event, { kind: 'connection', id: line.connectionId ?? line.id, owner: null })">
          <polyline class="native-connection-hit" :points="lineHitPoints(line.points)"/><polyline class="native-connection-path" :points="pathPoints(line.points)" :marker-end="line.flowDirection==='forward'?'url(#native-flow-arrow)':undefined" :marker-start="line.flowDirection==='reverse'?'url(#native-flow-arrow)':undefined"/><title>{{ line.from.equipment }} · {{ line.from.port }} → {{ line.to.equipment }} · {{ line.to.port }} · {{ line.medium }}</title>
          <g v-for="(mark, index) in line.marks" :key="index" class="native-route-mark" :class="[`mark-${mark.kind}`, { vertical: mark.vertical }]" :transform="`translate(${mark.point.x} ${mark.point.y})`" aria-hidden="true"><circle v-if="mark.kind === 'join'" r="3.5"/><path v-else :d="markPath(mark)"/></g>
        </g>
        <g v-for="line in (showEquipment ? displayLines : []).filter(line => selection?.kind === 'connection' && selection.id === (line.connectionId ?? line.id))" :key="`waypoints-${line.id}`"><circle v-for="(point,index) in line.authoredPoints" :key="index" class="native-waypoint" :cx="point.x" :cy="point.y" r="7" tabindex="0" role="button" :aria-label="`Waypoint ${index+1} of ${line.id}`" @pointerdown="startWaypoint($event,line.connectionId ?? line.id,index)" @click.stop @keydown="waypointKey($event,line.connectionId ?? line.id,index,point)" /></g>
        <g v-for="leader in showEquipment ? state.leaders : []" :key="`${leader.sensor}-${leader.kind}-${leader.location}`" class="native-leader" role="button" tabindex="0" :aria-label="`${leader.kind} location for sensor ${leader.sensor}`" @pointerdown.stop @click="selectSensor($event, leader.sensor)" @keydown="keyTarget($event, { kind: 'sensor', id: leader.sensor, owner: null })"><polyline class="native-leader-hit" :points="lineHitPoints(leader.points)"/><polyline class="native-leader-path" :points="pathPoints(leader.points)"/><title>{{ leader.kind }} · {{ leader.location }} · {{ leader.sourceId }}</title></g>
        <g v-for="node in showEquipment ? visibleNodes : []" :key="node.target.id" class="native-node" :class="{ selected: selected(node.target) }" :transform="`translate(${node.bounds.x} ${node.bounds.y})`" :data-target="node.target.id" role="group" tabindex="0" :aria-label="`${node.label} ${node.typeLabel}`" @pointerdown="startNode($event, node)" @click="selectTarget($event, node.target)" @keydown="keyTarget($event, node.target)">
          <g class="native-node-payload" v-html="node.svg"/><rect class="native-node-focus" width="154" height="94" rx="9"/><g v-for="port in node.ports" :key="port.endpoint.port" class="native-port" :data-endpoint-equipment="port.endpoint.equipment" :data-endpoint-port="port.endpoint.port" role="button" tabindex="0" :aria-label="`${node.label} ${port.label}, ${port.medium} ${port.direction}`" @pointerdown="startNodePort($event, port.endpoint)" @click.stop="selectTarget($event, targetFromEndpoint(port.endpoint))" @keydown="keyTarget($event, targetFromEndpoint(port.endpoint))"><circle :cx="port.local.x" :cy="port.local.y" r="6"/><circle class="native-port-center" :cx="port.local.x" :cy="port.local.y" r="2.5"/><text v-if="semanticNode?.target.id===node.target.id" :x="port.local.x + port.normal.x*12" :y="port.local.y-9" :text-anchor="port.normal.x < 0 ? 'end' : 'start'">{{port.label}} · {{port.medium}}</text><title>{{ port.label }} · {{ port.medium }} · {{ port.direction }} · {{port.semanticRole}} · {{(port.properties??[]).join('; ')}}</title></g>
        </g>
        <g v-for="outline in brickOutlines" :key="outline.entity.sourceId" class="native-brick-overlay" :data-brick-source="outline.entity.sourceId" role="button" tabindex="0" :aria-label="`Mapped Brick container ${outline.entity.label}`" @pointerdown.stop @click.stop="emit('select',outline.target)" @keydown.enter.stop="emit('select',outline.target)"><rect :x="outline.bounds.x" :y="outline.bounds.y" :width="outline.bounds.width" :height="outline.bounds.height" rx="9"/><title>{{ outline.entity.label }} · {{ outline.entity.classIri }}</title></g>
        <slot name="controls" />
        <g class="native-placement-preview" pointer-events="none" aria-hidden="true">
          <g v-for="item in placementPreview" :key="item.id" :data-preview-target="item.id">
            <rect :x="item.bounds.x" :y="item.bounds.y" :width="item.bounds.width" :height="item.bounds.height" rx="9" />
            <text :x="item.bounds.x+10" :y="item.bounds.y-10">{{item.label}}</text>
          </g>
          <circle v-if="waypointPreview" :cx="waypointPreview.x" :cy="waypointPreview.y" r="8" />
        </g>
        <NativeRequestLayer :lines="showEquipment?displayLines:[]"/>
        <path v-if="gesture?.kind === 'wire' && wireCursor" class="native-wire-preview" :d="`M ${gesture.origin.x} ${gesture.origin.y} L ${wireCursor.x} ${wireCursor.y}`" aria-hidden="true"/>
      </g>
      <text v-if="busy" class="native-canvas-busy" x="50%" y="30" text-anchor="middle" role="status">Updating model…</text>
    </svg>
    <details v-if="semanticNode" class="canvas-semantics" open><summary>{{semanticNode.label}} · S223 semantics</summary><span v-for="annotation in semanticNode.annotations" :key="annotation">{{annotation}}</span><span v-for="port in semanticNode.ports" :key="port.sourceId">{{port.label}} · {{port.direction}} · {{port.medium}}<template v-if="port.semanticRole"> · {{port.semanticRole}}</template><template v-if="port.properties?.length"> · {{(port.properties??[]).join('; ')}}</template></span></details>
    <div v-if="showEquipment&&blockedLines.length" class="blocked-routes" role="status"><p v-for="line in blockedLines" :key="line.id"><strong>{{ line.id }}: routing blocked.</strong> {{ line.points.length ? 'The previous valid route is shown as a blocked preview.' : 'No valid route is available for this layout.' }} <AceButton variant="secondary" size="sm" type="button" :disabled="busy" @click="emit('commit', { op: 'repairRoute', id: line.connectionId ?? line.id })">Make room and reroute</AceButton> <AceButton v-if="line.authoredPoints.length" variant="ghost" size="sm" type="button" :disabled="busy" @click="emit('commit', { op: 'route', id: line.connectionId ?? line.id, points: [] })">Clear waypoints</AceButton></p></div>
  </section>
</template>

<style scoped>
.native-canvas{position:relative;display:flex;flex-direction:column;min-width:0;min-height:380px;height:100%;color:var(--ace-text,#e4e8f4);background:var(--ace-bg-panel,#171a24)}
.native-canvas-toolbar{display:flex;align-items:center;justify-content:flex-end;gap:6px;flex-wrap:wrap;padding:8px;border-bottom:1px solid var(--ace-border,#42495b)}

.native-zoom{min-width:42px;text-align:center;font:14px var(--ace-font-body,system-ui),sans-serif;color:var(--ace-text-subtle,#a6aec3)}
.native-canvas-svg{display:block;flex:1;width:100%;height:100%;min-height:320px;touch-action:none;background:var(--ace-bg,#11131a);color:var(--ace-text,#e4e8f4);outline:none}.native-world{user-select:none}
.native-frame-hit{fill:var(--ace-secondary,#80c4ce);fill-opacity:.025;stroke:var(--ace-secondary,#80c4ce);stroke-opacity:.65;stroke-width:1.5;stroke-dasharray:8 5;cursor:move;outline:none}.native-frame.selected .native-frame-hit,.native-frame-hit:focus{stroke:var(--ace-primary-text);stroke-opacity:1;stroke-width:2}.frame-physicalAssembly .native-frame-hit{stroke-dasharray:none}.frame-brickGroup .native-frame-hit{stroke:var(--ace-graph-purple,var(--ace-secondary));stroke-dasharray:3 6}
.native-frame-label{fill:var(--ace-secondary,#80c4ce);font:700 15px var(--ace-font-heading);paint-order:stroke;stroke:var(--ace-bg,#11131a);stroke-width:4px}.native-frame-continuation{fill:none;stroke:var(--ace-secondary,#80c4ce);stroke-opacity:.6;stroke-width:1.5;stroke-dasharray:4 4}
.native-frame-port{cursor:crosshair;outline:none}.native-frame-port circle{fill:var(--ace-bg,#11131a);stroke:var(--ace-secondary,#80c4ce);stroke-width:1.5}.native-frame-port text{fill:var(--ace-text-subtle,#a6aec3);font:14px var(--ace-font-body,system-ui),sans-serif;paint-order:stroke;stroke:var(--ace-bg,#11131a);stroke-width:3px;pointer-events:none}.native-frame-port:focus circle,.native-frame-port:hover circle{stroke:var(--ace-primary-text)}
.native-connection{cursor:pointer;outline:none}.native-connection-hit{fill:none;stroke:transparent;stroke-width:14;pointer-events:stroke}.native-connection-path{fill:none;stroke:currentColor;stroke-width:2.25;stroke-linecap:round;stroke-linejoin:round;pointer-events:none}.native-connection.duct-air,.native-connection.duct{color:var(--ace-graph-teal)}.native-connection.pipe-water,.native-connection.pipe{color:var(--ace-text-muted)}.native-connection.electrical,.native-connection.conductor{color:var(--ace-text-muted)}.native-connection.pipe-chilled-water{color:var(--ace-secondary)}.native-connection.pipe-condenser-water{color:var(--ace-graph-green);stroke-dasharray:12 4 4 4}.native-connection.pipe-hot-water{color:var(--ace-warning-text);stroke-dasharray:10 3 2 3}.native-connection.signal{color:var(--ace-text-muted);stroke-dasharray:7 4}.native-connection.selected .native-connection-path,.native-connection:focus .native-connection-path{stroke-width:3.5;filter:drop-shadow(0 0 2px currentColor)}
.native-route-mark{fill:var(--ace-bg,#11131a);stroke:currentColor;stroke-width:2}.native-route-mark path{fill:none;stroke:currentColor;stroke-width:2.3;stroke-linecap:round}.native-leader{cursor:pointer;outline:none}.native-leader polyline{fill:none;stroke:var(--ace-secondary,#80c4ce);stroke-width:1.5;stroke-dasharray:3 4;pointer-events:stroke}.native-leader .native-leader-hit{stroke:transparent;stroke-width:10;stroke-dasharray:none}.native-leader .native-leader-path{pointer-events:none}.native-leader:focus .native-leader-path{stroke:var(--ace-primary-text);stroke-width:2.5}
.native-node{cursor:move;outline:none}.native-node-focus{fill:transparent;stroke:transparent;stroke-width:2;pointer-events:none}.native-node.selected .native-node-focus,.native-node:focus .native-node-focus{stroke:var(--ace-primary-text);stroke-dasharray:4 3}.native-port{cursor:crosshair;outline:none}.native-port circle{fill:var(--ace-bg,#11131a);stroke:var(--ace-secondary,#80c4ce);stroke-width:1.5}.native-port-center{fill:var(--ace-secondary,#80c4ce);stroke:none}.native-port:focus circle:first-child,.native-port:hover circle:first-child{stroke:var(--ace-primary-text);stroke-width:2.5}.native-wire-preview{fill:none;stroke:var(--ace-primary-text);stroke-width:2;stroke-dasharray:5 4;pointer-events:none}.native-canvas-busy{fill:var(--ace-text-subtle,#a6aec3);font:14px var(--ace-font-body);pointer-events:none}
.native-brick-overlay rect{fill:none;stroke:var(--ace-secondary);stroke-width:3;stroke-dasharray:9 5;pointer-events:stroke}.native-brick-overlay:focus rect{stroke:var(--ace-primary-text)}
.native-node-payload :deep(.symbol-name),.native-node-payload :deep(.symbol-class){font-family:var(--ace-font-body,system-ui)}
.blocked-routes{flex:none;max-height:96px;overflow:auto;padding:8px 12px;background:var(--ace-danger-soft);border-bottom:1px solid var(--ace-danger-border);font-size:14px}.blocked-routes p{margin:4px 0}.blocked-routes button{font-size:14px;margin-left:8px}.native-connection.blocked{color:var(--ace-danger,#ef8794);opacity:.55}.native-connection.blocked .native-connection-path{stroke-dasharray:6 5}

.native-zoom-label{display:flex;align-items:center;gap:4px;font-size:14px}.native-zoom-input{width:190px}
.native-waypoint{fill:var(--ace-bg);stroke:var(--ace-primary-text);stroke-width:2;cursor:move}.native-waypoint:focus{stroke-width:4;outline:none}
.with-controls .native-node{opacity:.65}.with-controls .native-node:hover,.with-controls .native-node.selected{opacity:1}
.native-port text{font:14px var(--ace-font-body);fill:var(--ace-text-muted);paint-order:stroke;stroke:var(--ace-bg);stroke-width:3px;pointer-events:none}
.canvas-semantics{flex:none;max-height:110px;overflow:auto;padding:8px 12px;border-top:1px solid var(--ace-border);font-size:14px}.canvas-semantics span{display:inline-block;margin:4px 16px 4px 0}.canvas-semantics summary{cursor:pointer}
</style>

<style scoped>
.native-placement-preview rect,.native-placement-preview circle{fill:var(--ace-bg-panel);fill-opacity:.65;stroke:var(--ace-primary-text);stroke-width:2;stroke-dasharray:6 4}.native-placement-preview text{fill:var(--ace-text);font:14px var(--ace-font-body);paint-order:stroke;stroke:var(--ace-bg);stroke-width:4px}
</style>
