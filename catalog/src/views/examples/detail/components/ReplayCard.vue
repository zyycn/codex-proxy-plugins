<script setup lang="ts">
import type { Example } from '@/api/modules/examples'
import { ZCard, ZSegmented, ZSelect } from '@codex-proxy/ui'
import { ArrowRight } from '@lucide/vue'
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import CandidateTable from './CandidateTable.vue'

const { example } = defineProps<{ example: Example }>()
const route = useRoute()
const router = useRouter()
const options = example.cases.map(({ id, label }) => ({ value: id, label }))
const sample = computed(() => example.cases.find(item => item.id === route.query.scene) ?? example.cases[0]!)
const scene = computed({
  get: () => sample.value.id,
  set: (id: string) => {
    void router.replace({
      query: { scene: id },
    })
  },
})
</script>

<template>
  <ZCard body-class="grid min-w-0 gap-5">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <h2 class="m-0 font-emphasis">
        样例回放
      </h2>
      <ZSegmented v-model="scene" class="hidden md:flex" :options="options" aria-label="切换场景" />
      <div class="w-44 md:hidden">
        <ZSelect v-model="scene" :options="options" aria-label="选择场景" />
      </div>
    </div>
    <div aria-live="polite" class="grid min-w-0 gap-4">
      <CandidateTable v-if="sample.rows" :rows="sample.rows" :selected="sample.output" />
      <div class="grid min-w-0 items-stretch gap-3 sm:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)]">
        <div class="grid content-start gap-2 rounded-z bg-z-fill-quaternary p-4">
          <div class="flex flex-wrap justify-between gap-2 text-z-sm text-z-text-secondary">
            <span>{{ example.labels[0] }}</span>
            <span>{{ sample.detail }}</span>
          </div>
          <span class="font-mono wrap-anywhere">{{ sample.input }}</span>
        </div>
        <ArrowRight class="size-4 self-center justify-self-center rotate-90 text-z-text-secondary sm:rotate-0" aria-hidden="true" />
        <div class="grid content-start gap-2 rounded-z bg-z-fill-quaternary p-4">
          <div class="flex flex-wrap justify-between gap-2 text-z-sm text-z-text-secondary">
            <span>{{ example.labels[1] }}</span>
            <span class="font-mono" :class="/^HTTP [45]/.test(sample.status) ? 'text-z-error-text' : 'text-z-primary-text'">{{ sample.status }}</span>
          </div>
          <span class="font-mono wrap-anywhere">{{ sample.output }}</span>
        </div>
      </div>
      <p class="m-0 text-z-text-secondary">
        {{ sample.explanation }}
      </p>
    </div>
  </ZCard>
</template>
