# OpenSoloStudio

OpenSoloStudio 是面向独立开发者和一人公司的个人开发管理工作台。首发平台是 macOS。当前仓库完成到阶段 00.2：原生 App Shell。没有业务功能。

## 当前阶段

阶段 00.2：原生界面骨架。

已完成的范围：

- Cargo workspace，仅包含 macOS 应用 `opensolo-studio`
- GPUI 原生窗口，标题为 OpenSoloStudio，使用系统标题栏，可缩放。关闭最后一个窗口会退出应用，再次启动会打开新窗口。
- 左侧 Sidebar、内容区 Toolbar，以及随窗口伸缩的内容区。Sidebar 可以收起。
- 四个验证页：Native Demo、Web Demo、Hybrid Demo、Settings。后两页只是占位。
- System、Light、Dark 主题。默认跟随系统，不保存到磁盘。
- App Sandbox 的 `Info.plist`、`Entitlements.plist`，以及可重复执行的打包签名脚本

本阶段明确不做 Projects、SQLite、WebView、插件、账号、云同步和其他平台客户端。下一阶段要等 Codex Review，不会从这里自动开始。

## 技术栈

| 项目 | 选择 |
| --- | --- |
| 语言 | Rust 1.100.1（`rust-toolchain.toml`） |
| UI | GPUI，经 `gpui-kit` 0.13.0 引入 |
| GPUI 发布包 | `gpui-pre` 0.3.16，由 GPUI Kit 锁定 |
| 组件 | GPUI Kit / `gpui-component` 0.13.0 |
| 构建 | Cargo workspace |
| 安全 | macOS App Sandbox，最小权限 |

应用只依赖 `gpui-kit`，不直接依赖 `gpui` 或 `gpui-pre`。版本以 `Cargo.lock` 为准。

## 环境

阶段 00.1 和 00.2 都在 Apple Silicon、macOS 27.0.1、Xcode SDK 27.2 上验证。

开始前这台机器的默认 Rust 是 1.98.0。GPUI Kit 0.13 依赖的 `gpui-pre-macros` 使用 Rust 1.100 才稳定的 `str::trim_prefix`，所以工具链固定为 1.100.1。进入仓库后 `rustup` 会按 `rust-toolchain.toml` 选择它。

## 命令

```bash
scripts/dev.sh
scripts/build.sh
scripts/bundle.sh
scripts/verify-sandbox.sh
```

`scripts/dev.sh` 运行未加沙箱的开发二进制。`scripts/bundle.sh` 使用 Cargo 本次构建报告的可执行文件生成 `dist/OpenSoloStudio.app`，支持自定义 target 目录。脚本优先使用本地 Developer ID 或 Apple Development 身份签名，找不到时使用 ad-hoc 签名。`scripts/verify-sandbox.sh` 要求签名中只有布尔值为 `true` 的 `com.apple.security.app-sandbox`，通过后才验证容器读写。两个脚本均使用 `jq`（当前 macOS 环境自带）。

Release 配置显式使用 `strip = "none"`。Rust 1.100.1 的 minimal 工具链无法用 `rust-objcopy` 剥离调试信息，详见 `docs/ARCHITECTURE.md`。

验收命令：

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
```

结果记在 `docs/TEST_REPORT.md`。编译、打包、签名、沙箱读写，以及开发和签名两种窗口启动已经通过。导航、组件交互、中文输入法、主题颜色和窗口像素因为没有屏幕录制权限，仍是 `NOT TESTED`。本机没有 Developer ID，签名是 ad-hoc。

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
