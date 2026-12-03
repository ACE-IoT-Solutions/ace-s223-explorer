import { computed, ref, watch, type Ref } from 'vue'
import type { ProjectDocument } from '../types/project'
import type { BrickArtifact, GeneratedArtifacts } from '../types/artifacts'

/** Keep presentation stable while the revision-guarded Rust generator refreshes. */
export function useBrickOverlay(document: Ref<ProjectDocument>, artifacts: Ref<GeneratedArtifacts | null>, enabled: Ref<boolean>, generate: () => Promise<void>, state: Ref<string>) {
  const previous = ref<{ projectId: string; brick: BrickArtifact } | null>(null)
  watch(artifacts, result => {
    if (result) previous.value = result.brick ? { projectId: document.value.project.id, brick: result.brick } : null
  }, { immediate: true })
  watch(document, (next, before) => {
    if (next.project.id !== before.project.id) previous.value = null
    if (enabled.value) void generate()
  })
  watch(enabled, active => { if (active && !artifacts.value?.brick) void generate() })
  const brick = computed(() => artifacts.value?.brick ?? (previous.value?.projectId === document.value.project.id ? previous.value.brick : null))
  const updating = computed(() => enabled.value && !artifacts.value?.brick)
  return { brick, updating, status: state }
}
