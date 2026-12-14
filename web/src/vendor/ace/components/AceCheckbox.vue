<template>
  <label class="ace-checkbox" :class="{ 'ace-checkbox--disabled': disabled }">
    <input
      ref="input"
      class="ace-checkbox__input"
      type="checkbox"
      :checked="modelValue"
      :disabled="disabled"
      :required="required"
      :name="name || undefined"
      :value="value"
      @change="onChange"
    />
    <span class="ace-checkbox__control" aria-hidden="true">
      <svg v-if="indeterminate" viewBox="0 0 12 12">
        <path d="M2.5 6h7" />
      </svg>
      <svg v-else viewBox="0 0 12 12">
        <path d="m2.2 6.1 2.3 2.3 5.3-5.2" />
      </svg>
    </span>
    <span class="ace-checkbox__copy">
      <span class="ace-checkbox__label"><slot>{{ label }}</slot></span>
      <span v-if="description || $slots.description" class="ace-checkbox__description">
        <slot name="description">{{ description }}</slot>
      </span>
    </span>
  </label>
</template>

<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'

const props = withDefaults(
  defineProps<{
    modelValue: boolean
    label?: string
    description?: string
    disabled?: boolean
    indeterminate?: boolean
    required?: boolean
    name?: string
    value?: string
  }>(),
  {
    label: '',
    description: '',
    disabled: false,
    indeterminate: false,
    required: false,
    name: '',
    value: 'on',
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
}>()

const input = ref<HTMLInputElement | null>(null)

function syncIndeterminate() {
  if (input.value) input.value.indeterminate = props.indeterminate
}

function onChange(event: Event) {
  emit('update:modelValue', (event.target as HTMLInputElement).checked)
}

onMounted(syncIndeterminate)
watch(() => [props.indeterminate, props.modelValue], syncIndeterminate, { flush: 'post' })
</script>

<style scoped>
.ace-checkbox {
  display: inline-flex;
  align-items: flex-start;
  gap: 0.65rem;
  color: var(--ace-text);
  cursor: pointer;
  user-select: none;
}

.ace-checkbox__input {
  position: absolute;
  width: 1px;
  height: 1px;
  opacity: 0;
  pointer-events: none;
}

.ace-checkbox__control {
  display: inline-grid;
  flex: 0 0 auto;
  place-items: center;
  width: 1.25rem;
  height: 1.25rem;
  margin-top: 0.08rem;
  border: 1px solid var(--ace-border-strong);
  border-radius: var(--ace-radius-sm);
  background: var(--ace-control-bg);
  color: var(--ace-on-primary);
  transition: background-color 140ms ease, border-color 140ms ease, box-shadow 140ms ease;
}

.ace-checkbox__control svg {
  width: 0.85rem;
  height: 0.85rem;
  fill: none;
  stroke: currentColor;
  stroke-linecap: round;
  stroke-linejoin: round;
  stroke-width: 2.2;
  opacity: 0;
  transform: scale(0.7);
  transition: opacity 120ms ease, transform 120ms ease;
}

.ace-checkbox__input:checked + .ace-checkbox__control,
.ace-checkbox__input:indeterminate + .ace-checkbox__control {
  border-color: var(--ace-primary-border);
  background: var(--ace-primary);
}

.ace-checkbox__input:checked + .ace-checkbox__control svg,
.ace-checkbox__input:indeterminate + .ace-checkbox__control svg {
  opacity: 1;
  transform: scale(1);
}

.ace-checkbox__input:focus-visible + .ace-checkbox__control {
  border-color: var(--ace-secondary);
  box-shadow: 0 0 0 3px var(--ace-focus);
}

.ace-checkbox:hover .ace-checkbox__control {
  border-color: var(--ace-focus-border);
}

.ace-checkbox__copy {
  display: grid;
  gap: 0.15rem;
}

.ace-checkbox__label {
  font-size: 0.84rem;
  font-weight: 700;
  line-height: 1.35;
}

.ace-checkbox__description {
  color: var(--ace-text-subtle);
  font-size: 0.74rem;
  line-height: 1.4;
}

.ace-checkbox--disabled {
  cursor: not-allowed;
  opacity: 0.5;
}

.ace-checkbox--disabled:hover .ace-checkbox__control {
  border-color: var(--ace-border-strong);
}
</style>
