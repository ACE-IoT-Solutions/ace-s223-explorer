<template>
  <span v-if="darkUrl && lightUrl" class="ace-icon">
    <img v-if="darkUrl === lightUrl" :src="darkUrl" :alt="label" />
    <template v-else>
      <img class="ace-icon__dark" :src="darkUrl" :alt="label" />
      <img class="ace-icon__light" :src="lightUrl" :alt="label" />
    </template>
  </span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { iconUrl } from '../lib/iconLibrary'

const props = withDefaults(defineProps<{ name: string; label?: string }>(), { label: '' })
const darkUrl = computed(() => iconUrl(props.name, 'dark'))
const lightUrl = computed(() => iconUrl(props.name, 'light'))
</script>

<style scoped>
.ace-icon {
  display: inline-block;
  flex: 0 0 auto;
  width: 1.5rem;
  height: 1.5rem;
  vertical-align: middle;
}

.ace-icon img {
  width: 100%;
  height: 100%;
  object-fit: contain;
}

/* Only the displayed image participates in the accessibility tree. CSS also
   honors nested theme regions without reading global state or the OS theme. */
.ace-icon__dark { display: var(--ace-icon-dark-display, block); }
.ace-icon__light { display: var(--ace-icon-light-display, none); }
</style>
