<script setup lang="ts">
import { ref, watch } from 'vue'

const props = defineProps<{ modelValue: string | number }>()
const emit = defineEmits<{ commit: [value: string] }>()
const draft = ref(String(props.modelValue))
watch(() => props.modelValue, value => { draft.value = String(value) })
function input(event: Event) { draft.value = (event.target as HTMLInputElement).value }
function commit() { emit('commit', draft.value) }
</script>

<template>
  <input v-bind="$attrs" :value="draft" @input="input" @change="commit" />
</template>
