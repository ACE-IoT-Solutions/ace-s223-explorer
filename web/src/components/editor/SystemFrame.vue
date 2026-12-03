<script setup lang="ts">
import type { Endpoint, Point } from '../../types/project'
import type { DraftSystemFrame } from '../../lib/systemGeometry'

defineProps<{
  frame: DraftSystemFrame
  selected: boolean
  typeLabel?: string
  continuations: { id: string; endpoint: Endpoint; points: Point[] }[]
}>()
const emit = defineEmits<{
  select: [id: string]
  drag: [event: PointerEvent, id: string]
  connect: [endpoint: Endpoint]
  inspectAssembly: [id: string]
}>()
const path = (points: Point[]) => points.map((point, index) => `${index ? 'L' : 'M'} ${point.x} ${point.y}`).join(' ')
</script>

<template>
  <g class="model-frame" :class="{ selected, 'system-frame': frame.kind === 'logicalSystem', 'assembly-frame': frame.kind === 'physicalAssembly' }" :data-system-id="frame.kind === 'logicalSystem' ? frame.id : undefined" :data-equipment-id="frame.kind === 'physicalAssembly' ? frame.id : undefined" :data-target="frame.id">
    <rect class="system-fill" :x="frame.x" :y="frame.y" :width="frame.width" :height="frame.height" rx="10" pointer-events="none" />
    <rect class="system-border" :x="frame.x" :y="frame.y" :width="frame.width" :height="frame.height" rx="10" @click.stop="emit('select', frame.id)" />
    <g class="system-frame-handle" :class="{ 'assembly-frame-handle': frame.kind === 'physicalAssembly' }" role="button" tabindex="0" @pointerdown.stop="emit('drag', $event, frame.id)" @click.stop="emit('select', frame.id)" @keydown.enter.stop="emit('select', frame.id)" @keydown.space.stop.prevent="emit('select', frame.id)">
      <rect :x="frame.x + 1" :y="frame.y + 1" :width="frame.width - 2" height="33" rx="9" />
      <text class="system-label" :x="frame.x + 12" :y="frame.y + 23">{{ typeLabel ?? frame.typeLabel }} · {{ frame.name }}</text>
      <title>Drag this header to move the container and its components together. Enter selects its details.</title>
    </g>
    <g v-if="frame.kind === 'logicalSystem' && frame.assemblyEquipmentId" class="assembly-inspect" role="button" tabindex="0" @pointerdown.stop @click.stop="emit('inspectAssembly', frame.assemblyEquipmentId!)" @keydown.enter.stop="emit('inspectAssembly', frame.assemblyEquipmentId!)">
      <rect :x="frame.x + frame.width - 145" :y="frame.y + 5" width="132" height="24" rx="4" />
      <text :x="frame.x + frame.width - 135" :y="frame.y + 22">Inspect assembly</text>
    </g>
    <path v-for="continuation in continuations" :key="continuation.id" class="system-boundary-continuation" :data-equipment="continuation.endpoint.equipment" :data-port="continuation.endpoint.port" :d="path(continuation.points)" pointer-events="none" aria-hidden="true" />
    <g v-for="anchor in frame.boundaries" :key="`${anchor.endpoint.equipment}:${anchor.endpoint.port}`" class="system-boundary-port" :data-equipment="anchor.endpoint.equipment" :data-port="anchor.endpoint.port" :data-system-id="frame.kind === 'logicalSystem' ? frame.id : undefined" :data-assembly-id="frame.kind === 'physicalAssembly' ? frame.id : undefined" :transform="`translate(${anchor.x} ${anchor.y})`" role="button" tabindex="0" :aria-label="`${frame.name} boundary ${anchor.endpoint.equipment}.${anchor.endpoint.port}`" @pointerdown.stop @click.stop="emit('connect', anchor.endpoint)" @keydown.enter.stop="emit('connect', anchor.endpoint)" @keydown.space.stop.prevent="emit('connect', anchor.endpoint)">
      <circle r="7" /><circle class="center" r="3" />
      <text :x="anchor.role === 'inlet' ? -12 : 12" y="4" :text-anchor="anchor.role === 'inlet' ? 'end' : 'start'">{{ anchor.endpoint.equipment }}.{{ anchor.endpoint.port }}</text>
      <title>{{ frame.kind === 'physicalAssembly' ? 'Physical assembly connection point; dashed paths show the authored mapsTo associations.' : 'Original member connection point; this System does not own a new physical port.' }}</title>
    </g>
  </g>
</template>

<style scoped>
.assembly-frame .system-border { stroke-dasharray:none; }
.system-fill { fill:var(--ace-secondary);fill-opacity:.025; }
.system-border { fill:none;stroke:var(--ace-secondary);stroke-opacity:.65;stroke-width:1.5;stroke-dasharray:8 5;pointer-events:stroke;cursor:pointer; }
.selected .system-border { stroke:var(--ace-primary);stroke-opacity:1;stroke-width:2; }
.system-frame-handle { cursor:move;outline:none; }
.system-frame-handle rect { fill:var(--ace-bg-panel);stroke:var(--ace-border-strong); }
.system-label { fill:var(--ace-secondary);font:700 16px var(--ace-font-heading); }
.system-frame-handle:focus rect,.assembly-inspect:focus rect { stroke:var(--ace-primary);stroke-width:2; }
.assembly-inspect { cursor:pointer;outline:none; }
.assembly-inspect rect { fill:var(--ace-bg-elevated);stroke:var(--ace-border); }
.assembly-inspect text { fill:var(--ace-text);font:14px var(--ace-font-body); }
.system-boundary-continuation { fill:none;stroke:var(--ace-secondary);stroke-width:1.5;stroke-opacity:.6;stroke-dasharray:4 4; }
.system-boundary-port { cursor:crosshair;outline:none; }
.system-boundary-port circle { fill:var(--ace-bg);stroke:var(--ace-secondary);stroke-width:1.5; }
.system-boundary-port .center { fill:var(--ace-secondary);stroke:none; }
.system-boundary-port text { pointer-events:none; fill:var(--ace-text-muted);font:14px var(--ace-font-body);paint-order:stroke;stroke:var(--ace-bg);stroke-width:3px; }
.system-boundary-port:focus circle,.system-boundary-port:hover circle { stroke:var(--ace-primary); }
</style>
