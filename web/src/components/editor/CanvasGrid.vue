<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'

type Pan = { x: number; y: number }

const props = defineProps<{
  /** The four numbers from the parent SVG's viewBox. */
  viewBox: string
  /** Root SVG user-space translation used by the diagram's world group. */
  pan: Pan
  /** Scale used by the diagram's world group. */
  zoom: number
}>()

const viewBoxBounds = computed(() => {
  const [x, y, width, height] = props.viewBox.trim().split(/[ ,]+/).map(Number)
  return { x, y, width, height }
})
const bounds = ref(viewBoxBounds.value)
const patternTransform = computed(() => `translate(${props.pan.x} ${props.pan.y}) scale(${props.zoom})`)
let resizeObserver: ResizeObserver | undefined

function updateBounds() {
  const svg = gridGroup.value?.ownerSVGElement
  const matrix = svg?.getScreenCTM()?.inverse()
  if (!svg || !matrix) { bounds.value = viewBoxBounds.value; return }
  const rect = svg.getBoundingClientRect()
  const corners = [
    [rect.left, rect.top], [rect.right, rect.top],
    [rect.left, rect.bottom], [rect.right, rect.bottom],
  ].map(([x, y]) => {
    const point = svg.createSVGPoint(); point.x = x; point.y = y
    return point.matrixTransform(matrix)
  })
  const xs = corners.map(point => point.x); const ys = corners.map(point => point.y)
  const x = Math.min(...xs); const y = Math.min(...ys)
  bounds.value = { x, y, width: Math.max(...xs) - x, height: Math.max(...ys) - y }
}

const gridGroup = ref<SVGGElement | null>(null)
watch(() => props.viewBox, async () => { await nextTick(); updateBounds() }, { flush: 'post' })
onMounted(() => {
  updateBounds()
  const svg = gridGroup.value?.ownerSVGElement
  if (svg) {
    resizeObserver = new ResizeObserver(updateBounds)
    resizeObserver.observe(svg)
  }
})
onUnmounted(() => resizeObserver?.disconnect())
</script>

<template>
  <g ref="gridGroup" class="canvas-grid" data-testid="canvas-grid" aria-hidden="true" pointer-events="none">
    <defs>
      <pattern id="canvas-grid-dots" width="24" height="24" patternUnits="userSpaceOnUse" :patternTransform="patternTransform">
        <circle cx="1" cy="1" r="1" fill="currentColor" opacity=".22" />
      </pattern>
    </defs>
    <rect :x="bounds.x" :y="bounds.y" :width="bounds.width" :height="bounds.height" fill="url(#canvas-grid-dots)" />
  </g>
</template>
