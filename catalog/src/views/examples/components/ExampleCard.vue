<script setup lang="ts">
import type { Example } from '@/api/modules/examples'
import { ZCard } from '@codex-proxy/ui'
import { ArrowRight, Blocks, Braces, Check, CornerDownRight, MessagesSquare, Network } from '@lucide/vue'
import { RouterLink } from 'vue-router'

defineProps<{ example: Example }>()

const icons = new Map([
  ['scheduler', Network],
  ['middleware', Braces],
  ['management', MessagesSquare],
])
</script>

<template>
  <RouterLink
    :id="`example-${example.slug}`"
    :to="{ name: `example-${example.slug}` }"
    class="group block min-w-0 rounded-z-lg"
    :aria-label="`查看${example.title}`"
  >
    <ZCard class="h-full motion-safe:transition-shadow group-hover:shadow-z-secondary" body-class="flex h-full flex-col gap-4">
      <div class="flex items-center gap-2 text-z-sm font-emphasis text-z-primary-text">
        <component :is="icons.get(example.capability) ?? Blocks" class="size-4" />
        {{ example.group }}
        <ArrowRight aria-hidden="true" class="ml-auto size-4 text-z-text-secondary group-hover:text-z-primary-text" />
      </div>
      <div class="grid gap-1.5">
        <h2 class="m-0 text-z-lg font-emphasis group-hover:text-z-primary-text">
          {{ example.title }}
        </h2>
        <span class="text-z-text-secondary">{{ example.description }}</span>
      </div>
      <div class="mt-auto flex min-h-36 flex-col justify-center gap-3 rounded-z bg-z-fill-quaternary p-4 text-z-sm" aria-hidden="true">
        <template v-if="example.cases[0]?.rows">
          <div v-for="row in example.cases[0].rows" :key="row.name" class="grid grid-cols-[3.5rem_1fr_1rem_1rem] items-center gap-2 font-mono tabular-nums">
            <span>{{ row.name }}</span>
            <div class="h-1.5 rounded-full bg-z-fill-tertiary">
              <div class="h-full rounded-full" :class="row.name === example.cases[0].output ? 'bg-z-primary' : 'bg-z-text-tertiary'" :style="{ width: `${Math.min(100, row.load / row.capacity * 100)}%` }" />
            </div>
            <span class="text-right">{{ row.load }}</span>
            <Check v-if="row.name === example.cases[0].output" class="size-4 text-z-success-text" />
          </div>
        </template>
        <template v-else-if="example.capability === 'management'">
          <span class="flex items-center gap-2 self-start rounded-z bg-z-bg-container px-3 py-2">{{ example.cases[0]?.input }}</span>
          <span class="flex items-center gap-2 self-end rounded-z bg-z-primary-container px-3 py-2 text-z-primary-on-container">
            <CornerDownRight class="size-4" />{{ example.cases[0]?.output }}
          </span>
        </template>
        <template v-else>
          <div class="flex gap-3 rounded-z bg-z-bg-container px-3 py-2 font-mono">
            <span class="text-z-text-secondary">−</span>{{ example.cases[0]?.input }}
          </div>
          <div class="flex gap-3 rounded-z bg-z-success-container px-3 py-2 font-mono text-z-success-on-container">
            <span>+</span>{{ example.cases[0]?.output }}
          </div>
        </template>
      </div>
      <div class="flex flex-wrap items-center justify-between gap-1 text-z-sm text-z-text-secondary">
        <span class="font-mono">{{ example.capability }} v{{ example.version }}</span>
        <span>{{ example.cases.length }} 个场景</span>
      </div>
    </ZCard>
  </RouterLink>
</template>
