<script setup lang="ts">
import type { Example } from '@/api/modules/examples'
import { ZPageHeader, ZTag } from '@codex-proxy/ui'
import { ArrowLeft } from '@lucide/vue'
import { RouterLink } from 'vue-router'
import ReplayCard from './components/ReplayCard.vue'
import RunCard from './components/RunCard.vue'
import SourceCard from './components/SourceCard.vue'

defineProps<{ example: Example }>()
</script>

<template>
  <RouterLink to="/" class="flex w-fit items-center gap-2 rounded-z text-z-sm text-z-text-secondary hover:text-z-primary-text">
    <ArrowLeft class="size-4" aria-hidden="true" />全部示例
  </RouterLink>
  <ZPageHeader :title="example.title" :description="example.description">
    <template #actions>
      <ZTag class="font-mono">
        {{ example.capability }} v{{ example.version }}
      </ZTag>
    </template>
  </ZPageHeader>
  <ReplayCard :example="example" />
  <div class="grid min-w-0 items-start gap-5 lg:grid-cols-[minmax(0,1fr)_22rem]">
    <SourceCard :example="example" />
    <RunCard :example="example" />
  </div>
</template>
