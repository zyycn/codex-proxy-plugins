import antfu from '@antfu/eslint-config'

export default antfu({
  type: 'app',
  ignores: ['**/dist/**', '**/pnpm-workspace.yaml'],
  formatters: { css: true, html: true },
  typescript: true,
  vue: { a11y: true },
})
