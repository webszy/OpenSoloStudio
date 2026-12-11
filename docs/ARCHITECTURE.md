# Architecture

阶段 00.2 在阶段 00.1 的原生壳上增加界面骨架。没有业务模块。

## 运行时

```text
apps/macos (opensolo-studio)
  └── gpui-kit 0.13.0
        ├── gpui-pre 0.3.16          GPUI
        ├── gpui-pre-platform 0.3.16 原生平台，含 macOS font-kit
        ├── gpui-base 0.13.0
        ├── gpui-component 0.13.0
        └── gpui-kit-assets 0.13.0
```

应用的 `Cargo.toml` 只声明 `gpui-kit = "=0.13.0"`。Kit 再把 GPUI 固定到 `gpui-pre` 0.3.16。不要在应用里另加一个 GPUI 版本。

选择 0.13.0 是因为这是 2026-12-07 的当前 crates.io 发布，文档站点给出的入门依赖也是 `gpui-kit = "0.13.0"`。Rust 工具链使用 1.100.1，因为该发布要求 Rust 1.100 或更新版本。

默认 feature 保持官方组合：`gpui-pre`、`component`、`assets`、`x11`、`web-threads`。macOS 应用不启用 `gpui-fast`。`x11` 是 Kit 的默认 feature，平台相关代码由 GPUI 自己用 `cfg` 分开，本阶段不改这组 feature。

## 目录调整

建议的初始树和实际树一致，有三处落地方式不同：

1. 仓库根就是当前工作目录。没有创建嵌套的 `OpenSoloStudio/OpenSoloStudio`。
2. 没有创建空的跨平台 crate。建议保留“业务逻辑与原生壳分离”的边界，但 YAGNI 要求等第一个业务模块出现再新增 crate。现在把业务代码放进 `apps/macos` 会让它依赖 GPUI。沙箱探针留在 `main.rs`。窗口、布局、页面和主题分在 `app`、`shell`、`navigation`、`theme` 和 `views`。
3. 增加了 `scripts/verify-sandbox.sh`。建议清单里的 `bundle.sh` 只负责打包签名。沙箱读写要单独执行，并且必须检查容器路径，所以验证脚本和打包脚本分开。

## 窗口

`AppShell` 是窗口里的根视图。

- 标题：`OpenSoloStudio`
- 系统标题栏：`appears_transparent = false`，不接管标题栏拖拽
- `is_resizable = true`，最小内容尺寸 840×560。这个宽度大于 Sidebar 的 232
- 请求的初始内容尺寸是 1120×760，用 `WindowBounds::centered` 放在主显示器。窗口服务器实际返回的 frame 见 `docs/TEST_REPORT.md`
- 关闭最后一个窗口时，`QuitMode::LastWindowClosed` 让进程退出。下次启动时由正常入口创建窗口
- `gpui_kit::open_window` 会包一层 Base `Root`。视图闭包返回 `AppShell`，不再返回一个 `Root`

## 布局

壳层是一行：左侧 `Sidebar`，右侧是 Toolbar 加内容区。

- Sidebar 使用 GPUI Kit 的 `Sidebar`，展开宽度 232，可按图标宽度收起。导航项是 `SidebarMenuItem`，当前页带 `active`
- 收起按钮是 `SidebarToggleButton`，放在 Toolbar 里，收起后仍然能点。它不实现 `Sizable`，所以用 `Toolbar::content`，不用 `Toolbar::child`
- Toolbar 显示当前页标题和阶段标签
- 内容区是 `id("shell-content")` 的槽，`flex_1`、`min_h_0`、`overflow_hidden`，并持有一个 `FocusHandle`。切换页面时把焦点移到这个槽，避免离开的页面继续持有焦点
- 没有状态栏，也没有额外面板

## 页面

`navigation::Page` 只有四项：Native Demo、Web Demo、Hybrid Demo、Settings。没有路由表，也没有插件加载。

`NativeDemo` 在 `AppShell::new` 里创建一次，切页时保留同一个 entity，因此输入内容和选择不会因为离开页面而重建。页面上显示一个递增的 instance 编号，用来人工确认这一点。Web、Hybrid 和 Settings 是纯渲染函数。

Native Demo 使用 GPUI Kit 0.13 里真实存在的组件：`Label`、`Button`、`Icon`、`Input`、`Checkbox`、`Switch`、`Select`、tooltip、`dropdown_menu`、`open_dialog`、`overflow_scrollbar`、`Separator`。不支持的能力直接不包装成假组件。单行 `Input::tab_index` 在这个版本里不会作用到渲染结果，Tab 顺序写在输入状态的 `FocusHandle` 上。`Input` 没有 `tab_stop`。

Web Demo 和 Hybrid Demo 只显示说明文字。Settings 用三个按钮切换主题。

## 主题

`ThemePreference` 是 System、Light、Dark，默认 System。不写入磁盘。

- System 调用 `Theme::sync_system_appearance`。窗口外观变化时，只有当前偏好仍是 System 才再次同步
- Light 和 Dark 调用 `Theme::change`。映射函数是 `resolved_mode`
- 不调用 `set_window_appearance`。标题栏继续跟随系统，即使内容被强制成另一种主题
- `ShellMetrics` 从当前 Kit theme 读取 `spacing.md`、`spacing.sm`、`radius.md`，以及 background、foreground、muted foreground、border。页面用这些值，不另建调色板

## 沙箱

`apps/macos/resources/Entitlements.plist` 只有：

```xml
<key>com.apple.security.app-sandbox</key>
<true/>
```

`scripts/bundle.sh` 读取当前 Cargo 构建返回的 `opensolo-studio` 可执行文件路径，把它放进 `dist/OpenSoloStudio.app` 并签名。没有开发者证书时使用 ad-hoc 签名。`scripts/verify-sandbox.sh` 从签名提取 entitlement 字典，要求它与上述单键布尔字典完全相等，再执行容器探针。Hardened Runtime 未启用。

进程需要自己的可写目录时调用 `NSHomeDirectory()`：

- 未加沙箱的 `cargo run`：用户主目录
- 已加沙箱的签名应用：`~/Library/Containers/app.opensolostudio.macos/Data` 这一类容器 Data 目录

探针文件位于该目录下的 `Library/Application Support/OpenSoloStudio/sandbox-probe.txt`。路径由系统返回的 home 拼出来，源码里没有用户绝对路径。

## 数据原则

本阶段不实现 SQLite。以下决定已经固定：

- 业务数据默认存储在 App Sandbox 容器内。
- 后续使用 SQLite 作为本地业务数据库。
- 支持独立 `.db` 文件导出及导入恢复。
- 导出时必须保证 SQLite 数据库快照的一致性。可以使用 SQLite 的 backup API 或在没有写事务时做一致性快照，不能复制一个正在写入的文件却声称它一致。
- 用户可以将导出的 `.db` 文件提交到自己的 Git 仓库，用于个人备份、版本留存和设备迁移。
- Git 不是应用的实时数据库，也不是实时同步机制。
- 应用不自动上传、提交或推送用户数据。
- 核心业务逻辑不得依赖 GPUI 或 macOS 专属 API。原生壳负责窗口、沙箱路径和系统集成，然后把纯数据交给业务层。

## 构建

`[profile.release]` 显式设置：

```toml
strip = "none"
split-debuginfo = "off"
```

Rust 1.77 起，`debug = false` 时 Cargo 会隐式传入 `-C strip=debuginfo`。macOS 上 rustc 用 `rust-objcopy` 完成这件事。本机的 Rust 1.100.1 minimal 工具链带有 `rust-objcopy`，但没有它需要的 `libLLVM.dylib`，剥离会以 SIGABRT 失败。链接本身仍能结束，只是每次 release 都有警告。`strip = "none"` 关掉这次隐式剥离。代价是 release 二进制保留调试信息。阶段 00.2 签名包内的可执行文件是 30483056 字节。不要删掉这两项，除非换了带 `libLLVM.dylib` 的工具链并重新验证 release 构建没有警告。

## 已知技术风险

- 没有 Apple 签名身份。`scripts/bundle.sh` 使用 ad-hoc 签名（`flags=0x2(adhoc)`，`TeamIdentifier=not set`）。它足够在本机启用 App Sandbox，不能用于分发或公证。
- 阶段 00.2 的签名启动仍只使用 `com.apple.security.app-sandbox`，窗口已经创建。GPUI 仍使用 Metal。以后如果沙箱拒绝着色器编译或 JIT，先记录拒绝内容，再加那一条最小 entitlement。
- 当前环境不能截取窗口像素。Sidebar、组件状态、中文输入法、焦点和主题颜色还没有视觉确认。详见 `docs/TEST_REPORT.md`。
- 代码请求的内容尺寸是 1120×760。`CGWindowListCopyWindowInfo` 两次都返回 1008×714。在能看到窗口之前，不要把这个差值当成已经定位的布局缺陷，也不要靠改请求尺寸去“补”它。
- 主题不持久化。重启后回到 System。
- `gpui-kit` 0.13 的 `open_window` 是异步的。以后的调用必须保留这个 task。
- 默认 feature 仍会解析 Linux/Web 相关依赖。这是 Kit 的发布方式，不是本应用要使用的平台。
- Release 二进制仍保留调试信息。阶段 00.2 签名包里的可执行文件约 29MB（30483056 字节）。
