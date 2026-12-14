<script setup lang="ts">
import {selectSource,sourceLabel} from '../../lib/layers';
import { AceButton } from '../../vendor/ace';
import { computed, ref } from 'vue';
import type { BrickArtifact } from '../../types/artifacts';

const props = defineProps<{ brick: BrickArtifact }>();
const collapsed = ref(true);
const shortIri = (value: string) => value.split(/[\/#]/).filter(Boolean).at(-1) ?? value;
const containers = computed(() => props.brick.containers.filter(container=>!container.projectRoot));
const groupedIds = computed(() => new Set(containers.value.flatMap((container) => [container.sourceId, ...container.members])));
const ungrouped = computed(() => props.brick.entities.filter((entity) => !groupedIds.value.has(entity.sourceId)));
</script>

<template>
  <article class="panel output-panel artifact-panel">
    <div class="panel-heading"><div><span class="eyebrow">BRICK PROJECTION</span><h2>Mapped building view</h2></div><AceButton variant="secondary" size="sm" type="button" @click="collapsed = !collapsed">{{ collapsed ? 'Expand members' : 'Collapse members' }}</AceButton></div>
    <p class="artifact-provenance">Mapped from S223 sources using {{ brick.sourceOntology }} · {{ brick.sourceVersion }}. Source IDs remain visible for traceability.</p>
    <div v-if="brick.entities.length === 0 && containers.length === 0" class="artifact-empty">No Brick entities or containers were generated for this model.</div>
    <div v-else class="brick-tree">
      <section v-for="container in containers" :key="container.sourceId" class="brick-container" :data-source-id="container.sourceId" @click="selectSource(container.sourceId)">
        <div class="brick-row"><strong>{{ container.label }}</strong><span>{{ shortIri(container.classIri) }}</span><code>{{ container.sourceId }}</code></div>
        <ul v-if="!collapsed" class="brick-members"><li v-for="id in container.members" :key="id"><span>{{ brick.entities.find((entity) => entity.sourceId === id)?.label ?? id }}</span><small>{{ shortIri(brick.entities.find((entity) => entity.sourceId === id)?.classIri ?? '') }}</small><code>{{ id }}</code></li></ul>
        <small v-if="collapsed">{{ container.members.length }} mapped members · expand to inspect equipment and source IDs</small>
      </section>
      <section v-if="ungrouped.length" class="brick-container ungrouped"><h3>Mapped equipment without a container</h3><div v-for="entity in ungrouped" :key="entity.sourceId" class="brick-row" :data-source-id="entity.sourceId" @click="selectSource(entity.sourceId)"><strong>{{ entity.label }}</strong><span>{{ shortIri(entity.classIri) }}</span><code>{{ entity.sourceId }}</code></div></section>
    </div>
    <div v-if="brick.relationships.length && !collapsed" class="relationship-list"><h3>Mapped relationships</h3><ul><li v-for="(relationship, index) in brick.relationships" :key="`${relationship.sourceId}-${index}`"><AceButton variant="link" :data-source-id="relationship.sourceId" @click="selectSource(relationship.sourceId)">{{sourceLabel(relationship.sourceId)}}</AceButton><span>{{shortIri(relationship.predicateIri)}}</span><AceButton variant="link" :data-source-id="relationship.targetId" @click="selectSource(relationship.targetId)">{{sourceLabel(relationship.targetId)}}</AceButton></li></ul></div>
    <ul v-if="brick.diagnostics.length" class="artifact-diagnostics"><li v-for="(item, index) in brick.diagnostics" :key="`${item.code}-${index}`"><strong>{{ item.code }}</strong><span>{{ item.message }}</span></li></ul>
  </article>
</template>

