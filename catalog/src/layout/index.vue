<script setup lang="ts">
import { shallowRef, watch } from 'vue'
import { RouterView, useRoute } from 'vue-router'
import AppHeader from './components/AppHeader.vue'

const route = useRoute()
const content = shallowRef<HTMLElement>()
watch(() => route.name, (name, from) => {
  const backLink = name === 'examples' && typeof from === 'string'
    ? document.getElementById(from)
    : null
  if (backLink)
    backLink.focus()
  else
    content.value?.focus({ preventScroll: true })
}, { flush: 'post' })
</script>

<template>
  <div class="min-h-dvh font-sans text-z text-z-text">
    <AppHeader />
    <main ref="content" tabindex="-1" class="mx-auto grid max-w-6xl min-w-0 gap-5 px-4 py-6 outline-none sm:px-7 sm:py-9">
      <RouterView :key="route.path" />
    </main>
  </div>
</template>
