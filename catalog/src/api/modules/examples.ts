export interface Account {
  name: string
  pinned: boolean
  available: boolean
  load: number
  capacity: number
  weight: number
}

interface Spec {
  group: string
  source: string
  requirement: string
  labels: [string, string]
  cases: { id: string, label: string, explanation: string }[]
}

interface Plugin {
  displayName: string
  description: string
  contributes: Record<string, { version: number }>
  engines: { 'codex-proxy-rs': string }
}

interface Result {
  input: string
  output: string
  detail: string
  status: string
  rows?: Account[]
}

// 索引与处理器直接读取当前检出的文件。浏览器不执行 Rust，也不访问网关。
const specs = import.meta.glob<Spec>('../../../../examples/*/example.json', { eager: true, import: 'default' })
const manifests = import.meta.glob<Plugin>('../../../../examples/*/plugin.json', { eager: true, import: 'default' })
const replays = import.meta.glob<Record<string, Result>>('../../../../examples/*/replay.json', { eager: true, import: 'default' })
const sources = import.meta.glob<string>([
  '../../../../examples/*/backend/src/*.rs',
  '../../../../examples/*/backend/tests/main.rs',
  '../../../../examples/*/plugin.json',
  '../../../../examples/*/frontend/src/App.vue',
  '../../../../examples/*/frontend/src/api/modules/*.ts',
  '../../../../examples/*/frontend/src/api/request.ts',
], { eager: true, query: '?raw', import: 'default' })

export const examples = Object.entries(specs).map(([file, spec]) => {
  const dir = file.slice(0, file.lastIndexOf('/'))
  const slug = dir.slice(dir.lastIndexOf('/') + 1)
  const plugin = manifests[`${dir}/plugin.json`]!
  const data = replays[`${dir}/replay.json`]!
  const [capability, api] = Object.entries(plugin.contributes)[0]!
  const frontend = Object.keys(sources)
    .filter(path => path.startsWith(`${dir}/frontend/`))
    .map(path => path.slice(dir.length + 1))
  const files = [
    spec.source,
    'backend/src/main.rs',
    ...frontend,
    'plugin.json',
    'backend/tests/main.rs',
  ]
    .filter(path => sources[`${dir}/${path}`])
    .map(path => ({ path, code: sources[`${dir}/${path}`]! }))
  return {
    ...spec,
    slug,
    files,
    title: plugin.displayName,
    description: plugin.description,
    engine: plugin.engines['codex-proxy-rs'],
    capability,
    version: api.version,
    cases: spec.cases.map(item => ({
      ...item,
      ...data[item.id]!,
    })),
  }
})

export type Example = typeof examples[number]
