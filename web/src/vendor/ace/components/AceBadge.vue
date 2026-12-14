<template>
  <span class="ace-badge" :class="`ace-badge--${tone}`">
    <slot />
  </span>
</template>

<script setup lang="ts">
withDefaults(
  defineProps<{
    tone?: 'neutral' | 'success' | 'warning' | 'danger' | 'info'
  }>(),
  {
    tone: 'neutral',
  },
)
</script>

<style scoped>
.ace-badge {
  display: inline-flex;
  align-items: center;
  min-height: 1.45rem;
  border: 1px solid var(--ace-border);
  border-radius: 999px;
  padding: 0.18rem 0.55rem;
  font-size: 0.72rem;
  font-weight: 700;
  line-height: 1;
}

.ace-badge--neutral {
  background: var(--ace-surface-hover);
  color: var(--ace-text-muted);
}

.ace-badge--success {
  background: var(--ace-success-soft);
  border-color: var(--ace-success-border);
  color: var(--ace-success-text);
}

.ace-badge--warning {
  background: var(--ace-warning-soft);
  border-color: var(--ace-warning-border);
  color: var(--ace-warning-text);
}

.ace-badge--danger {
  background: var(--ace-danger-soft);
  border-color: var(--ace-danger-border);
  color: var(--ace-danger-text);
}

.ace-badge--info {
  background: var(--ace-secondary-soft);
  border-color: var(--ace-secondary-border);
  color: var(--ace-secondary);
}
</style>
