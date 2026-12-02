<script setup lang="ts">
import { computed } from "vue";
const props = defineProps<{ text: string }>();
const parts = computed(() => props.text.split(/(`[^`]+`|\*\*[^*]+\*\*)/g).map(text => ({
  code: text.startsWith("`") && text.endsWith("`") && text.length > 2,
  strong: text.startsWith("**") && text.endsWith("**") && text.length > 4,
  text,
})));
</script>

<template><template v-for="(part, index) in parts" :key="index"><code v-if="part.code">{{ part.text.slice(1, -1) }}</code><strong v-else-if="part.strong">{{ part.text.slice(2, -2) }}</strong><template v-else>{{ part.text }}</template></template></template>

<style scoped>
code { overflow-wrap: anywhere; white-space: normal; }
</style>
