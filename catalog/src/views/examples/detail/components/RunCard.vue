<script setup lang="ts">
import type { Example } from '@/api/modules/examples'
import { ZCard } from '@codex-proxy/ui'
import { Terminal } from '@lucide/vue'
import CodeSnippet from '@/components/CodeSnippet.vue'

const { example } = defineProps<{ example: Example }>()
const command = `cd examples/${example.slug}\ncargo +1.99.1 test --locked --manifest-path backend/Cargo.toml`
</script>

<template>
  <ZCard body-class="grid min-w-0 gap-4">
    <h2 class="m-0 flex items-center gap-2 font-emphasis">
      <Terminal class="size-4" aria-hidden="true" />本地运行
    </h2>
    <CodeSnippet :code="command" label="命令" wrap />
    <span class="font-emphasis">宿主条件</span>
    <span class="font-mono text-z-sm">{{ example.engine }}</span>
    <span class="text-z-text-secondary">{{ example.requirement }}</span>
  </ZCard>
</template>
