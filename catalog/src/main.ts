import { createApp } from 'vue'
import App from './App.vue'
import { router } from './router'
import '@fontsource-variable/inter'
import '@fontsource-variable/jetbrains-mono'
import '@codex-proxy/ui/styles.css'
import './styles/index.css'

createApp(App).use(router).mount('#app')
