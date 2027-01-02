<script setup lang="ts">
import type { Account } from '@/api/modules/examples'
import { defineTableColumns, ZTable, ZTag } from '@codex-proxy/ui'
import { Check } from '@lucide/vue'

defineProps<{ rows: Account[], selected: string }>()
const columns = defineTableColumns<Account>([
  {
    key: 'name',
    label: '账号',
    kind: 'identity',
    minWidth: 120,
  },
  { key: 'load', label: '在途请求', width: 100 },
  { key: 'weight', label: '权重', width: 80 },
  { key: 'available', label: '状态', width: 115 },
])
</script>

<template>
  <div class="hidden sm:block">
    <ZTable :data="rows" :columns="columns" row-key="name">
      <template #name="{ row }">
        <div class="flex items-center gap-2">
          <span class="font-emphasis">{{ row.name }}</span>
          <ZTag v-if="row.pinned" size="small">
            固定
          </ZTag>
          <Check v-if="row.name === selected" class="size-4 text-z-success-text" aria-label="选中" />
        </div>
      </template>
      <template #available="{ row }">
        <ZTag size="small" :type="row.available ? 'success' : 'warning'">
          {{ row.available ? '可用' : '已满载' }}
        </ZTag>
      </template>
    </ZTable>
  </div>
  <div class="grid gap-2 sm:hidden">
    <div v-for="row in rows" :key="row.name" class="grid gap-2 rounded-z bg-z-fill-quaternary p-3">
      <div class="flex items-center gap-2">
        <span class="font-emphasis">{{ row.name }}</span>
        <ZTag v-if="row.pinned" size="small">
          固定
        </ZTag>
        <Check v-if="row.name === selected" class="size-4 text-z-success-text" aria-label="选中" />
        <span class="ml-auto">{{ row.available ? '可用' : '已满载' }}</span>
      </div>
      <span class="text-z-sm text-z-text-secondary">在途请求 {{ row.load }} · 权重 {{ row.weight }}</span>
    </div>
  </div>
</template>
