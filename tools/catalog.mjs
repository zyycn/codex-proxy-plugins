// 只从通过断言的本地合成场景生成回放。目录不启动插件，也不访问网关。
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

process.chdir(fileURLToPath(new URL('..', import.meta.url)))
const check = process.argv.includes('--check')
const read = path => readFileSync(path, 'utf8')
const json = path => JSON.parse(read(path))
const files = new Map()
const index = []
const identities = new Set()

function validate(sample) {
  for (const key of ['input', 'output', 'status', 'detail'])
    assert.equal(typeof sample[key], 'string', key)
  for (const key of Object.keys(sample))
    assert(['input', 'output', 'status', 'detail', 'rows'].includes(key), key)
  if (sample.rows) {
    assert(Array.isArray(sample.rows))
    for (const row of sample.rows) {
      assert.deepEqual(Object.keys(row).sort(), ['available', 'capacity', 'load', 'name', 'pinned', 'weight'])
      assert(typeof row.name === 'string' && Number.isInteger(row.load) && row.capacity > 0 && Number.isInteger(row.capacity) && Number.isInteger(row.weight))
      assert(typeof row.available === 'boolean' && typeof row.pinned === 'boolean')
    }
  }
}

function collect(slug, temp) {
  const dir = 'examples/' + slug
  if (!existsSync(dir + '/plugin.json')) {
    assert(!existsSync(dir + '/example.json'), dir + ' 缺少插件清单')
    return
  }
  assert.match(slug, /^[a-z0-9][a-z0-9_-]*$/)
  const plugin = json(dir + '/plugin.json')
  assert(plugin.displayName && plugin.description && Object.keys(plugin.contributes).length === 1, dir)
  const id = plugin.publisher + '.' + plugin.name
  assert(!identities.has(id), '重复插件身份 ' + id)
  identities.add(id)
  const spec = json(dir + '/example.json')
  assert.match(spec.source, /^backend\/src\/[a-z0-9_]+\.rs$/)
  assert(existsSync(dir + '/' + spec.source) && existsSync(dir + '/README.md'), dir)
  assert(spec.group && spec.requirement && spec.labels.length === 2 && spec.cases.length, dir)
  assert.equal(new Set(spec.cases.map(item => item.label)).size, spec.cases.length, dir)
  const output = join(temp, slug + '.json')
  execFileSync('cargo', ['test', '--locked', '--test', 'main', '--', '--exact', 'replay'], {
    cwd: dir + '/backend',
    env: { ...process.env, CPR_EXAMPLE_OUTPUT: output },
    stdio: 'inherit',
  })
  const data = json(output)
  assert.deepEqual(Object.keys(data).sort(), spec.cases.map(item => item.id).sort(), dir)
  for (const item of spec.cases) {
    assert.match(item.id, /^[a-z0-9-]+$/)
    assert(item.label && item.explanation)
    validate(data[item.id])
  }
  files.set(dir + '/replay.json', JSON.stringify(data, null, 2) + '\n')
  const caps = Object.entries(plugin.contributes).map(([name, info]) => name + ' v' + info.version).join(' / ')
  index.push(`| ${spec.group} | [${plugin.displayName}](${dir}/README.md) | ${plugin.description} | ${caps} |`)
}

const temp = mkdtempSync(join(tmpdir(), 'cpr-replay-'))
try {
  for (const slug of readdirSync('examples').sort()) collect(slug, temp)
  assert(index.length > 0)
  const readme = read('README.md')
  const marker = /<!-- examples -->[\s\S]*?<!-- \/examples -->/
  assert.match(readme, marker)
  const table = ['<!-- examples -->', '| 能力 | 示例 | 体验内容 | 接口 |', '| --- | --- | --- | --- |', ...index, '<!-- /examples -->']
  files.set('README.md', readme.replace(marker, () => table.join('\n')))
  for (const [path, content] of files) {
    if (check) {
      assert(read(path) === content, path + ' 已过期，请运行 node tools/catalog.mjs')
    } else {
      writeFileSync(path, content)
    }
  }
} finally {
  rmSync(temp, { recursive: true })
}
