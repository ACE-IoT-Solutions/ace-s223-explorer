<template>
  <label class="ace-toggle" :class="{ 'ace-toggle--disabled': disabled }">
    <span class="ace-toggle__copy">
      <span class="ace-toggle__label"><slot>{{ label }}</slot></span>
      <span v-if="description || $slots.description" class="ace-toggle__description">
        <slot name="description">{{ description }}</slot>
      </span>
    </span>
    <input
      class="ace-toggle__input"
      type="checkbox"
      role="switch"
      :checked="modelValue"
      :disabled="disabled"
      :required="required"
      :name="name || undefined"
      :value="value"
      @change="$emit('update:modelValue', ($event.target as HTMLInputElement).checked)"
    />
    <span class="ace-toggle__track" aria-hidden="true">
      <span class="ace-toggle__thumb" />
    </span>
  </label>
</template>

<script setup lang="ts">
withDefaults(
  defineProps<{
    modelValue: boolean
    label?: string
    description?: string
    disabled?: boolean
    required?: boolean
    name?: string
    value?: string
  }>(),
  {
    label: '',
    description: '',
    disabled: false,
    required: false,
    name: '',
    value: 'on',
  },
)

defineEmits<{
  'update:modelValue': [value: boolean]
}>()
</script>

<style scoped>
.ace-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  color: var(--ace-text);
  cursor: pointer;
  user-select: none;
}

.ace-toggle__copy {
  display: grid;
  gap: 0.15rem;
}

.ace-toggle__label {
  font-size: 0.84rem;
  font-weight: 700;
  line-height: 1.35;
}

.ace-toggle__description {
  color: var(--ace-text-subtle);
  font-size: 0.74rem;
  line-height: 1.4;
}

.ace-toggle__input {
  position: absolute;
  width: 1px;
  height: 1px;
  opacity: 0;
  pointer-events: none;
}

.ace-toggle__track {
  display: flex;
  flex: 0 0 auto;
  align-items: center;
  width: 2.55rem;
  height: 1.45rem;
  border: 1px solid var(--ace-border-strong);
  border-radius: 999px;
  background: var(--ace-bg-soft);
  padding: 0.17rem;
  transition: background-color 140ms ease, border-color 140ms ease, box-shadow 140ms ease;
}

.ace-toggle__thumb {
  width: 0.98rem;
  height: 0.98rem;
  border-radius: 50%;
  background: var(--ace-text-muted);
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.38);
  transition: background-color 140ms ease, transform 160ms ease;
}

.ace-toggle__input:checked + .ace-toggle__track {
  border-color: var(--ace-primary-border);
  background: var(--ace-primary);
}

.ace-toggle__input:checked + .ace-toggle__track .ace-toggle__thumb {
  background: var(--ace-on-primary);
  transform: translateX(1.08rem);
}

.ace-toggle__input:focus-visible + .ace-toggle__track {
  border-color: var(--ace-secondary);
  box-shadow: 0 0 0 3px var(--ace-focus);
}

.ace-toggle:hover .ace-toggle__track {
  border-color: var(--ace-focus-border);
}

.ace-toggle--disabled {
  cursor: not-allowed;
  opacity: 0.5;
}

.ace-toggle--disabled:hover .ace-toggle__track {
  border-color: var(--ace-border-strong);
}
</style>
