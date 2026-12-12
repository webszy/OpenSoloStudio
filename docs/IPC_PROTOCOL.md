# OpenSoloStudio IPC v1

Hybrid Demo 的内置主文档可调用五个宿主方法，接收两个状态事件。所有消息以 UTF-8 JSON 编码。版本号为整数 `1`。Rust 持有计数器和应用的有效主题。

## 请求、响应和事件

```json
{"version":1,"id":"request-001","method":"demo.echo","params":{"message":"你好，Rust"}}
```

宿主使用相同 ID 回复，响应只带 `result` 或 `error` 中的一项。

```json
{"version":1,"id":"request-001","result":{"message":"你好，Rust"}}
```

```json
{"version":1,"id":"request-002","error":{"code":"METHOD_NOT_FOUND","message":"Unsupported IPC method"}}
```

事件独立于请求，没有请求 ID。

```json
{"version":1,"event":"demo.counter.changed","payload":{"value":10,"revision":12}}
```

请求必须是包含示例中四个字段的 JSON 对象。宿主拒绝位置数组、未知或重复的顶层字段以及无效 JSON。ID 为 1–64 个 ASCII 字母、数字、点、短横线或下划线，同一文档内每次调用分配不同 ID。方法名为 1–64 个 UTF-8 字节，完整请求上限为 16,384 字节。无法安全取得唯一 ID 时，错误响应使用 `id: null`。SDK 通过该次 WebKit 调用自己的回复通道匹配这类 `INVALID_REQUEST` 或 `PERMISSION_DENIED`，其他响应仍须匹配请求 ID。

| 方法 | `params` | `result` |
| --- | --- | --- |
| `demo.echo` | 只含 `message` 的对象。字符串最多 2,048 个 UTF-8 字节，可为空 | `{ "message": "你好，Rust" }` |
| `demo.getState` | `{}` | `{ "value": 10, "revision": 12 }` |
| `demo.increment` | `{}` | 增加 1 后的计数快照，与该次变更事件内容一致 |
| `app.getInfo` | `{}` | `{ "name": "OpenSoloStudio", "version": "0.1.0", "protocolVersion": 1 }`，版本取自本次构建 |
| `app.getTheme` | `{}` | `{ "mode": "dark", "revision": 12 }`，有效模式为 `light` 或 `dark` |

`demo.counter.changed` 由原生 Increment、Reset 和网页 Increment 产生。`app.theme.changed` 在有效主题发生变化时产生，载荷与 `app.getTheme` 相同。两类快照使用同一 Rust 修订号，客户端分别记录各类已显示的最高修订号。打开新文档后主动查询最新状态。

## SDK 用法

可信页面按顺序加载 WK 适配器、`studio.js` 和自己的脚本。连接就绪后即可调用。

```js
async function readState() {
  try {
    const state = await studio.invoke('demo.getState');
    console.log(state.value);
    const echo = await studio.invoke('demo.echo', { message: '你好，Rust' });
    console.log(echo.message);
  } catch (error) {
    console.log(error.code);
  }
}

const changed = ({ value }) => console.log(value);
const connectionChanged = ({ connected }) => { if (connected) readState(); };
studio.on('demo.counter.changed', changed);
studio.on('studio.connection', connectionChanged);
if (studio.connected) readState();

// 组件卸载时调用。
function unmount() {
  studio.off('demo.counter.changed', changed);
  studio.off('studio.connection', connectionChanged);
}
```

`studio.connection` 是 SDK 本地生命周期通知。SDK 与 Rust 对每个文档各自限制最多 16 项待处理调用。SDK 为请求启动 4 秒定时器，依 ID 匹配响应并清理 Promise，丢弃重复或迟到的响应。超时只结束客户端等待。已执行的状态修改可能已经生效，调用方可用 `demo.getState` 核对结果。

会话被撤销、传输关闭或文档触发 `pagehide` 时，待处理调用收到 `DISCONNECTED`。握手也随文档断开而结束。`pagehide.persisted` 为真时保留订阅，文档从页面缓存恢复并通过新握手后，已有 `studio.connection` 订阅者会再次收到连接通知。

| 错误码 | 含义 |
| --- | --- |
| `INVALID_REQUEST` | 请求结构、ID 或大小无效，或另一个待处理请求使用了相同 ID |
| `INVALID_PARAMS` | 已注册方法的参数字段、类型或长度无效 |
| `METHOD_NOT_FOUND` | 方法未注册 |
| `UNSUPPORTED_VERSION` | 请求指定了其他协议版本 |
| `PERMISSION_DENIED` | 来源或文档会话校验失败，或排队后文档失效 |
| `INTERNAL_ERROR` | 宿主无法完成操作，例如计数超过 `u32` 范围 |
| `BUSY` | SDK 或宿主待处理调用已满 |
| `TIMEOUT`、`DISCONNECTED`、`INVALID_RESPONSE` | 客户端超时、文档/传输关闭或响应结构与 ID 不匹配 |

## WKWebView 传输与信任边界

- 只有 Hybrid 视图的 `WKUserContentController` 在 page world 注册 `studio`。单独的 Web Demo 无此处理器。生产配置继续使用静态资源清单、只准可信入口的主框架导航、CSP 和非持久数据存储。
- 可信主文档的当前导航完成时，宿主生成 UUID，调用固定入口 `studioTransport.connect(session)`。适配器发送 `[session, "ready"]`。宿主收到就绪消息且连接调用成功返回后，原生状态变为 Connected。请求的传输外层为 `[session, json字符串]`。控制帧和 UUID 不属于协议方法或业务参数。
- 对每条入站消息，宿主核对 WebKit 报告的发送视图与 frame 所属视图的对象身份、主 frame、page world、frame 和当前视图的完整入口 URL，以及 `WKSecurityOrigin` 的 scheme、主机和端口。入口固定为 `opensolo://local/web/hybrid-demo/index.html`。最后匹配活跃文档 UUID。iframe 即使携带相同 UUID 也会被拒绝。
- 响应通过 `WKScriptMessageHandlerWithReply` 提供的原始 reply block 返回。事件使用 `callAsyncJavaScript` 的参数字典绑定会话标识与 JSON，脚本函数体固定。SDK 比较事件会话后才通知订阅者。Web 页面通过 DOM `textContent` 展示 Echo。
- 主文档重新导航会撤销旧会话，并通过 `studioTransport.disconnect(session)` 通知仍存活的文档。适配器只断开令牌匹配的会话。当前导航取消后可从原生面板 Reload。离页、关闭或原生 Reload 会释放 Hybrid WebView，回到页面后重新握手。待处理的 Rust 调用执行前检查所属文档是否仍有效。日志最多保留 32 条，内容为请求 ID、方法或接入阶段、方向、宿主耗时、结果、错误码和生命周期。日志省略 Echo 正文与文档令牌。

```bash
node --test scripts/tests/studio-sdk.test.cjs
scripts/bundle.sh
fixture="$(scripts/prepare-hybrid-test.sh)"
open -n -W --stderr "${fixture%/*}/hybrid.log" "$fixture"
```

在夹具中进入 Hybrid Demo 查看逐项结果，点击 Test external navigation 和 Test document reload，再切换到 Web Demo 查看无特权对照。夹具只修改临时签名副本内的 Web 资源，发布包使用正常适配器。[运行记录](TEST_REPORT.md) · [Apple 消息回复接口](https://developer.apple.com/documentation/webkit/wkscriptmessagehandlerwithreply)
