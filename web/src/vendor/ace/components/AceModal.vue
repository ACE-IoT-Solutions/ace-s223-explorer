<template>
  <Teleport to="body">
    <div v-if="open" class="ace-modal" @click.self="$emit('close')">
      <section class="ace-modal__panel" role="dialog" aria-modal="true" :aria-labelledby="titleId">
        <header class="ace-modal__header">
          <div>
            <p v-if="eyebrow" class="ace-modal__eyebrow">{{ eyebrow }}</p>
            <h2 :id="titleId" class="ace-modal__title">{{ title }}</h2>
          </div>
          <AceButton variant="quiet" size="sm" aria-label="Close dialog" @click="$emit('close')">Close</AceButton>
        </header>
        <div class="ace-modal__body">
          <slot />
        </div>
        <footer v-if="$slots.footer" class="ace-modal__footer">
          <slot name="footer" />
        </footer>
      </section>
    </div>
  </Teleport>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import AceButton from './AceButton.vue'

const props = defineProps<{
  open: boolean
  title: string
  eyebrow?: string
}>()

defineEmits<{
  close: []
}>()

const titleId = computed(() => `ace-modal-${props.title.toLowerCase().replace(/[^a-z0-9]+/g, '-')}`)
</script>

<style scoped>
.ace-modal {
  position: fixed;
  inset: 0;
  z-index: 50;
  display: grid;
  place-items: center;
  padding: 1rem;
  background: var(--ace-overlay);
}

.ace-modal__panel {
  width: min(42rem, 100%);
  border: 1px solid var(--ace-border);
  border-radius: var(--ace-radius-lg);
  background: var(--ace-bg-elevated);
  box-shadow: var(--ace-shadow);
}

.ace-modal__header,
.ace-modal__footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 1rem;
}

.ace-modal__header {
  border-bottom: 1px solid var(--ace-border);
}

.ace-modal__footer {
  border-top: 1px solid var(--ace-border);
}

.ace-modal__eyebrow {
  margin: 0 0 0.2rem;
  color: var(--ace-primary-text);
  font-size: 0.72rem;
  font-weight: 800;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.ace-modal__title {
  margin: 0;
  font-family: var(--ace-font-heading);
  font-size: 1.1rem;
}

.ace-modal__body {
  padding: 1rem;
  color: var(--ace-text-muted);
}
</style>
