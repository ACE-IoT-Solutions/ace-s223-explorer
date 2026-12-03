<script setup lang="ts">
import { computed } from 'vue'
import type { BrickArtifact } from '../../types/artifacts'
import type { ProjectDocument } from '../../types/project'
import type { DraftSystemFrame } from '../../lib/systemGeometry'
const props = defineProps<{ brick: BrickArtifact; document: ProjectDocument; frames: DraftSystemFrame[] }>()
const emit = defineEmits<{ select: [sourceId: string] }>()
const groups = computed(() => props.brick.containers.flatMap(container => {
  const ids = [container.sourceId, ...container.members].map(iri => iri.startsWith(`urn:pid:${props.document.project.id}:entity:`) ? iri.slice(`urn:pid:${props.document.project.id}:entity:`.length) : iri)
  const points = ids.flatMap(id => {
    const frame = props.frames.find(item => item.id === id)
    if (frame) return [{ x: frame.x, y: frame.y, right: frame.x + frame.width, bottom: frame.y + frame.height }]
    const item = props.document.equipment.find(item => item.id === id)
    return item ? [{ x: item.layout.x, y: item.layout.y, right: item.layout.x + 154, bottom: item.layout.y + 94 }] : []
  })
  if (!points.length) return []
  const x = Math.min(...points.map(point => point.x)) - 12, y = Math.min(...points.map(point => point.y)) - 32
  return [{ ...container, x, y, width: Math.max(...points.map(point => point.right)) + 12 - x, height: Math.max(...points.map(point => point.bottom)) + 12 - y }]
}))
</script>
<template>
  <g class="brick-containers">
    <g v-for="group in groups" :key="group.sourceId" class="brick-group" :data-target="group.sourceId" tabindex="0" role="button" :aria-label="`Mapped Brick container ${group.label}, source ${group.sourceId}`" @click.stop="emit('select', group.sourceId)" @keydown.enter.stop="emit('select', group.sourceId)">
      <rect :x="group.x" :y="group.y" :width="group.width" :height="group.height" rx="10" />
      <text :x="group.x + 12" :y="group.y + 22">{{ group.label }} · {{ group.classIri.split(/[\/#]/).at(-1) }}</text>
    </g>
  </g>
</template>
<style scoped>
.brick-group rect{fill:var(--ace-secondary);fill-opacity:.025;stroke:var(--ace-secondary);stroke-width:1.5;stroke-dasharray:10 5;pointer-events:stroke}.brick-group text{fill:var(--ace-secondary);font:600 14px var(--ace-font-body);pointer-events:none}.brick-group:focus rect{stroke:var(--ace-primary);stroke-width:2}
</style>
