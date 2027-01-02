<script setup lang="ts">
import type { Example } from '@/api/modules/examples'
import { ZCard, ZSelect } from '@codex-proxy/ui'
import { CodeXml } from '@lucide/vue'
import { computed, shallowRef } from 'vue'
import CodeSnippet from '@/components/CodeSnippet.vue'

const { example } = defineProps<{ example: Example }>()
const file = shallowRef(example.source)
const source = computed(() => example.files.find(item => item.path === file.value)!)
const files = example.files.map(item => ({ value: item.path, label: item.path }))
</script>

<template>
  <ZCard body-class="grid min-w-0 gap-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <h2 class="m-0 flex items-center gap-2 font-emphasis">
        <CodeXml class="size-4" aria-hidden="true" />示例源码
      </h2>
      <ZSelect v-model="file" class="w-full sm:w-64" :options="files" aria-label="源码文件" />
    </div>
    <CodeSnippet :key="file" :code="source.code" label="源码" />
  </ZCard>
</template>
