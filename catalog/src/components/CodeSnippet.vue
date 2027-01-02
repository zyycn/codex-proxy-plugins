<script setup lang="ts">
import { ZIconButton } from '@codex-proxy/ui'
import { Check, Copy } from '@lucide/vue'
import { onUnmounted, shallowRef } from 'vue'

const { code, label, wrap } = defineProps<{ code: string, label: string, wrap?: boolean }>()
const feedback = shallowRef('')
let timer: number | undefined

async function copy() {
  try {
    await navigator.clipboard.writeText(code)
    feedback.value = '已复制'
  }
  catch {
    feedback.value = '请手动选择并复制'
  }
  window.clearTimeout(timer)
  timer = window.setTimeout(() => feedback.value = '', 2400)
}
onUnmounted(() => window.clearTimeout(timer))
</script>

<template>
  <div class="relative min-w-0 rounded-z bg-z-fill-quaternary">
    <pre class="max-h-96 overflow-auto p-4 pr-12 font-mono text-z-sm leading-relaxed" :class="{ 'whitespace-pre-wrap wrap-anywhere': wrap }"><code>{{ code }}</code></pre>
    <div class="absolute top-2 right-2 flex items-center gap-1 rounded-z bg-z-bg-container">
      <span v-if="feedback" role="status" class="pl-2 text-z-sm">{{ feedback }}</span>
      <ZIconButton :aria-label="`复制${label}`" text @click="copy">
        <component :is="feedback === '已复制' ? Check : Copy" class="size-4" />
      </ZIconButton>
    </div>
  </div>
</template>
