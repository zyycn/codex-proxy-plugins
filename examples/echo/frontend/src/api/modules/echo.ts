import { postJson } from '../request'

export function validateMessage(message: string): string {
  if (!message)
    return '请输入要发送的文本'
  if (/\p{Cc}/u.test(message))
    return '文本不能包含控制字符'
  if (new TextEncoder().encode(message).byteLength > 4096)
    return '文本不能超过 4096 个 UTF-8 字节'
  return ''
}

export async function echo(message: string): Promise<string> {
  const reply = await postJson('api/echo', { message })
  if (!reply || typeof reply !== 'object' || !('message' in reply) || reply.message !== message)
    throw new Error('插件未原样返回发送的文本')
  return reply.message
}
