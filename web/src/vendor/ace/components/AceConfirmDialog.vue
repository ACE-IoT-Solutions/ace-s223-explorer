<template>
  <AceModal :open="open" :title="title" :eyebrow="tone === 'danger' ? 'Needs confirmation' : 'Confirm action'" @close="$emit('cancel')">
    <p class="confirm-message">{{ message }}</p>
    <template #footer>
      <AceButton variant="ghost" @click="$emit('cancel')">{{ cancelText }}</AceButton>
      <AceButton :variant="tone === 'danger' ? 'danger' : 'primary'" :loading="loading" @click="$emit('confirm')">
        {{ confirmText }}
      </AceButton>
    </template>
  </AceModal>
</template>

<script setup lang="ts">
import AceButton from './AceButton.vue'
import AceModal from './AceModal.vue'

withDefaults(
  defineProps<{
    open: boolean
    title?: string
    message?: string
    confirmText?: string
    cancelText?: string
    tone?: 'default' | 'danger'
    loading?: boolean
  }>(),
  {
    title: 'Confirm',
    message: 'Are you sure you want to continue?',
    confirmText: 'Confirm',
    cancelText: 'Cancel',
    tone: 'default',
    loading: false,
  },
)

defineEmits<{
  confirm: []
  cancel: []
}>()
</script>

<style scoped>
.confirm-message {
  margin: 0;
}
</style>
