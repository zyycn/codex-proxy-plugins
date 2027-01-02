<script setup lang="ts">
import { ZButton, ZCard, ZConfigProvider, ZFormItem, ZInput } from '@codex-proxy/ui'
import { zhHans } from '@codex-proxy/ui/locale'
import { Check, Send } from '@lucide/vue'
import { shallowRef } from 'vue'
import { echo, validateMessage } from './api/modules/echo'

const message = shallowRef('你好，插件')
const pending = shallowRef(false)
const fieldError = shallowRef('')
const requestError = shallowRef('')
const result = shallowRef('')

function resetFeedback() {
  fieldError.value = ''
  requestError.value = ''
  result.value = ''
}

async function send() {
  if (pending.value)
    return

  resetFeedback()
  fieldError.value = validateMessage(message.value)
  if (fieldError.value)
    return

  pending.value = true
  try {
    result.value = await echo(message.value)
  }
  catch (error) {
    requestError.value = error instanceof Error
      ? error.message
      : '回显请求失败'
  }
  finally {
    pending.value = false
  }
}
</script>

<template>
  <ZConfigProvider :locale="zhHans">
    <main class="min-w-0 font-sans text-z text-z-text">
      <ZCard>
        <form class="grid gap-5" @submit.prevent="send">
          <div class="grid min-w-0 items-end gap-x-3 sm:grid-cols-[minmax(0,1fr)_auto]" :class="fieldError ? 'gap-y-7 sm:mb-3' : 'gap-y-3'">
            <ZFormItem label="发送内容" :error="fieldError">
              <ZInput
                v-model="message"
                :readonly="pending"
                placeholder="输入要原样返回的文本"
                clearable
                @update:model-value="resetFeedback"
              />
            </ZFormItem>
            <ZButton type="primary" native-type="submit" :icon="Send" :loading="pending">
              发送文本
            </ZButton>
          </div>
          <div class="grid min-w-0 gap-2">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <span id="result-label" class="font-emphasis">接口回复</span>
              <span v-if="result" class="inline-flex items-center gap-1 text-z-sm text-z-success-text">
                <Check class="size-4" aria-hidden="true" />
                与输入一致
              </span>
            </div>
            <output aria-labelledby="result-label" class="min-w-0 rounded-z bg-z-fill-quaternary p-4 wrap-anywhere">
              <span v-if="pending" class="text-z-text-secondary">正在等待回复…</span>
              <span v-else-if="requestError" class="text-z-error-text">{{ requestError }}</span>
              <span v-else-if="result" class="whitespace-pre-wrap">{{ result }}</span>
              <span v-else class="text-z-text-secondary">发送后在这里查看回复</span>
            </output>
          </div>
        </form>
      </ZCard>
    </main>
  </ZConfigProvider>
</template>
