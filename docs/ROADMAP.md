# Roadmap

## Phase 00.1 — 项目初始化（完成）

验证 macOS 上的 Rust、GPUI、GPUI Kit、Cargo workspace 和 App Sandbox。

原生窗口能启动，release `.app` 能打包签名，沙箱容器里的读写经过实际执行。组件像素当时没有截到。结果写在 `docs/TEST_REPORT.md`。

## Phase 00.2 — 原生 App Shell（完成）

在已有窗口上建立 Sidebar、Toolbar 和内容区。页面只有 Native Demo、Web Demo、Hybrid Demo 和 Settings。主题可以在 System、Light、Dark 之间切换，默认跟随系统，不写入磁盘。

此阶段的 Web Demo 和 Hybrid Demo 均为占位页。

## Phase 00.3 — 本地 WKWebView（已交付）

Web Demo 将系统 WKWebView 嵌入原生窗口。签名包随附四项离线资源，原生壳管理布局、焦点、重载和释放。已验证沙箱运行、页面网络隔离、中文组字、连续切页与移动包启动。[阶段验收记录](TEST_REPORT.md#phase-003--wkwebview2026-12-12)

Hybrid Demo 保留占位。待审阅事项包括网页辅助功能树、复杂 GPUI 浮层和长时间运行的内存表现。

## Phase 00.4 — Hybrid UI 与 IPC（已完成本轮 Codex Review）

单窗口内原生控件与可信网页共用 Rust 状态。协议、静态方法、事件、会话校验、SDK 和验收记录已落地。[协议](IPC_PROTOCOL.md) · [实测报告](TEST_REPORT.md)

本轮复测覆盖共享 Cargo 目录下的构建归属、导航取消与重连、协议错误和原生日志刷新。实际 WebKit 与 SDK 替代通道的结果见[审查回归记录](TEST_REPORT.md#phase-004-代码审查回归)。

## Phase 00.5 — GPU Backend Evaluation 待评估场景

| 场景 | 同机对照时应记录的指标 |
| --- | --- |
| 连续缩放、侧栏收展、跨 1×/2× 显示器 | 原生锚点与 WebView 的边缘偏差、闪烁、帧耗时及 DPI 切换后的首帧 |
| 菜单、半透明对话框、tooltip 跨越网页边界 | 遮挡、裁剪、点击命中，以及临时隐藏网页时焦点能否恢复 |
| 中文组字、Tab/Shift-Tab 和 VoiceOver | 输入法候选窗口位置、朗读顺序与原生/网页间的焦点交接 |
| 多轮挂载、重载、切后台与关闭 | 宿主及 WebKit 子进程的 RSS、CPU、实例数、关闭后退出时间和迟到响应 |

对照需固定同一套资源、权限、窗口尺寸、显示器和操作序列。00.4 的数据来自默认后端。

## 明确不在本阶段

这些方向还没有被单独的需求确认，不能提前实现：

- Projects 业务模块
- SQLite 业务数据库和 `.db` 导入导出
- 远程 Web 内容和用户 HTML 导入
- 给远程页面、用户导入内容或插件分配宿主 IPC
- 插件注册和加载
- OpenDesignPortal
- Git 自动备份
- 用户登录或账号
- 云服务与同步
- Web、iOS、iPadOS 客户端
- 主题持久化

数据原则已经写在 `docs/ARCHITECTURE.md`。原则本身不是实现许可。

## 之后

下一阶段的范围由 Codex Review 后的新任务决定。
