# 管理页回显

只注册一个管理页面和 `POST api/echo`。页面从 [App.vue](frontend/src/App.vue) 通过桥 v2 发出 JSON 消息，宿主按实例校验访问并交给 [Rust 处理器](backend/src/echo.rs)。输入 `{"message":"你好"}` 得到 HTTP 200 和原对象。空文本、控制字符或超过 4,096 个 UTF-8 字节得到 HTTP 400。页面不读取 Key、模型列表或账号。

## 本地运行

在本目录运行，仅需 Rust 1.99.1。测试会启动插件二进制并模拟宿主，使用合成数据。

```bash
cargo +1.99.1 test --locked --manifest-path backend/Cargo.toml
```

[会话入口](backend/src/main.rs) · [处理器](backend/src/echo.rs) · [用例](backend/tests/main.rs) · [测试结果](replay.json)

## 开发预览

使用 Node 24+ 和 pnpm 12.30.1。预览只在开发模式注入模拟桥。正式构建通过宿主打开。

```bash
pnpm --dir frontend install --frozen-lockfile
pnpm --dir frontend dev
```

可使用同 SDK 提交编译的 CLI 运行 `cpr-plugin dev --input hello`，验证真实处理器。模拟预览只用于页面交互。

## 独立打包

准备 [cpr-plugin](https://github.com/zyycn/codex-proxy-rs/blob/f2ea12c146c916ebe8908ffa0402ba213e83ec96/backend/apps/plugin-cli/README.md) 同提交的 CLI。在支持的 macOS arm64 或 Linux x86_64 / arm64 机器上按本机目标执行。

```bash
pnpm --dir frontend install --frozen-lockfile
pnpm --dir frontend build
target=$(rustc +1.99.1 -vV | awk '/^host: / {print $2}')
cargo +1.99.1 build --release --locked --manifest-path backend/Cargo.toml --target "$target" --target-dir backend/target
binary="backend/target/$target/release/cpr-example-echo"
cpr-plugin check --target "$target" --binary "$binary" --resource-map web=frontend/dist
cpr-plugin package --manifest plugin.json --target "$target" --binary "$binary" --resource-map web=frontend/dist --output-dir dist
(cd dist && shasum -a 256 -c "codex-proxy.echo-0.1.0-$target.tar.gz.sha256")
```

## 宿主验证

安装后从插件管理页进入，无需模型或客户端 Key。核对 [清单](plugin.json) 和 RPC v9。在隔离宿主中安装，插件进程具有完整信任。验证明暗主题、实际回显和停用后入口失效。

派生工程时同步更改作者清单身份、注册名称、Cargo 包名、测试中的二进制名称和打包路径。
