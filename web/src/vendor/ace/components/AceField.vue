<template>
  <component :is="$props.for ? 'div' : 'label'" class="ace-field">
    <component :is="$props.for ? 'label' : 'span'" :for="$props.for" class="ace-field__label">{{ label }}</component>
    <span v-if="hint" class="ace-field__hint">{{ hint }}</span>
    <slot />
    <span v-if="error" class="ace-field__error">{{ error }}</span>
  </component>
</template>

<script setup lang="ts">
defineProps<{
  label: string
  for?: string
  hint?: string
  error?: string
}>()
</script>

<style scoped>
.ace-field {
  display: grid;
  gap: 0.38rem;
}

.ace-field__label {
  color: var(--ace-text);
  font-size: 0.8rem;
  font-weight: 700;
}

.ace-field__hint {
  margin-top: -0.2rem;
  color: var(--ace-text-subtle);
  font-size: 0.72rem;
}

.ace-field__error {
  color: var(--ace-danger-text);
  font-size: 0.75rem;
}
</style>
