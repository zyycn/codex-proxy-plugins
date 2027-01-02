import type { RouteRecordRaw } from 'vue-router'
import { examples } from '@/api/modules/examples'
import Layout from '@/layout/index.vue'
import ExampleDetail from '@/views/examples/detail/index.vue'
import Examples from '@/views/examples/index.vue'

// 注册构建时发现的示例，未知地址统一回到目录。
export const routes: RouteRecordRaw[] = [
  {
    path: '/',
    component: Layout,
    children: [
      {
        path: '',
        name: 'examples',
        component: Examples,
        meta: { title: '插件能力示例' },
      },
      ...examples.map(example => ({
        path: `examples/${example.slug}`,
        name: `example-${example.slug}`,
        component: ExampleDetail,
        props: { example },
        meta: { title: example.title },
      })),
      {
        path: ':pathMatch(.*)*',
        redirect: { name: 'examples' },
      },
    ],
  },
]
