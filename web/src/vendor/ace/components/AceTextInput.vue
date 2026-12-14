<template>
  <input
    class="ace-input"
    :type="type"
    :value="modelValue"
    :placeholder="placeholder"
    :autocomplete="autocomplete"
    @input="$emit('update:modelValue', ($event.target as HTMLInputElement).value)"
  />
</template>

<script setup lang="ts">
withDefaults(
  defineProps<{
    modelValue: string
    placeholder?: string
    type?: string
    autocomplete?: string
  }>(),
  {
    placeholder: '',
    type: 'text',
    autocomplete: 'off',
  },
)

defineEmits<{
  'update:modelValue': [value: string]
}>()
</script>

<style scoped>
.ace-input {
  width: 100%;
  min-height: 2.6rem;
  border: 1px solid var(--ace-control-border);
  border-radius: var(--ace-radius-md);
  background: var(--ace-control-bg);
  color: var(--ace-text);
  padding: 0.58rem 0.75rem;
  transition: border-color 140ms ease, box-shadow 140ms ease, background-color 140ms ease;
}

.ace-input::placeholder {
  color: var(--ace-text-subtle);
}

.ace-input:focus {
  outline: 0;
  border-color: var(--ace-focus-border);
  box-shadow: 0 0 0 3px var(--ace-focus);
  background: var(--ace-control-focus-bg);
}
</style>
