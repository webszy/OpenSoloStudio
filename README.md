# OpenSoloStudio

OpenSoloStudio 是面向独立开发者和一人公司的个人开发管理工作台。首发平台是 macOS。当前阶段为 00.4，Hybrid Demo 提供原生与本地网页双向通信。

## 当前阶段

在 Sidebar 选择 **Hybrid Demo**。上方的 GPUI 控件和下方的 WKWebView 共用 Rust 计数器。两侧均可 Increment，原生 Reset 会通知网页。网页的 Echo、主题事件和当前连接状态可直接在窗口内验证。

已完成的范围：

- Cargo workspace，仅包含 macOS 应用 `opensolo-studio`
- GPUI 原生窗口，标题为 OpenSoloStudio，使用系统标题栏，可缩放。关闭最后一个窗口会退出应用，再次启动会打开新窗口。
- 左侧 Sidebar、内容区 Toolbar，以及随窗口伸缩的内容区。Sidebar 可以收起。
- Native Demo 支持用 Tab 和 Shift-Tab 按页面顺序遍历可用控件。
- Settings 提供 System、Light、Dark 三个主题按钮，辅助功能可读取各按钮的选中状态。主题默认跟随系统，选择仅对本次运行有效。
- Web Demo 使用随应用分发的 HTML、CSS、JavaScript 和 SVG。计数器和输入内容会保留到 Reload 或关闭窗口。独立 Web Demo 使用无 IPC 处理器的配置。
- App Sandbox 的 `Info.plist`、`Entitlements.plist`，以及可重复执行的打包签名脚本

Hybrid Demo 提供五个静态方法。页面重载或离开时撤销会话，重新连接后向 Rust 读取状态。当前导航被取消时，原生面板提示用 Reload 重试。IPC log 实时显示最近 32 项，包括宿主在接收请求时返回的错误。[IPC 协议与 SDK 用法](docs/IPC_PROTOCOL.md)

## 技术栈

| 项目 | 选择 |
| --- | --- |
| 语言 | Rust 1.100.1（`rust-toolchain.toml`） |
| UI | GPUI，经 `gpui-kit` 0.13.0 引入 |
| GPUI 发布包 | `gpui-pre` 0.3.16，由 GPUI Kit 锁定 |
| 组件 | GPUI Kit / `gpui-component` 0.13.0 |
| Web 内容 | 系统 WKWebView，Rust 绑定 `objc2-web-kit` 0.3.2 |
| 构建 | Cargo workspace |
| 安全 | macOS App Sandbox，最小权限 |

原生窗口和组件通过 `gpui-kit` 引入。macOS 适配层使用 `raw-window-handle` 和 `objc2` 系列绑定，版本由 `Cargo.lock` 锁定。

## 环境

阶段 00.1 至 00.4 在 Apple Silicon、macOS 27.0.1、Xcode SDK 27.2 上验证。

开始前这台机器的默认 Rust 是 1.98.0。GPUI Kit 0.13 依赖的 `gpui-pre-macros` 使用 Rust 1.100 才稳定的 `str::trim_prefix`，所以工具链固定为 1.100.1。进入仓库后 `rustup` 会按 `rust-toolchain.toml` 选择它。

## 命令

```bash
scripts/dev.sh
scripts/build.sh
scripts/bundle.sh
scripts/verify-sandbox.sh
```

三个构建脚本在 Cargo 配置的 build 目录下按工作区分别缓存中间产物。首次构建会编译依赖，后续复用同一工作区和 profile 的缓存。`scripts/dev.sh` 运行未加沙箱的开发版。默认可执行文件在 `target/debug`，自定义 target 时从该目录下本工作区的子目录启动。`scripts/build.sh` 把 release 二进制输出到 Cargo 指定的位置。

`scripts/bundle.sh` 从本工作区独立的 Cargo 构建产物取得可执行文件，签名并校验候选包，再替换 `dist/OpenSoloStudio.app`。优先使用本地 Developer ID 或 Apple Development 身份，找不到时使用 ad-hoc 签名。`scripts/verify-sandbox.sh` 按完整字典核对 `com.apple.security.app-sandbox` 和 `com.apple.security.network.client` 后执行容器读写探针。实测缺少客户端 entitlement 会导致 WebKit 在本地资源加载前退出。页面导航由原生委托约束，子资源由清单和 CSP 限制。脚本使用 `jq`（当前 macOS 环境自带）。

Release 配置显式使用 `strip = "none"`。Rust 1.100.1 的 minimal 工具链无法用 `rust-objcopy` 剥离调试信息，详见 `docs/ARCHITECTURE.md`。

验收命令：

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node --test scripts/tests/studio-sdk.test.cjs
bash scripts/tests/bundle-workspace.sh
cargo build --workspace --release
```

签名包已实测中文拼音组字、切页、缩放、重载、移动后的启动及越界资源拒绝。开发版从可执行文件读取内嵌资源。离线验收对单独的 WebKit 数据存储模拟断网。命令、对照条件和限制见 [测试报告](docs/TEST_REPORT.md)。

![签名包中的 Hybrid Demo。原生与 Web 计数均为 2，Rust 回显“你好”](docs/screenshots/00.4-hybrid.jpg)

启动开发窗口：

```bash
scripts/dev.sh
```

启动签名后的沙箱应用时，直接运行 bundle 里的可执行文件，这样能看到进程输出，entitlement 也会生效：

```bash
dist/OpenSoloStudio.app/Contents/MacOS/opensolo-studio
```

## 文档

- `AGENTS.md`：后续 AI Coding Agent 的工程上下文
- `docs/ARCHITECTURE.md`：边界和已经确定的数据原则
- `docs/ROADMAP.md`：阶段范围
- `docs/TEST_REPORT.md`：实际执行的验证
