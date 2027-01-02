<script setup lang="ts">
import { ZIconButton } from '@codex-proxy/ui'
import { applyTheme, createTheme } from '@codex-proxy/ui/theme'
import { ArrowUpRight, Moon, Sun } from '@lucide/vue'
import { shallowRef, watchEffect } from 'vue'
import { RouterLink } from 'vue-router'
import logo from '@/assets/logo.svg'

const dark = shallowRef(window.matchMedia('(prefers-color-scheme: dark)').matches)
watchEffect(() => {
  applyTheme(document.documentElement, createTheme({
    scheme: dark.value ? 'dark' : 'light',
    colorId: 'relay-blue',
  }))
})
</script>

<template>
  <header class="bg-z-bg-container">
    <div class="mx-auto flex h-16 max-w-6xl items-center gap-4 px-4 sm:px-7">
      <RouterLink to="/" class="mr-auto flex items-center gap-2 rounded-z">
        <img :src="logo" alt="" class="size-8">
        <span class="text-z-lg font-emphasis">Codex Proxy</span>
      </RouterLink>
      <a class="flex items-center gap-1 rounded-z text-z-sm text-z-text-secondary hover:text-z-primary-text" href="https://github.com/zyycn/codex-proxy-rs/tree/f2ea12c146c916ebe8908ffa0402ba213e83ec96/backend/crates/gateway-plugin/sdk" target="_blank" rel="noopener noreferrer">
        SDK 文档 <ArrowUpRight class="size-4" aria-hidden="true" />
      </a>
      <ZIconButton :aria-label="dark ? '切换浅色' : '切换深色'" @click="dark = !dark">
        <component :is="dark ? Sun : Moon" class="size-4" />
      </ZIconButton>
    </div>
  </header>
</template>
