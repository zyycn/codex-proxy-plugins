import type { ManagementBridge } from '../api/request'
import { applyTheme, createTheme } from '@codex-proxy/ui/theme'
import { createApp } from 'vue'
import { validateMessage } from '../api/modules/echo'
import Preview from './Preview.vue'

function json(status: number, value: unknown) {
  return {
    status,
    contentType: 'application/json',
    body: new TextEncoder().encode(JSON.stringify(value)).buffer,
  }
}

export function startPreview() {
  const params = new URLSearchParams(window.location.search)
  const scheme = params.get('theme') === 'dark'
    ? 'dark'
    : 'light'
  applyTheme(document.documentElement, createTheme({ scheme }))

  const bridge: ManagementBridge = {
    version: 2,
    async request({ method, path, body }) {
      await new Promise(resolve => window.setTimeout(resolve, 250))
      if (method !== 'POST' || path !== 'api/echo') {
        return json(404, {
          error: { message: '未找到管理路由' },
        })
      }

      const { message } = JSON.parse(body)
      const error = typeof message === 'string'
        ? validateMessage(message)
        : '请发送文本'
      return error
        ? json(400, {
            error: { message: error },
          })
        : json(200, { message })
    },
  }
  Object.defineProperty(window, 'codexProxyPlugin', { value: bridge, configurable: true })
  createApp(Preview).mount('#app')
}
