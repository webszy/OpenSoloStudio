# Architecture

原生 GPUI 壳承载独立 Web Demo 和具备双向 IPC 的 Hybrid Demo。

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

原生 UI 入口使用 `gpui-kit = "=0.13.0"`。Kit 再把 GPUI 固定到 `gpui-pre` 0.3.16。不要在应用里另加一个 GPUI 版本。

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

`NativeDemo` 在 `AppShell::new` 里创建一次，切页时保留同一个 entity，因此输入内容和选择不会因为离开页面而重建。页面上显示一个递增的 instance 编号，用来人工确认这一点。Web Demo 延迟创建独立 entity。Hybrid Demo 的 entity 保留 Rust 状态，每次进入页面时创建新的 WKWebView。Settings 由原生渲染函数生成。

Native Demo 使用 GPUI Kit 0.13 的 `Label`、`Button`、`Icon`、`Input`、`Checkbox`、`Switch`、`Select`、tooltip、`dropdown_menu`、`open_dialog`、`overflow_scrollbar` 和 `Separator`。可用控件沿用默认 Tab 索引，由渲染顺序决定焦点顺序，Select 位于 Switch 与 Tooltip 按钮之间。禁用的单行输入通过输入状态的 `FocusHandle::tab_stop(false)` 跳过。

Hybrid Demo 上方为原生控件，下方为 WKWebView。Settings 用三个按钮切换主题。每个按钮的 `selected` 和 `toggled` 都取自当前 `ThemePreference` 与该选项的比较结果。

## 主题

`ThemePreference` 是 System、Light、Dark，默认 System。不写入磁盘。

- System 调用 `Theme::sync_system_appearance`。窗口外观变化时，只有当前偏好仍是 System 才再次同步
- Light 和 Dark 调用 `Theme::change`。映射函数是 `resolved_mode`
- 不调用 `set_window_appearance`。标题栏继续跟随系统，即使内容被强制成另一种主题
- `ShellMetrics` 从当前 Kit theme 读取 `spacing.md`、`spacing.sm`、`radius.md`，以及 background、foreground、muted foreground、border。页面用这些值，不另建调色板

## WebKit 集成

GPUI Kit 0.13 的官方指南推荐实验包 `gpui-webview` 0.13.0。该包默认支持锁定的 `gpui-pre`，同时直接依赖 Wry 0.57.3。单用 Wry 仍需协调 GPUI 布局和焦点。本阶段只有 macOS，直接使用系统 WebKit，既能接收临时导航失败和内容进程终止回调，也能复用锁文件中的 AppKit 绑定。只实际编译和运行了所选路线。[Kit 指南](https://gpui-kit.com/docs/webview/) · [0.13.0 适配包清单](https://github.com/longbridge/gpui-kit/blob/v0.13.0/crates/webview/Cargo.toml) · [WKWebView](https://developer.apple.com/documentation/webkit/wkwebview)

`Cargo.lock` 新增 `objc2-web-kit` 0.3.2。其余新声明的直接依赖均已有锁定版本，包括 `objc2` 0.6.5、`objc2-app-kit` 和 `objc2-foundation` 0.3.2、`block2` 0.6.2、`raw-window-handle` 0.6.2。

### 布局与生命周期

`AppShell` 首次进入 Web Demo 时创建 `WebDemo` entity。`WebViewHost` 在主线程借用 GPUI 的 AppKit 句柄，把 WKWebView 挂到同一窗口的 content view。canvas 提供最终布局矩形。Host 按 GPUI 视图的 `isFlipped` 转换纵坐标，再转换至 content view 坐标系。坐标单位是点，Retina 不需要乘 backing scale。WebView 的 `NSAppearance` 取自 Kit 的有效主题，页面通过 `prefers-color-scheme` 响应。

离页立即隐藏并把 first responder 归还 GPUI。再次进入复用相同页面。原生 Page info 对话框打开时隐藏 WebView，关闭后恢复。Reload 重新请求固定入口。导航委托把加载、失败和 WebContent 退出事件投递到 GPUI 前台队列，只弱引用页面。关闭窗口时清除委托、停止加载、解除子视图关系并释放持有的对象。

### 本地资源与访问控制

- `views/web_demo.rs` 声明入口和四项资源。Cargo 单独运行时使用 `include_bytes!`，正式包从可执行文件相邻的 `Contents/Resources/web/demo` 读取同一套文件。缺失资源或意外符号链接会使创建失败，原生状态栏显示具体资源名，Reload 可重试。
- `WKURLSchemeHandler` 精确匹配 `opensolo://local/` 下清单中的完整 GET URL，在主线程同步返回相应 MIME 和数据。URL 请求不能拼成文件系统路径。WebKit 不接收本地目录读取授权。
- 导航委托只放行固定入口的主框架导航，拒绝其他地址、新窗口和下载动作。资源响应携带 CSP，以 `default-src 'none'` 为默认值，只对内部 scheme 放行脚本、样式和图片，禁止连接、子框架、表单提交与修改 base URI。资源策略直接来自原生响应头。
- 使用非持久 WebKit 数据存储。此策略适用于应用自带页面。用户导入内容需要另外的隔离设计。Hybrid 的权限只分配给单独配置的内置主文档。

## Hybrid UI 和 IPC

`AppShell` 管理当前页面与应用主题。`HybridDemo` 持有平台无关的 `DemoHost` 和每次挂载的 WebView。原生 Increment、Reset 与网页 Increment 调用同一个 Rust 状态对象。每次变更递增修订号，网页用修订号避免较早的快照覆盖刚收到的事件。

1. WebKit 完成可信主文档导航后，Rust 建立文档会话。SDK 通过 WebKit 异步回复接口确认就绪，然后并发读取计数、版本和有效主题。
2. Web SDK 为每个请求分配 ID 和 Promise。WK 适配器附加当前会话标识，将 JSON 字符串交给 `studio` 处理器。Rust 原生层验证消息所属的 WKWebView、frame、origin、文档地址与会话，再对请求限流并投递至 GPUI 前台。短小的 Demo 方法串行执行。
3. `ipc` 静态分发五个方法，经原始文档的 WebKit reply block 返回一个 JSON 响应。原生操作或 Web 调用造成状态变化时，Host 以固定脚本和 WebKit 参数字典发送事件。JS 业务页面只引用 `studio`。
4. 原生 Reload 和离页时立即撤销会话、移除消息处理器并释放 WKWebView。两个页面的导航委托都跟踪当前 `WKNavigation`。当前导航取消时提示重试，已被后续加载取代的取消回调不会覆盖新状态。页内重载在放行导航时立即撤销会话，并向可能仍存活的旧文档发送带令牌的断开通知。排队的 Rust 调用执行前再次检查文档是否有效。
5. SDK 在传输关闭、撤销或 `pagehide` 时结束待处理调用和握手计时器。文档进入页面缓存时保留订阅，以便恢复后接收新会话的连接通知、重新读取状态。销毁文档时清空订阅。

原生主题菜单与 IPC 日志对话框打开时，布局层暂时隐藏 WebView。关闭浮层时恢复原文档。接入错误写入同一份有界日志，并通知 GPUI 重绘。打开的日志对话框随页面实体读取最新记录。当前日志按钮的 tooltip 出现在原生区域。跨越网页边界的任意浮层合成与不同显示器的动态缩放列入 00.5 对照场景。[协议与错误码](IPC_PROTOCOL.md) · [路线图](ROADMAP.md)

`serde` 1.0.230 和 `serde_json` 1.0.157 成为应用直接依赖，均来自已有锁文件。`objc2-web-kit` 0.3.2 启用消息、内容世界与来源相关绑定。Hybrid 运行时检查 macOS 11 的公开 API；本机签名运行使用上一阶段验证的两项 entitlement。

## 沙箱

`scripts/bundle.sh` 先复制二进制和 Web 资源，再签名整个 `.app`。`scripts/verify-sandbox.sh` 要求签名完整字典精确等于 `com.apple.security.app-sandbox = true` 和 `com.apple.security.network.client = true`，再验证容器读写。当前签名为 ad-hoc。

macOS 27.0.1 上，只带 App Sandbox 时 WebContent 在第一次本地导航前退出。增加客户端 entitlement 的对照包加载成功。此权限属于宿主进程，页面级限制另由原生导航委托、清单与 CSP 执行。WebKit 的 XPC 启动源码包含与实测日志相同的检查。[WebKit XPCServiceInitializerDelegate::checkEntitlements](https://github.com/WebKit/WebKit/blob/main/Source/WebKit/Shared/EntryPointUtilities/Cocoa/XPCService/XPCServiceEntryPoint.mm)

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

`scripts/cargo-dirs.sh` 从 `cargo metadata` 读取 target 与 build 目录。三个构建脚本在 build 目录下使用 `opensolo-workspaces/<工作区物理路径的 SHA-256>` 保存各自的指纹与中间产物。打包和使用自定义 target 启动开发版时，最终可执行文件也写入 target 下的同名子目录。`scripts/build.sh` 保留 Cargo 配置或 `--target-dir` 指定的最终输出位置。

候选包在 `dist` 的临时目录中组装、签名、严格校验，然后在文件锁内发布。回归脚本使用两个同名同版本的小工作区验证开发、release 和签名包的二进制归属、并发打包及缺失资源后的恢复。

`[profile.release]` 显式设置：

```toml
strip = "none"
split-debuginfo = "off"
```

Rust 1.77 起，`debug = false` 时 Cargo 会隐式传入 `-C strip=debuginfo`。macOS 上 rustc 用 `rust-objcopy` 完成这件事。本机的 Rust 1.100.1 minimal 工具链带有 `rust-objcopy`，但没有它需要的 `libLLVM.dylib`，剥离会以 SIGABRT 失败。链接本身仍能结束，只是每次 release 都有警告。`strip = "none"` 关掉这次隐式剥离。代价是 release 二进制保留调试信息。阶段 00.2 签名包内的可执行文件是 30483056 字节。不要删掉这两项，除非换了带 `libLLVM.dylib` 的工具链并重新验证 release 构建没有警告。

## 已知技术风险

- 没有 Apple 签名身份。`scripts/bundle.sh` 使用 ad-hoc 签名（`flags=0x2(adhoc)`，`TeamIdentifier=not set`）。它足够在本机启用 App Sandbox，不能用于分发或公证。
- 阶段 00.2 的签名启动仍只使用 `com.apple.security.app-sandbox`，窗口已经创建。GPUI 仍使用 Metal。以后如果沙箱拒绝着色器编译或 JIT，先记录拒绝内容，再加那一条最小 entitlement。
- Web Demo 已验证鼠标、键盘、中文组字和切页焦点。桌面辅助功能快照可见原生控件，未列出 Web 文档的全部节点。VoiceOver 对 Web 控件的朗读尚待验证。
- `gpui-pre` 中 WKWebView 位于 GPUI 绘制面上方。Page info 通过暂时隐藏网页处理；跨越内容区的任意菜单、tooltip 与半透明遮罩仍需单独验证。
- 性能数据只覆盖本机短时间的 50 次切页。长时间驻留、多个显示器间的动态缩放和其他 macOS 版本仍待验证。
- 主题不持久化。重启后回到 System。
- `gpui-kit` 0.13 的 `open_window` 是异步的。以后的调用必须保留这个 task。
- 默认 feature 仍会解析 Linux/Web 相关依赖。这是 Kit 的发布方式，不是本应用要使用的平台。
- Release 二进制仍保留调试信息。阶段 00.2 签名包里的可执行文件约 29MB（30483056 字节）。
