# AGENTS.md

本文是 OpenSoloStudio 后续所有 AI Coding Agent 的工程上下文。不要依赖历史聊天记录。

## 项目定位

OpenSoloStudio 是面向独立开发者和一人公司的个人开发管理工作台。

- 产品名称：OpenSoloStudio
- 首发平台：macOS
- 定位：本地优先、原生优先、个人开发管理后台
- 协作方式：Grok Implementation + Codex Review

## 技术原则

- All in Rust
- Plugin in All
- Native First
- Local First
- Sandbox First
- Agent First
- Hybrid UI
- Build Once, Run Anywhere

坚持 KISS 和 YAGNI。没有实际需求时，不增加 crate、模块、接口或抽象。

## 技术栈

- Language：Rust 1.100.1，edition 2024
- Native UI：GPUI，通过 `gpui-kit` 0.13.0 使用
- GPUI 发布快照：`gpui-pre` 0.3.16，由 GPUI Kit 锁定，应用代码不要单独指定
- UI Components：GPUI Kit（`gpui-component` 0.13.0）
- Build：Cargo workspace，`resolver = "3"`
- Version control：Git，提交 `Cargo.lock`
- Security：macOS App Sandbox
- WebView：macOS 系统 WKWebView，经 `objc2-web-kit` 0.3.2 接入
- 计划中的数据库：SQLite / `rusqlite`。本阶段不接入

`gpui-kit` 的默认 feature 是 `gpui-pre`、`component`、`assets`、`x11`、`web-threads`。保持默认。不要启用 `gpui-fast`，除非后续阶段明确改用 GPUI Fast。不要把 GPUI 换成别的 UI 框架。

官方来源：

- https://github.com/zed-industries/gpui
- https://github.com/longbridge/gpui-kit
- https://gpui-kit.com/

## 目录结构

```text
.
├── apps/macos/
│   ├── resources/       # Info.plist、Entitlements.plist、Web Demo、Hybrid Demo 和 SDK 资源
│   └── src/
│       ├── main.rs      # 沙箱探针与进程入口
│       ├── app.rs       # 开窗与应用生命周期
│       ├── shell/       # Sidebar、Toolbar、内容区
│       ├── navigation/  # 当前页面
│       ├── theme/       # System / Light / Dark
│       ├── ipc/         # 可独立测试的协议、状态、静态分发和诊断
│       ├── platform/    # WKWebView、资源、导航和消息来源校验
│       └── views/       # Native Demo、Web Demo、Hybrid Demo、Settings
├── docs/
├── scripts/             # dev.sh、build.sh、bundle.sh、verify-sandbox.sh
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
└── AGENTS.md
```

仓库根目录就是工作区根目录。直接在此目录工作，避免再创建一层同名目录。

没有提前创建 `crates/core` 或其他空 crate。平台无关的业务逻辑要等第一个真实业务模块出现，再放到 `apps/` 之外。在那之前，核心逻辑不能写进依赖 GPUI 类型的位置。`apps/macos` 仍只是原生壳。

## 架构边界

- `main` 负责沙箱探针和进程入口。`app` 负责开窗和退出。`shell` 负责 Sidebar、Toolbar 和内容区。`navigation` 只保存当前页面。`theme` 负责 System / Light / Dark。`views` 负责各页渲染。
- 不把页面状态全部堆进 `main.rs`。也不要为了这些边界再拆 crate。
- 业务规则以后放在不依赖 GPUI、AppKit 或 macOS 专属 API 的 crate 中。
- 应用通过 `gpui_kit::*` 使用 GPUI。窗口入口是 `gpui_kit::application`、`gpui_kit::component::init` 和 `gpui_kit::open_window`。
- `open_window` 返回 `Task`。必须 `.detach_and_log_err(cx)` 或 await。丢掉未完成的 task 会取消开窗。
- 当前单窗口应用使用 `QuitMode::LastWindowClosed`，关掉最后一个窗口后退出进程。
- 调用 `gpui_kit::component::init` 之前不要创建 GPUI Kit 组件。
- 使用系统标题栏：`TitlebarOptions.appears_transparent = false`，`app_owns_titlebar_drag` 保持默认 `false`。
- 默认主题是 System：调用 `Theme::sync_system_appearance`，并监听 `observe_window_appearance`。Light 和 Dark 只调用 `Theme::change`。不要调用 `set_window_appearance`，那个 API 会覆盖系统外观并停止跟踪。主题选择本阶段不持久化。
- 颜色、间距和圆角从当前 Kit theme 的 semantic tokens 读取。页面里不要写死另一套颜色。
- `gpui_kit::prelude` 不包含 `div`、`App` 或 `Window`。`div()` 在 crate 根上。`Checkbox`、`Switch`、`Separator` 在各自子模块，不在 `component` 根上。
- Native Demo 的可用控件使用默认 Tab 顺序，按渲染顺序遍历。GPUI Kit 0.13 的单行 `Input::tab_index` 只保存索引，`Input` 也没有 `tab_stop` 方法。需要单独调整输入框的 Tab 行为时使用输入状态的 `FocusHandle`，例如对禁用输入调用 `tab_stop(false)`。
- Settings 的主题按钮用同一个布尔值设置 `Button::selected` 和 `Button::toggled`，让视觉状态和辅助功能状态都反映当前偏好。
- `SidebarToggleButton` 不实现 `Sizable`，不能传给 `Toolbar::child`。放进工具栏时用 `Toolbar::content`。

## 编码规范

- 只改当前任务要求的代码。
- 公共 API 和路径使用仓库里已经出现的名字。
- 不引入当前任务用不到的依赖。
- 不猜测 GPUI 或 GPUI Kit 的 API。先看已锁定版本的源码或官方文档，再写调用。
- 格式化使用 `cargo fmt --all`。
- Clippy 以 `cargo clippy --workspace --all-targets -- -D warnings` 为准。
- 测试结果只能来自实际执行。未运行的项标记 `NOT TESTED`，失败标记 `FAIL` 并保留命令和错误。

## 构建与测试

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node --test scripts/tests/studio-sdk.test.cjs
bash scripts/tests/bundle-workspace.sh
cargo build --workspace --release
scripts/dev.sh
scripts/build.sh
scripts/bundle.sh
scripts/verify-sandbox.sh
```

`dev.sh`、`build.sh` 和 `bundle.sh` 通过 `scripts/cargo-dirs.sh` 按工作区物理路径隔离 Cargo 中间产物。`scripts/dev.sh` 是未加沙箱的开发运行。`scripts/build.sh` 保留 Cargo 的 release 输出位置。`scripts/bundle.sh` 从工作区专属的 `compiler-artifact.executable` 取二进制，候选包签名和校验成功后才替换交付包。`scripts/verify-sandbox.sh` 核对签名中的完整 entitlement 字典后检查容器读写。开发和签名运行都要验证。

`[profile.release]` 固定为 `strip = "none"` 和 `split-debuginfo = "off"`。Rust 1.100.1 minimal 工具链的 `rust-objcopy` 缺少 `libLLVM.dylib`，Cargo 在 release 上隐式传入的 `-C strip=debuginfo` 会 SIGABRT。保留这两项，除非更换工具链后 release 构建不再发出该警告。

## Sandbox 安全约束

- Bundle ID：`app.opensolostudio.macos`
- 签名只启用 `com.apple.security.app-sandbox` 和 `com.apple.security.network.client`。后者用于 WebKit XPC 启动，实测失败与对照见 `docs/TEST_REPORT.md`。
- 不关闭沙箱，不用 sudo，不为了让程序跑起来而扩大权限
- 需要新 entitlement 时，先记录缺它时的真实失败，再添加最小的一项，并写明原因
- 应用通过 `NSHomeDirectory()` 取得可写根目录。沙箱内这是容器的 Data 目录
- 禁止在代码或脚本里硬编码某个用户的绝对主目录，或某个沙箱容器的绝对路径。测试报告可以引用某次命令实际打印的路径，那是观测记录，不是应用要使用的固定路径
- 开发运行没有沙箱。签名后的 `.app` 才带沙箱
- 当前开发机没有 Developer ID / Apple Development 证书。`scripts/bundle.sh` 在找不到这些身份时使用 ad-hoc 签名。没有实际 `codesign --verify` 和启动验证时，不能把沙箱标记为通过
- 不启用 Hardened Runtime，直到有可用签名身份并单独验证渲染器所需权限

沙箱探针：

```bash
OPENSOLOSTUDIO_SANDBOX_PROBE=only <executable>
```

成功时向 stdout 打印 `sandbox-probe: status=ok`、`home` 和 `file`。`only` 在探针结束后退出，不开窗口。`OPENSOLOSTUDIO_SANDBOX_PROBE=1` 先做探针再开窗口。

## 数据原则

本阶段没有数据库。以下原则已经确定，后续实现 SQLite 时遵守：

- 业务数据默认存放在 App Sandbox 容器内
- 本地业务数据库使用 SQLite
- 支持把独立 `.db` 文件导出，以及从导出文件导入恢复
- 导出必须是一致的 SQLite 快照
- 用户可以把自己导出的 `.db` 放进自己的 Git 仓库，用于个人备份、版本留存和设备迁移
- Git 不是应用的实时数据库，也不是实时同步机制
- 应用不自动上传、提交或推送用户数据
- 核心业务逻辑不依赖 GPUI 或 macOS 专属 API

## 当前开发阶段

阶段 00.4 在 Hybrid Demo 中组合 GPUI 控件与本地 WKWebView。Rust 持有计数器和有效主题，SDK 维护待响应的 Promise。协议和验收夹具见 `docs/IPC_PROTOCOL.md` 与 `docs/TEST_REPORT.md`。

- 只有内置 Hybrid 入口注册 `WKScriptMessageHandlerWithReply`。从 WebKit 获取实例、主 frame、来源、内容世界和文档 URL，核对当前会话后再分发。Web Demo 的配置继续独立。
- Hybrid 离页或原生 Reload 时撤销会话并释放 WebView。Shell 保留 Rust Demo 状态。网页内的主文档重新导航也要重新握手。只用固定 JavaScript 入口配合 WebKit 参数传递事件。
- 两个 WebView 共用导航委托，按 `WKNavigation` 对象身份接收终态回调。临时导航取消后，旧网页可能仍在运行。撤销 IPC 时按会话令牌通知该页断开，当前导航取消后保留原生 Reload 入口。
- 五个静态方法的请求限制为 16 KiB，每个会话最多 16 个待处理请求。SDK 默认 4 秒超时。调用和事件约定以 `docs/IPC_PROTOCOL.md` 为准。

- `platform/webview` 集中处理 AppKit 主线程、WebKit 导航、资源响应与释放。每个窗口首次进入 Web Demo 时创建一个实例，离页立即隐藏并交还焦点。GPUI canvas 的逻辑像素对应 AppKit 点。
- 页面只从 `opensolo://local/` 的固定清单读取。开发可执行文件内嵌字节，签名包从 `Contents/Resources/web` 的固定清单只读加载。打包缺文件时应显示具体路径并允许重试。
- 资源清单、只准入口 URL 的主框架导航策略、响应头 CSP 需同时保留。WebKit 使用非持久数据存储。加入新的资源类型时先验证正常资源和拒绝路径。
- `Label::new` 默认使用调用位置生成 ID。从同一行创建多个标签时，应使用有稳定 ID 的父级或给各标签不同的 `.id()`，并在辅助功能启用的 debug 构建中检查。

## 当前阶段的非目标

不要实现：

- Projects 业务模块
- SQLite 业务数据库
- 远程页面或用户 HTML 加载
- 面向外部内容或插件的 IPC
- 插件注册和加载系统
- OpenDesignPortal 集成
- Git 自动备份
- 用户登录或账号系统
- 云服务与同步
- Web、iOS、iPadOS 客户端
- 主题持久化
- 自定义 GPU 渲染后端

不要更换 GPUI，也不要升级 `gpui-kit`。不要为未来阶段创建空 crate、空模块或无调用方的抽象。阶段 00.4 完成后停止，等待 Codex Review。

## 完成任务后的交付规范

1. 列出实际改动的路径。
2. 说明依赖版本是否变化；变化时更新 `Cargo.lock` 并写明原因。
3. 更新受影响的 `README.md`、`AGENTS.md` 和 `docs/`。
4. 在 `docs/TEST_REPORT.md` 记录命令、结果（`PASS`、`FAIL` 或 `NOT TESTED`）和必要的错误输出。
5. 记录已知问题和技术风险。未验证的沙箱或启动状态不能写成通过。
6. 只有用户明确要求时才创建 Git 提交。不要主动 `git push`。
7. 阶段任务完成后停止，等待 Codex Review。不要自动进入下一阶段。
