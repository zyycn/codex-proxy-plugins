import { createApp } from 'vue'
import App from './App.vue'
import '@codex-proxy/ui/styles.css'
import './styles/index.css'

if (import.meta.env.DEV && !window.codexProxyPlugin) {
  void import('./preview').then(({ startPreview }) => startPreview())
}
else {
  createApp(App).mount('#app')
}
