<script setup lang="ts">
import {AceButton} from '../../vendor/ace';
import type { EditorEntity, EditorOperation, EditorTarget } from '../../../../contracts/editor-generated';
import NativeField from './NativeField.vue';
defineProps<{ entity: EditorEntity | null; related: EditorEntity[]; disabled?: boolean }>();
const emit = defineEmits<{ operation: [operation: EditorOperation]; select: [target: EditorTarget] }>();
</script>
<template>
  <aside class="native-inspector panel" aria-label="Selection inspector">
    <template v-if="entity"><span class="eyebrow">{{ entity.typeLabel }}</span><h2>{{ entity.label }}</h2><p class="native-source"><code>{{ entity.sourceId }}</code></p>
      <NativeField v-for="(field,index) in entity.fields.filter(field=>field.field!=='externalReferences'||field.value!==null&&JSON.stringify(field.value)!=='[]')" :key="`${field.field}-${index}`" :field="field" :disabled="disabled" @operation="emit('operation',$event)" />
      <section v-if="related.length" class="related-records"><h3>Related records</h3><AceButton variant="secondary" v-for="record in related" :key="`${record.target.kind}-${record.target.owner??''}-${record.target.id}`"  :disabled="disabled" @click="emit('select',record.target)"><strong>{{ record.label }}</strong><small>{{ record.typeLabel }}</small></AceButton></section>
      <div class="native-actions"><AceButton variant="secondary" v-for="action in entity.actions" :key="action.id"  :disabled="disabled || !action.enabled" @click="emit('operation',action.operation)">{{ action.label }}</AceButton></div>
    </template>
    <template v-else><span class="eyebrow">INSPECT</span><h2>Select a model element</h2><p>Select a node, group, connection or property to inspect its current fields and available actions.</p></template>
  </aside>
</template>
<style scoped>
.native-inspector{padding:20px;min-width:0;overflow-wrap:anywhere;font-size:16px;line-height:1.5}.native-inspector h2{font-size:22px;margin:8px 0}.native-source{font-size:14px;color:var(--ace-text-subtle);margin:12px 0}.native-actions{display:flex;flex-wrap:wrap;gap:8px;border-top:1px solid var(--ace-border);padding-top:16px;margin-top:20px}.related-records{border-top:1px solid var(--ace-border);margin-top:24px;padding-top:16px}.related-records h3{font-size:16px}.related-records button{display:grid;gap:4px;text-align:left;width:100%;white-space:normal;margin:8px 0}.related-records strong,.related-records small{display:block}.related-records small{font-size:14px;color:var(--ace-text-subtle)}
</style>
