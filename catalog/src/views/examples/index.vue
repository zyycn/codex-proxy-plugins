<script setup lang="ts">
import { ZPageHeader } from '@codex-proxy/ui'
import { Terminal } from '@lucide/vue'
import { examples } from '@/api/modules/examples'
import CodeSnippet from '@/components/CodeSnippet.vue'
import ExampleCard from './components/ExampleCard.vue'
</script>

<template>
  <ZPageHeader title="插件能力示例" description="回放模拟宿主下的测试结果，查看对应的源码和运行步骤" />
  <div class="grid min-w-0 gap-4 md:grid-cols-3">
    <ExampleCard v-for="example in examples" :key="example.slug" :example="example" />
  </div>
  <section class="mt-3 grid min-w-0 gap-3">
    <h2 class="m-0 flex items-center gap-2 text-z-lg font-emphasis">
      <Terminal class="size-5" aria-hidden="true" />本地验证
    </h2>
    <p class="m-0 text-z-text-secondary">
      进入任一示例目录，运行插件进程与模拟宿主的会话测试。无需真实账号或模型调用
    </p>
    <CodeSnippet code="cargo +1.99.1 test --locked --manifest-path backend/Cargo.toml" label="命令" wrap />
  </section>
</template>
