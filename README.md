# Codex Proxy 插件示例

选择一项能力，对比输入和结果，再打开对应的 Rust 处理器。每个示例都能单独复制、测试和打包。

<!-- examples -->
| 能力 | 示例 | 体验内容 | 接口 |
| --- | --- | --- | --- |
| 插件交互 | [管理页回显](examples/echo/README.md) | 通过宿主桥发送文本，查看管理接口的回复 | management v2 |
| 路由与调度 | [选择账号](examples/scheduler/README.md) | 切换候选账号的负载和可用性，观察选号决策 | scheduler v6 |
| 请求处理 | [改写输入](examples/uppercase/README.md) | 比较请求经过中间件前后的文本和下游状态 | middleware v7 |
<!-- /examples -->

## 看效果

在仓库根目录使用 Node.js 24+ 和 pnpm 12.30.1 启动能力目录。

```bash
pnpm --dir catalog install --frozen-lockfile
pnpm --dir catalog dev
```

目录展示真实插件进程在模拟宿主中的测试结果。切换场景只读取本地样例，源码、清单和测试均可离线查看。静态部署时运行 `pnpm --dir catalog build`，可直接打开 `catalog/dist/index.html` 或托管整个产物目录。管理页交互另见 [Echo 开发预览](examples/echo/README.md)。

例如 `#/examples/scheduler?scene=busy` 会直接回放固定账号满载时的决定。目录按宿主的 [前端职责](https://github.com/zyycn/codex-proxy-rs/blob/f2ea12c146c916ebe8908ffa0402ba213e83ec96/docs/architecture.md#34-前端模块职责) 分层。路由和布局归 `catalog/src/router/` 与 `layout/`，本地清单、回放和源码由 `api/modules/examples.ts` 读取。列表与详情分别位于 `views/examples/`、`views/examples/detail/`，页面私有组件就近放置。

## 运行一个示例

准备 Rust 1.99.1。下面的命令只需要 `examples/uppercase/`，无需宿主、账号或其他工程。

```bash
cd examples/uppercase
cargo +1.99.1 test --locked --manifest-path backend/Cargo.toml
```

测试从标准输入输出启动插件，完成真实 SDK 握手并模拟宿主调用。部署前仍需验证目标宿主的清单、引擎范围、协议、能力、绑定和实际行为。

## 检查与打包

在仓库根目录执行。工具使用 Bash、jq 和 shasum。有管理页面的工程需要 Node 和 pnpm。

```bash
cargo +1.99.1 install --locked --git https://github.com/zyycn/codex-proxy-rs.git --rev f2ea12c146c916ebe8908ffa0402ba213e83ec96 codex-proxy-plugin-cli --root .tools
bash tools/check echo
PLUGIN_CLI="$PWD/.tools/bin/cpr-plugin" bash tools/package echo
```

将 `echo` 换成任一示例目录名。检查会执行格式、严格 Clippy、测试，以及可选前端的冻结安装和 lint。打包会编译页面与二进制，检查生成清单和资源，写入 `dist/` 并校验摘要。默认使用本机目标。第二个参数可选 `aarch64-apple-darwin`、`x86_64-unknown-linux-gnu` 或 `aarch64-unknown-linux-gnu`，交叉构建需自行准备对应工具链。

## 在宿主验证

示例与 CLI 固定到[同一份 SDK](https://github.com/zyycn/codex-proxy-rs/tree/f2ea12c146c916ebe8908ffa0402ba213e83ec96/backend/crates/gateway-plugin/sdk)，要求清单 v2、RPC v9。检查[目标版本支持的能力](https://github.com/zyycn/codex-proxy-rs/blob/f2ea12c146c916ebe8908ffa0402ba213e83ec96/backend/crates/gateway-plugin/runtime/plugin-host-compatibility.json)及各工程的 `engines`。3.71.0 缺少调度 v6，3.72.0-rc.2 不满足示例的正式版范围。源码测试和打包均不能证明宿主已兼容。

插件以受信进程运行，与宿主共享系统身份。只在[隔离宿主](https://github.com/zyycn/codex-proxy-rs/blob/f2ea12c146c916ebe8908ffa0402ba213e83ec96/docs/plugins.md)安装可信制品，安装可能自动启用。空绑定范围可能覆盖全部请求。按各示例说明设置测试范围，真实模型调用可能计费。验证后停用并移除测试绑定。

## 增加能力

1. 在 `examples/<短名>/` 建立自包含工程，更新发布者、名称、Cargo 包名、测试启动目标和注册项。保留本地锁文件，只依赖公开 SDK 和可选的 [UI 库](https://github.com/zyycn/codex-proxy-ui)。
2. 在 `plugin.json` 声明实际能力，在 `example.json` 描述分组、输入输出标签、源码文件和场景。每个工程提供 README、`backend/src/main.rs` 及 `backend/tests/main.rs`。
3. 测试 `replay` 先断言结果，再按场景 ID 导出合成数据到 `CPR_EXAMPLE_OUTPUT`。只导出短文本、状态与必要的展示字段。禁止放入账号导出、真实载荷或凭据。
4. 运行 `node tools/catalog.mjs` 更新回放与首页表格。提交对应的测试、`replay.json` 和索引。CI 会用 `--check` 复验，并把每个工程复制到干净位置分别构建。
