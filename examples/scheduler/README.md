# 选择账号

仅注册 scheduler v6。直接使用本次调用的候选投影，不依赖中间件或路由标记。先找固定账号，它不可用时返回 `Delegate { rules: [] }`。没有固定账号时只对可用候选按在途数升序、权重降序、账号 ID 升序选择。

预设场景中 Atlas、Studio、Lab 分别有 8、2、5 个在途请求，插件选择 Studio。若 Atlas 被固定且已满载，插件交回宿主。宿主仍负责资格复核、等待和租约，Pick 不代表最终获准。此例只演示上述策略，可能覆盖非固定的偏好。

## 本地运行

在本目录运行，仅需 Rust 1.99.1。测试会启动插件二进制并模拟宿主，使用合成数据。

```bash
cargo +1.99.1 test --locked --manifest-path backend/Cargo.toml
```

[会话入口](backend/src/main.rs) · [处理器](backend/src/scheduler.rs) · [用例](backend/tests/main.rs) · [测试结果](replay.json)

## 独立打包

准备 [cpr-plugin](https://github.com/zyycn/codex-proxy-rs/blob/f2ea12c146c916ebe8908ffa0402ba213e83ec96/backend/apps/plugin-cli/README.md) 同提交的 CLI。在支持的 macOS arm64 或 Linux x86_64 / arm64 机器上按本机目标执行。

```bash
target=$(rustc +1.99.1 -vV | awk '/^host: / {print $2}')
cargo +1.99.1 build --release --locked --manifest-path backend/Cargo.toml --target "$target" --target-dir backend/target
binary="backend/target/$target/release/cpr-example-scheduler"
cpr-plugin check --target "$target" --binary "$binary"
cpr-plugin package --manifest plugin.json --target "$target" --binary "$binary" --output-dir dist
(cd dist && shasum -a 256 -c "codex-proxy.scheduler-0.1.0-$target.tar.gz.sha256")
```

## 宿主验证

调度 v6，限定独立测试范围。选号建议由宿主复核资格并申请租约。核对 [清单](plugin.json) 和 RPC v9。在隔离宿主中安装，插件进程具有完整信任。仅在具备调度 v6 的正式版验收，3.71.0 不支持。绑定 scheduling，failurePolicy 使用 reject。避免覆盖共享流量。核查固定、满载和取消，验证后解除绑定。真实请求可能计费。

派生工程时同步更改作者清单身份、注册名称、Cargo 包名、测试中的二进制名称和打包路径。
