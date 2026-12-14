<template>
  <section class="search-panel">
    <header class="search-panel__header">
      <h3>{{ title }}</h3>
      <AceButton v-if="closable" variant="quiet" size="sm" @click="$emit('close')">Close</AceButton>
    </header>
    <AceTextInput v-model="query" :placeholder="placeholder" />
    <ul v-if="results.length" class="search-panel__results">
      <li v-for="item in results" :key="item.id">
        <button type="button" @click="$emit('select', item)">
          <strong>{{ item.label }}</strong>
          <small v-if="item.meta">{{ item.meta }}</small>
        </button>
      </li>
    </ul>
    <p v-else class="search-panel__empty">No matching results</p>
  </section>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import AceButton from './AceButton.vue'
import AceTextInput from './AceTextInput.vue'

export type SearchItem = {
  id: string
  label: string
  meta?: string
}

const props = withDefaults(
  defineProps<{
    items: SearchItem[]
    title?: string
    placeholder?: string
    closable?: boolean
  }>(),
  {
    title: 'Search',
    placeholder: 'Search by name',
    closable: false,
  },
)

defineEmits<{
  close: []
  select: [item: SearchItem]
}>()

const query = ref('')
const results = computed(() => {
  const needle = query.value.trim().toLowerCase()
  if (!needle) return props.items.slice(0, 5)
  return props.items.filter((item) => `${item.label} ${item.meta ?? ''}`.toLowerCase().includes(needle)).slice(0, 8)
})
</script>

<style scoped>
.search-panel {
  display: grid;
  gap: 0.75rem;
  border: 1px solid var(--ace-border);
  border-radius: var(--ace-radius-lg);
  background: var(--ace-bg-elevated);
  padding: 0.8rem;
}

.search-panel__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}

.search-panel h3 {
  margin: 0;
  font-family: var(--ace-font-heading);
  font-size: 1rem;
}

.search-panel__results {
  display: grid;
  gap: 0.35rem;
  margin: 0;
  padding: 0;
  list-style: none;
}

.search-panel__results button {
  display: block;
  width: 100%;
  border-radius: var(--ace-radius-md);
  background: transparent;
  color: var(--ace-text);
  padding: 0.55rem 0.65rem;
  text-align: left;
  cursor: pointer;
}

.search-panel__results button:hover {
  background: var(--ace-surface-hover);
}

.search-panel__results strong,
.search-panel__results small {
  display: block;
}

.search-panel__results small,
.search-panel__empty {
  color: var(--ace-text-subtle);
}

.search-panel__empty {
  margin: 0;
  font-size: 0.82rem;
}
</style>
