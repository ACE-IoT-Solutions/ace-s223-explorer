<template>
  <div class="multi">
    <div class="multi__search">
      <AceTextInput v-model="query" :placeholder="placeholder" />
    </div>
    <div class="multi__selected" aria-live="polite">
      <AceBadge v-for="option in selectedOptions" :key="option.value" tone="info">
        {{ option.label }}
        <button class="multi__chip-button" type="button" :aria-label="`Remove ${option.label}`" @click="toggle(option.value)">x</button>
      </AceBadge>
      <span v-if="!selectedOptions.length" class="multi__empty">No selections</span>
    </div>
    <ul class="multi__list">
      <li v-for="option in filteredOptions" :key="option.value">
        <button class="multi__option" type="button" :aria-pressed="modelValue.includes(option.value)" @click="toggle(option.value)">
          <span>
            <strong>{{ option.label }}</strong>
            <small v-if="option.description">{{ option.description }}</small>
          </span>
          <span class="multi__check">{{ modelValue.includes(option.value) ? 'Selected' : 'Add' }}</span>
        </button>
      </li>
    </ul>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import AceBadge from './AceBadge.vue'
import AceTextInput from './AceTextInput.vue'

export type SelectOption = {
  label: string
  value: string
  description?: string
}

const props = withDefaults(
  defineProps<{
    modelValue: string[]
    options: SelectOption[]
    placeholder?: string
  }>(),
  {
    placeholder: 'Search options',
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: string[]]
}>()

const query = ref('')

const selectedOptions = computed(() => props.options.filter((option) => props.modelValue.includes(option.value)))
const filteredOptions = computed(() => {
  const needle = query.value.trim().toLowerCase()
  if (!needle) return props.options
  return props.options.filter((option) => `${option.label} ${option.description ?? ''}`.toLowerCase().includes(needle))
})

function toggle(value: string) {
  emit('update:modelValue', props.modelValue.includes(value) ? props.modelValue.filter((item) => item !== value) : [...props.modelValue, value])
}
</script>

<style scoped>
.multi {
  display: grid;
  gap: 0.75rem;
}

.multi__selected {
  display: flex;
  flex-wrap: wrap;
  gap: 0.45rem;
  min-height: 1.8rem;
  align-items: center;
}

.multi__empty {
  color: var(--ace-text-subtle);
  font-size: 0.8rem;
}

.multi__chip-button {
  margin-left: 0.35rem;
  background: transparent;
  color: inherit;
  cursor: pointer;
  font-weight: 800;
}

.multi__list {
  display: grid;
  gap: 0.4rem;
  max-height: 15rem;
  margin: 0;
  padding: 0;
  overflow: auto;
  list-style: none;
}

.multi__option {
  display: flex;
  width: 100%;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  border: 1px solid var(--ace-border);
  border-radius: var(--ace-radius-md);
  background: var(--ace-control-bg);
  color: var(--ace-text);
  padding: 0.65rem 0.75rem;
  text-align: left;
  cursor: pointer;
}

.multi__option:hover,
.multi__option[aria-pressed='true'] {
  border-color: var(--ace-secondary-border);
  background: var(--ace-secondary-soft);
}

.multi__option strong,
.multi__option small {
  display: block;
}

.multi__option small {
  margin-top: 0.15rem;
  color: var(--ace-text-subtle);
}

.multi__check {
  color: var(--ace-primary-text);
  font-size: 0.75rem;
  font-weight: 800;
}
</style>
