# Roadmap

## Phase 00.1 — 项目初始化（当前）

验证 macOS 上的 Rust、GPUI、GPUI Kit、Cargo workspace 和 App Sandbox。

完成标准是原生窗口能启动，GPUI Kit 组件能显示，release `.app` 能打包签名，沙箱容器里的读写经过实际执行。结果写在 `docs/TEST_REPORT.md`。

本阶段结束后停止，等待 Codex Review。

## 明确不在本阶段

这些方向还没有被单独的需求确认，不能提前实现：

- Projects 业务模块
- SQLite 业务数据库和 `.db` 导入导出
- WKWebView
- Native / Web IPC
- 插件注册和加载
- OpenDesignPortal
- Git 自动备份
- 用户登录或账号
- 云服务与同步
- Web、iOS、iPadOS 客户端

数据原则已经写在 `docs/ARCHITECTURE.md`。原则本身不是实现许可。

## 之后

下一阶段的范围由 Review 之后的新任务决定。不要把上面的清单自动当成 Phase 00.2。
