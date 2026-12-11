# Roadmap

## Phase 00.1 — 项目初始化（完成）

验证 macOS 上的 Rust、GPUI、GPUI Kit、Cargo workspace 和 App Sandbox。

原生窗口能启动，release `.app` 能打包签名，沙箱容器里的读写经过实际执行。组件像素当时没有截到。结果写在 `docs/TEST_REPORT.md`。

## Phase 00.2 — 原生 App Shell（完成）

在已有窗口上建立 Sidebar、Toolbar 和内容区。页面只有 Native Demo、Web Demo、Hybrid Demo 和 Settings。主题可以在 System、Light、Dark 之间切换，默认跟随系统，不写入磁盘。

此阶段的 Web Demo 和 Hybrid Demo 均为占位页。

## Phase 00.3 — 本地 WKWebView（待 Codex Review）

Web Demo 将系统 WKWebView 嵌入原生窗口。签名包随附四项离线资源，原生壳管理布局、焦点、重载和释放。已验证沙箱运行、页面网络隔离、中文组字、连续切页与移动包启动。[阶段验收记录](TEST_REPORT.md#phase-003--wkwebview2026-12-12)

Hybrid Demo 保留占位。待审阅事项包括网页辅助功能树、复杂 GPUI 浮层和长时间运行的内存表现。

## 明确不在本阶段

这些方向还没有被单独的需求确认，不能提前实现：

- Projects 业务模块
- SQLite 业务数据库和 `.db` 导入导出
- 远程 Web 内容和用户 HTML 导入
- Native / Web IPC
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
