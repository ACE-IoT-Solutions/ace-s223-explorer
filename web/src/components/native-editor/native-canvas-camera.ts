import type { Rect } from '../../../../contracts/editor-generated'
import type { Point } from '../../types/project'

export type Camera = { viewBox: string; pan: Point; zoom: number }

export function viewBoxFor(bounds: Rect, padding = 48): string {
  const width = Math.max(bounds.width, 240) + padding * 2
  const height = Math.max(bounds.height, 180) + padding * 2
  return `${bounds.x - padding} ${bounds.y - padding} ${width} ${height}`
}

export function pointInSvg(svg: SVGSVGElement, clientX: number, clientY: number): Point | null {
  const inverse = svg.getScreenCTM()?.inverse()
  if (!inverse) return null
  const result = new DOMPoint(clientX, clientY).matrixTransform(inverse)
  return { x: result.x, y: result.y }
}

export function pointInWorld(world: SVGGElement, clientX: number, clientY: number): Point | null {
  const inverse = world.getScreenCTM()?.inverse()
  if (!inverse) return null
  const result = new DOMPoint(clientX, clientY).matrixTransform(inverse)
  return { x: result.x, y: result.y }
}

export function zoomAt(camera: Camera, svg: SVGSVGElement, clientX: number, clientY: number, factor: number, limits = {min:0.35,max:2.4}): Camera {
  const anchor = pointInSvg(svg, clientX, clientY)
  if (!anchor) return camera
  const zoom = Math.max(limits.min, Math.min(limits.max, camera.zoom * factor))
  const world = { x: (anchor.x - camera.pan.x) / camera.zoom, y: (anchor.y - camera.pan.y) / camera.zoom }
  return { ...camera, zoom, pan: { x: anchor.x - zoom * world.x, y: anchor.y - zoom * world.y } }
}

export function panFrom(camera: Camera, origin: Point, current: Point): Camera {
  return { ...camera, pan: { x: camera.pan.x + current.x - origin.x, y: camera.pan.y + current.y - origin.y } }
}
