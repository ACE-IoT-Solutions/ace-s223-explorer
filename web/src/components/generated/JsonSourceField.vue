<script setup lang="ts">
import { AceField } from '../../vendor/ace';
withDefaults(defineProps<{ id: string; label: string; modelValue: string; hint?: string; rows?: number }>(), { rows: 8 });
defineEmits<{ 'update:modelValue': [value: string] }>();
</script>
<template>
  <AceField :for="id" :label="label" :hint="hint" class="json-source-field">
    <textarea :id="id" :value="modelValue" :rows="rows" spellcheck="false" @input="$emit('update:modelValue', ($event.target as HTMLTextAreaElement).value)" />
  </AceField>
</template>
<style scoped>
/* The shared library has no multiline input. AceField owns the label/hint;
   the native textarea retains multiline editing with semantic control tokens. */
.json-source-field{margin:1.2rem 0;min-width:0}
textarea{min-height:9rem}
</style>
