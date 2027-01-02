<script setup lang="ts">
import { FlaskConical } from '@lucide/vue'
import App from '../App.vue'
</script>

<template>
  <div class="flex min-w-0 flex-col gap-4 p-4 font-sans md:p-6">
    <div role="note" class="flex items-center gap-2 text-z-sm text-z-text-secondary">
      <FlaskConical class="size-4 shrink-0" aria-hidden="true" />
      独立预览使用模拟数据，不会调用插件
    </div>
    <App />
  </div>
</template>
