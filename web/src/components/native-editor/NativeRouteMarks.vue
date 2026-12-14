<script setup lang="ts">
import type {RouteMark} from '../../../../contracts/editor-generated';
defineProps<{marks:RouteMark[]}>();
</script>
<template><g v-for="(mark,index) in marks" :key="index" class="native-signal-mark" :transform="`translate(${mark.point.x} ${mark.point.y})`" aria-hidden="true"><circle v-if="mark.kind==='join'" r="3.5"/><template v-else><path class="bridge-gap" :d="mark.vertical?'M0 -7 V7':'M-7 0 H7'"/><path class="bridge" :d="mark.vertical?'M0 -7 Q10 0 0 7':'M-7 0 Q0 -10 7 0'"/></template></g></template>
<style scoped>
.native-signal-mark circle{fill:var(--ace-secondary)}.bridge-gap{fill:none;stroke:var(--ace-bg);stroke-width:5}.bridge{fill:none;stroke:var(--ace-secondary);stroke-width:1.8}
</style>
