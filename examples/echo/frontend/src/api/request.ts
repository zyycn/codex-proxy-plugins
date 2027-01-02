// 仅描述本页使用的管理桥接口。宿主负责实例定位、路由校验和主题同步。
export interface ManagementBridge {
  readonly version: 2
  request: (input: {
    method: 'POST'
    path: string
    contentType: 'application/json'
    body: string
  }) => Promise<{ status: number, contentType: string, body: ArrayBuffer }>
}

declare global {
  interface Window {
    readonly codexProxyPlugin?: ManagementBridge
  }
}

export async function postJson(path: string, data: unknown): Promise<unknown> {
  const bridge = window.codexProxyPlugin
  if (bridge?.version !== 2)
    throw new Error('请从支持管理桥 v2 的宿主打开此页面')

  const reply = await bridge.request({
    method: 'POST',
    path,
    contentType: 'application/json',
    body: JSON.stringify(data),
  }).catch((cause: unknown) => {
    throw new Error('未收到插件回复，请检查插件运行状态', { cause })
  })

  if (reply.contentType.split(';', 1)[0]?.trim().toLowerCase() !== 'application/json')
    throw new Error('插件未返回 JSON 数据')

  let value: unknown
  try {
    value = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(reply.body))
  }
  catch (cause) {
    throw new Error('插件返回的 JSON 数据无效', { cause })
  }
  if (reply.status !== 200) {
    const error = value && typeof value === 'object' && 'error' in value
      ? value.error
      : null
    const message = error && typeof error === 'object' && 'message' in error
      ? error.message
      : null
    throw new Error(typeof message === 'string' && message
      ? message
      : `插件请求失败（HTTP ${reply.status}）`)
  }
  return value
}
