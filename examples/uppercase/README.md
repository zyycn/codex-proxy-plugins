# 改写输入

只声明 middleware v7 的 request 阶段。对 OpenAI Responses 的字符串 `input`，仅在 `metadata.example_uppercase` 为字符串 `"true"` 时转大写并移除这个字段。其余字段保持语义，未命中的请求通过 SDK Preserve 原样交给下游，不重新编码。

```json
{"input":"hello 插件","metadata":{"example_uppercase":"true","project":"demo"}}
```

下游收到 `{"input":"HELLO 插件","metadata":{"project":"demo"}}`。演示标记仅适用于字符串输入，数组、其他端点和非 JSON 请求均不消费标记。下游 503 和取消原样返回，不重试。

## 本地运行

在本目录运行，仅需 Rust 1.99.1。测试会启动插件二进制并模拟宿主，使用合成数据。

```bash
cargo +1.99.1 test --locked --manifest-path backend/Cargo.toml
```

[会话入口](backend/src/main.rs) · [处理器](backend/src/uppercase.rs) · [用例](backend/tests/main.rs) · [测试结果](replay.json)

## 独立打包

准备 [cpr-plugin](https://github.com/zyycn/codex-proxy-rs/blob/f2ea12c146c916ebe8908ffa0402ba213e83ec96/backend/apps/plugin-cli/README.md) 同提交的 CLI。在支持的 macOS arm64 或 Linux x86_64 / arm64 机器上按本机目标执行。

```bash
target=$(rustc +1.99.1 -vV | awk '/^host: / {print $2}')
cargo +1.99.1 build --release --locked --manifest-path backend/Cargo.toml --target "$target" --target-dir backend/target
binary="backend/target/$target/release/cpr-example-uppercase"
cpr-plugin check --target "$target" --binary "$binary"
cpr-plugin package --manifest plugin.json --target "$target" --binary "$binary" --output-dir dist
(cd dist && shasum -a 256 -c "codex-proxy.uppercase-0.1.0-$target.tar.gz.sha256")
```

## 宿主验证

仅在隔离环境绑定 request 阶段，选择 OpenAI Responses 文本请求。核对 [清单](plugin.json) 和 RPC v9。在隔离宿主中安装，插件进程具有完整信任。绑定仅限测试范围，failurePolicy 使用 reject。以受控下游实际收到的文本为准，不从模型回复反推。对照无标记请求，验证完解除绑定。真实请求可能计费。

派生工程时同步更改作者清单身份、注册名称、Cargo 包名、测试中的二进制名称和打包路径。
