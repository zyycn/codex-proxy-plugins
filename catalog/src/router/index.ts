import { createRouter, createWebHashHistory } from 'vue-router'
import { routes } from './routes'

export const router = createRouter({
  history: createWebHashHistory(),
  routes,
  scrollBehavior(to, from, saved) {
    if (to.path === from.path)
      return false
    return saved ?? { top: 0 }
  },
})

router.afterEach((to, _from, failure) => {
  if (!failure)
    document.title = `${to.meta.title} · Codex Proxy`
})
