# Test Report

公开版用 `~` 表示测试机的用户主目录。

阶段 00.1。本文件只记录已经执行的命令。未执行或无法观察的项目保持 `NOT TESTED`。

环境：

- macOS 27.0.1（Build 26A434），Apple Silicon
- Xcode SDK 27.2
- Rust 1.100.1（`rustc 1.100.1 (20ddd0171 2026-11-25)`，`cargo 1.100.1`）
- 初始化前的默认工具链是 Rust 1.98.0，不能编译 `gpui-kit` 0.13
- `security find-identity -p codesigning -v`：`0 valid identities found`
- 验证时 `defaults read -g AppleInterfaceStyle` 为 `Dark`
- 依赖：`gpui-kit` 0.13.0，`gpui-component` 0.13.0，`gpui-base` 0.13.0，`gpui-kit-assets` 0.13.0，`gpui-pre` 0.3.16

执行日期：2026-12-11。工作目录：仓库根目录。`PATH` 包含 Homebrew 的 `rustup` 和 Rust 1.100.1。

## 命令结果

| 检查 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check` | PASS |
| `cargo check --workspace` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo test --workspace` | PASS |
| `cargo build --workspace --release` | PASS |
| 开发运行：GPUI 窗口启动 | PASS |
| GPUI Kit 组件像素 | NOT TESTED |
| 窗口标题文字与浅色/深色像素 | NOT TESTED |
| `scripts/bundle.sh` 打包 | PASS |
| 签名与 sandbox entitlement | PASS |
| 签名后的应用启动 | PASS |
| 沙箱容器内文件读写 | PASS |

## 记录

### `cargo fmt`、`check`、`clippy`、`test`、`release`

同一次执行，日志 `/tmp/oss-phase001-verify.log`。

```text
FMT_EXIT=0
CHECK_EXIT=0
CLIPPY_EXIT=0
TEST_EXIT=0
RELEASE_EXIT=0
```

`cargo test --workspace`：

```text
running 4 tests
test tests::system_appearance_maps_onto_kit_theme_mode ... ok
test tests::phase_label_identifies_this_stage ... ok
test tests::probe_file_stays_under_the_given_home ... ok
test tests::application_home_comes_from_the_system ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`cargo build --workspace --release` 在把 `[profile.release]` 设为 `strip = "none"` 和 `split-debuginfo = "off"` 之后重新链接，`Finished release profile [optimized] target(s) in 1m 31s`，退出码 0。日志里没有 `rust-objcopy` 警告。

在此之前，未设置 `strip = "none"` 时，同一命令也会退出 0，但 rustc 收到 `-C strip=debuginfo`，随后报错：

```text
warning: stripping debug info with `rust-objcopy` failed: signal: 6 (SIGABRT)
Library not loaded: @rpath/libLLVM.dylib
Referenced from: ~/.rustup/toolchains/1.100.1-aarch64-apple-darwin/lib/rustlib/aarch64-apple-darwin/bin/rust-objcopy
```

原因是 Rust 1.77 起，`debug = false` 的 profile 会隐式剥离调试信息，而 1.100.1 minimal 工具链的 `rust-objcopy` 没有 `libLLVM.dylib`。显式 `strip = "none"` 之后，当前 release 构建不再出现这条警告。产物仍约 22MB。

### 开发运行：未加沙箱的窗口

命令：直接运行 `target/debug/opensolo-studio`（与 `scripts/dev.sh` 使用的同一个未签名开发二进制）。进程保持运行，stdout 只有：

```text
opensolo-studio: opening window
```

`lsappinfo`：`bundleID=[ NULL ]`，可执行文件是 `target/debug/opensolo-studio`，记录里没有 `sandboxed`。

`CGWindowListCopyWindowInfo(.optionAll)`：owner `opensolo-studio`，layer 0，alpha 1，720×512，原点 (600, 315)，window id 13721。`kCGWindowName` 和 `kCGWindowIsOnscreen` 这两个键不存在。`kCGWindowMemoryUsage` 为 2432。进程随后被结束，`pgrep -x opensolo-studio` 无结果。

同一二进制的未加沙箱探针：

```bash
OPENSOLOSTUDIO_SANDBOX_PROBE=only target/debug/opensolo-studio
```

退出码 0：

```text
sandbox-probe: status=ok
sandbox-probe: home=~
sandbox-probe: file=~/Library/Application Support/OpenSoloStudio/sandbox-probe.txt
```

该路径不包含 `/Library/Containers/`。探针文件和因此创建的空目录已删除。这次结果只说明开发运行写到用户主目录，不能当作沙箱通过。

### 打包、签名、entitlement

```bash
scripts/bundle.sh
```

退出码 0。输出要点：

```text
Finished `release` profile [optimized] target(s) in 0.48s
No Developer ID or Apple Development identity found. Using an ad-hoc signature.
dist/OpenSoloStudio.app: valid on disk
dist/OpenSoloStudio.app: satisfies its Designated Requirement
[Key] com.apple.security.app-sandbox
[Value]
    [Bool] true
```

`codesign -dv --verbose=2 dist/OpenSoloStudio.app`：

```text
Identifier=app.opensolostudio.macos
Format=app bundle with Mach-O thin (arm64)
CodeDirectory v=20400 size=44593 flags=0x2(adhoc) hashes=1383+7 location=embedded
Signature=adhoc
TeamIdentifier=not set
```

二进制：`file` 报告 Mach-O 64-bit executable arm64，约 22MB。

### 签名后的应用启动

命令：直接执行 `dist/OpenSoloStudio.app/Contents/MacOS/opensolo-studio`。这是已签名 bundle 里的可执行文件，entitlement 会生效。进程存活期间 stdout 为 `opensolo-studio: opening window`。

`lsappinfo`：`bundleID="app.opensolostudio.macos"`，bundle path 指向 `dist/OpenSoloStudio.app`，`type="Foreground"`，记录含 `sandboxed`。

窗口：owner `OpenSoloStudio`，layer 0，alpha 1，720×512，原点 (600, 315)，window id 13722。内容尺寸请求是 720×480，多出的高度与系统标题栏一致。`kCGWindowName` 仍不存在，所以窗口服务器没有返回标题字符串。进程已结束。

没有为这次启动增加 Metal、JIT 或其他 entitlement。窗口在仅有 `com.apple.security.app-sandbox` 时创建成功。

### 沙箱容器读写

```bash
scripts/verify-sandbox.sh
```

退出码 0：

```text
dist/OpenSoloStudio.app: valid on disk
dist/OpenSoloStudio.app: satisfies its Designated Requirement
[Key] com.apple.security.app-sandbox
    [Bool] true
sandbox-probe: status=ok
sandbox-probe: home=~/Library/Containers/app.opensolostudio.macos/Data
sandbox-probe: file=~/Library/Containers/app.opensolostudio.macos/Data/Library/Application Support/OpenSoloStudio/sandbox-probe.txt
sandbox probe passed: ~/Library/Containers/app.opensolostudio.macos/Data/Library/Application Support/OpenSoloStudio/sandbox-probe.txt
```

脚本还读回了文件内容，并要求它等于 `opensolo-studio sandbox probe ok`。探针在打开窗口之前退出，所以这条验证的是沙箱文件读写，不是 GPU 窗口。

### 未完成的视觉检查

```bash
screencapture -l <window id> -o /tmp/oss-dev-window.png
screencapture -l 13722 -o /tmp/oss-signed-window.png
```

两次都失败，退出码 1，输出 `could not create image from window`。当前进程没有屏幕录制权限。因此下列项目是 `NOT TESTED`：

- `Label`、`Button`、`v_flex` 是否实际画出来
- 标题栏上的 “OpenSoloStudio” 文字
- 系统深色外观下的组件颜色，以及浅色外观

代码在开窗前调用 `gpui_kit::init`，视图使用 GPUI Kit 的 `Label`、`Button` 和 `v_flex`，并用 `Theme::sync_system_appearance` 跟随系统外观。进程没有 panic。这些事实不能代替像素确认。

## Codex Review 复核（2026-12-11，提交 `44a40aa`）

| 命令或检查 | 本次结果 |
| --- | --- |
| `cargo fmt --all -- --check` | PASS |
| `cargo check --workspace --locked --offline` | PASS |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | PASS |
| `cargo test --workspace --locked --offline` | PASS，4 个测试 |
| `cargo build --workspace --release --locked --offline` | PASS |
| `plutil -lint apps/macos/resources/*.plist` | PASS，两个 plist 均有效 |
| `codesign --verify --strict --verbose=2 dist/OpenSoloStudio.app` | PASS，检查已有 bundle |
| `codesign -d --entitlements - dist/OpenSoloStudio.app` | PASS，已有签名仅含 `com.apple.security.app-sandbox = true` |
| 重新打包、运行容器读写探针、开发版与签名版窗口交互、组件显示及外观切换 | NOT TESTED |

## 三项审查修复回归（2026-12-11）

| 命令或检查 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check`、`cargo check --workspace`、`cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo test --workspace` | PASS，4 个测试 |
| `cargo build --workspace`、`scripts/build.sh`、`scripts/bundle.sh` | PASS，默认目录的 release 包通过 ad-hoc 签名验证 |
| 自定义 `CARGO_TARGET_DIR` 运行 `scripts/bundle.sh`，用 `dwarfdump --uuid` 对比产物 | PASS。在临时工作区的默认 `target/release/opensolo-studio` 放置不同的 Mach-O，并将实际构建目录设为带空格的路径。签名包与 Cargo 产物的 UUID 相同，与默认目录中的文件不同。 |
| `scripts/verify-sandbox.sh` | PASS。最终签名包仅有布尔值为真的沙箱权限，探针在系统分配的容器内写入并读回文件。 |
| 在临时副本上用 `codesign --force --sign - --entitlements` 准备 5 种签名，再执行 `scripts/verify-sandbox.sh` | PASS。额外的值为假的权限键、沙箱值为假、整数 `1`、字符串 `"true"`、空字典均通过签名完整性检查，随后因权限字典不符退出 1，均在启动探针前结束。 |
| 启动实际开发版与签名版，通过 `CGWindowListCopyWindowInfo` 按进程检查窗口 | PASS，两者均有 layer 0 窗口 |
| 外部辅助功能驱动点击关闭按钮 | FAIL。`AX close unavailable, trusted=false`，驱动退出 1。 |
| 临时测试副本通过 AppKit `performClose:` 关闭自身窗口 | PASS。开发版与 ad-hoc 签名版各启动两次，每次均观察到标题为 `OpenSoloStudio` 的可见窗口，执行关闭动作后进程均自行退出 0。首次驱动只查询 `keyWindow`，退出 2 并输出 `TEST no visible key window`；按窗口标题定位后完成上述四次检查。 |
| 实际鼠标点击、Dock 点击重启及组件像素 | NOT TESTED |

## Phase 00.2（2026-12-11）

环境与阶段 00.1 相同：macOS 27.0.1（26A434），Apple Silicon，Xcode SDK 27.2，Rust 1.100.1。验证时 `defaults read -g AppleInterfaceStyle` 为 `Dark`。依赖版本没有变化，`Cargo.lock` 没有改动。主显示器 `NSScreen` frame 为 1920×1080、visible frame 为 1920×1050、backing scale 为 2。另一台竖屏显示器 frame 为 1080×1920。没有新增 entitlement。

### 命令结果

| 检查 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check` | PASS |
| `cargo check --workspace` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo test --workspace` | PASS，6 个测试 |
| `cargo build --workspace --release` | PASS，日志没有 `rust-objcopy` 警告 |
| 开发运行：进程启动并出现 layer 0 窗口 | PASS |
| 签名 `.app`：`codesign --verify` 与仅含沙箱的 entitlement | PASS |
| `scripts/verify-sandbox.sh` | PASS |
| 签名应用启动并出现 layer 0 窗口，`lsappinfo` 含 `sandboxed` | PASS |
| 未加沙箱的 `OPENSOLOSTUDIO_SANDBOX_PROBE=only` | PASS，写到用户主目录；探针文件已删除 |
| Sidebar 展开收起、导航切换、窗口拖拽缩放 | NOT TESTED |
| 原生组件的 hover、active、disabled、focus、鼠标和键盘 | NOT TESTED |
| Tab 焦点顺序 | NOT TESTED |
| 中文输入法 | NOT TESTED |
| 菜单和对话框层级 | NOT TESTED |
| 长内容滚动 | NOT TESTED |
| System / Light / Dark 的实际颜色，以及标题栏是否仍跟随系统 | NOT TESTED |
| 多次切页后的状态保留和资源释放 | NOT TESTED |
| Retina 像素 | NOT TESTED |
| 窗口截图 | NOT TESTED |
| 关闭按钮和 Dock 重启 | NOT TESTED |

`cargo test --workspace` 的 6 个测试：

```text
test theme::tests::system_preference_follows_the_window_appearance ... ok
test app::tests::phase_label_identifies_this_stage ... ok
test navigation::tests::pages_have_distinct_ids_and_titles ... ok
test theme::tests::explicit_preference_ignores_the_window_appearance ... ok
test tests::application_home_comes_from_the_system ... ok
test tests::probe_file_stays_under_the_given_home ... ok
```

阶段 00.1 的探针路径测试和 `application_home` 测试仍在。`QuitMode::LastWindowClosed` 没改。

### 开发窗口

直接运行 `target/debug/opensolo-studio`。stdout 只有 `opensolo-studio: opening window`。进程在检查期间保持运行，RSS 约 97MB，随后被结束。

`CGWindowListCopyWindowInfo(.optionAll)`：owner `opensolo-studio`，layer 0，alpha 1，1008×714，原点 (456, 211)，window id 14048。`kCGWindowName` 和 `kCGWindowIsOnscreen` 不存在。`kCGWindowMemoryUsage` 为 2432。代码请求的内容尺寸是 1120×760，居中原点是 (400, 175)。窗口服务器返回的 frame 更小，水平方向仍落在 1920 宽主屏的中心（456 + 1008 / 2 = 960）。

同一二进制的未加沙箱探针退出码 0，home 是 `~`，路径不含 `/Library/Containers/`。探针文件已删除。

### 签名应用

`scripts/bundle.sh` 退出码 0。没有 Developer ID，使用 ad-hoc 签名。`codesign --verify --strict` 通过。entitlement 字典只有 `com.apple.security.app-sandbox = true`。

```text
Identifier=app.opensolostudio.macos
Format=app bundle with Mach-O thin (arm64)
CodeDirectory v=20400 size=59761 flags=0x2(adhoc) hashes=1857+7 location=embedded
Signature=adhoc
TeamIdentifier=not set
```

可执行文件 30483056 字节。

`scripts/verify-sandbox.sh` 退出码 0。容器探针：

```text
sandbox-probe: status=ok
sandbox-probe: home=~/Library/Containers/app.opensolostudio.macos/Data
sandbox-probe: file=~/Library/Containers/app.opensolostudio.macos/Data/Library/Application Support/OpenSoloStudio/sandbox-probe.txt
```

直接执行 `dist/OpenSoloStudio.app/Contents/MacOS/opensolo-studio`。stdout 为 `opensolo-studio: opening window`。`lsappinfo`：`bundleID="app.opensolostudio.macos"`，`type="Foreground"`，记录含 `sandboxed`。窗口 owner `OpenSoloStudio`，layer 0，alpha 1，1008×714，原点 (456, 211)，window id 14049。进程已结束。没有为这次启动增加 Metal 或 JIT entitlement。

`screencapture -l 14048` 和 `screencapture -l 14049` 都失败，输出 `could not create image from window`。当前进程没有屏幕录制权限。因此不能根据截图判断组件、主题或文字。

首帧没有把进程打崩。这只能说明 Native Demo 的组件树在创建后没有立即 panic，不能说明交互、输入法或颜色正确。

### 组件接入

这些调用能通过 `cargo check`，并且出现在默认打开的 Native Demo 上：

- Typography：`Label` 的 `text_xl`、`text_lg`、`text_sm`
- Button：primary、secondary、danger、ghost、disabled、带图标的按钮
- Icon：`IconName` 的 Search、Sun、Moon、Palette，以及导航用的 SquareTerminal、Globe、Frame、Settings
- Text input：单行 `Input`，占位符是“在这里输入中文”；禁用输入是另一个 `InputState`
- Checkbox、Switch，各有一个禁用项
- Select：Native、Web、Hybrid
- Tooltip、`Button::dropdown_menu`、`Window::open_dialog`
- 页面和内部 40 行区域使用 `overflow_scrollbar`
- `Separator::horizontal`

GPUI Kit 0.13 的单行 `Input::tab_index` 只保存字段，渲染路径不读取它。禁用输入也没有 `tab_stop` 方法。Demo 改为设置输入引擎的 `FocusHandle`。这个差异没有经过键盘实测。

### 人工验证

下面各项这次都是 `NOT TESTED`。需要有人在本机打开窗口后操作。不要把编译通过或进程还活着写成这些项通过。

1. 运行 `scripts/dev.sh`。确认窗口有系统标题栏、左侧导航和上方工具栏，没有多余的状态栏。
2. 点击 Native Demo、Web Demo、Hybrid Demo、Settings。选中项应跟着变，工具栏标题应跟着变。Web 和 Hybrid 只有说明文字。
3. 点工具栏里的 Sidebar 按钮。导航应收成图标，再点一次展开。收起后按钮仍可点。
4. 拖动窗口边缘。窗口应能变大变小，并停在不小于 840×560 的尺寸。内容不应画出窗口。
5. 在 Native Demo 里把页面和内部列表滚到末尾，确认能看到后面的行。
6. 依次操作按钮、输入框、复选框、开关、下拉选择、tooltip、菜单和对话框。禁用项不应触发动作。菜单里的 Disabled item 不可点。
7. 用 Tab 和 Shift-Tab 移动焦点，确认能到达可操作控件，并跳过禁用的按钮、复选框和开关。
8. 在输入框切换到中文输入法，输入并上屏一组中文。
9. 打开菜单和对话框，确认它们画在页面之上，关闭后页面仍在。
10. 在 Native Demo 输入文字并记住 Instance 编号，切到 Settings 再切回来。编号和文字应还在。
11. 在 Settings 切换 System、Light、Dark。Sidebar、工具栏、内容区和 Kit 组件应一起变化。标题栏保持系统外观。退出后重新打开，应回到系统主题。
12. 再运行签名包里的可执行文件，重复 2 和 11。行为应与开发运行一致。

### 本阶段已知限制

- 没有 Developer ID。签名是 ad-hoc，只适合本机沙箱验证。
- Release 保留调试信息，签名包内可执行文件约 29MB。
- 主题不持久化。
- Web Demo 和 Hybrid Demo 没有 WebView，也没有 IPC。
- 请求的窗口尺寸和 `CGWindowList` 观察到的 frame 不一致。像素未确认。
- 辅助功能权限仍不可用。本阶段没有重做关闭按钮点击。阶段 00.1 里 `AX close` 的 FAIL 不能据此改判。

### Codex Review 复核（2026-12-12，`b8a50f2`）

| 命令或检查 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check` | PASS |
| `cargo check --workspace` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo test --workspace` | PASS，6 个测试 |
| `cargo build --workspace --release` | PASS |
| `scripts/verify-sandbox.sh` | PASS，现有签名包通过签名、entitlement 字典和容器读写检查 |
| `/private/tmp/oss-review-fixes.wJS8PM/window-check target/debug/opensolo-studio dist/OpenSoloStudio.app/Contents/MacOS/opensolo-studio` | 两个进程均检测到 layer 0 窗口（PASS）。关闭探针返回 1（FAIL），两次均输出 `AX close unavailable, trusted=false`。点击关闭按钮后进程是否退出为 NOT TESTED |
| 实际 Tab 顺序、VoiceOver 播报、中文输入法和主题切换 | NOT TESTED |

### Tab 顺序与主题辅助功能修复（2026-12-12）

| 命令或检查 | 结果 |
| --- | --- |
| `cargo fmt --all`、`cargo fmt --all -- --check`、`cargo check --workspace` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo test --workspace --locked` | PASS，两次测试各通过 6 个单元测试 |
| `cargo build --workspace`、`cargo build --workspace --release`、`scripts/build.sh` | PASS |
| `scripts/bundle.sh`、`scripts/verify-sandbox.sh` | PASS，ad-hoc 签名通过校验，entitlement 字典仅含布尔值为真的 App Sandbox 项，容器文件读写通过 |
| `scripts/dev.sh` | PASS，启动开发进程，输出 `opensolo-studio: opening window`，检查后用 Ctrl-C 结束 |
| `/private/tmp/oss-review-fixes.wJS8PM/window-check target/debug/opensolo-studio dist/OpenSoloStudio.app/Contents/MacOS/opensolo-studio` | 两个构建均检测到 layer 0 窗口（PASS）。命令行关闭探针返回 1（FAIL），两次均输出 `AX close unavailable, trusted=false` |

以下检查通过 macOS 图形界面在上述新签名包中执行。焦点通过按键实际触发的控件动作和屏幕上的焦点框确认。

| 操作 | 结果 |
| --- | --- |
| 从可编辑输入框按五次 Shift-Tab 后回车，再按五次 Tab 并输入 `Tab test` | PASS，Primary 的点击计数由 0 变为 1，随后文字进入可编辑输入框 |
| 从可编辑输入框连续用 Tab 和空格操作复选框、开关，再按 Tab 和回车打开 Select | PASS，可用复选框和开关依次变为 `on`，禁用项被跳过。下方向键和回车将 Select 从 Native 改为 Web |
| 从 Select 按 Tab，查看焦点框，再按 Shift-Tab 和回车 | PASS，`Hover for tooltip` 按钮显示焦点框，逆向一步重新展开 Select。选回 Native 后，Shift-Tab 和空格依次将开关、复选框恢复为 `off` |
| 打开 Settings，在默认 System 状态下查看辅助功能树，再依次点击 Light、Dark、System | PASS，三个控件均报告为 `toggle button`，每次仅对应偏好的按钮为 `on`，其余两个为 `off`。系统外观为 Dark 时选择 System，System 按钮为 `on`，Dark 按钮为 `off` |
| 点击签名包的系统关闭按钮 | PASS，最后一个窗口关闭后，系统报告 `app.opensolostudio.macos` 的 `isRunning` 为 `false` |
| 开发版逐控件交互、VoiceOver 实际语音播报 | NOT TESTED。图形工具可操作签名包，选择独立开发二进制时返回 `Invalid app` |

## Phase 00.3 · WKWebView（2026-12-12）

### 签名启动对照

开发环境为 Apple Silicon、macOS 27.0.1 (26A434)、Rust 1.100.1，使用原有 gpui-pre / Metal 后端。

| 命令或操作 | 结果 | 观测 |
| --- | --- | --- |
| `scripts/bundle.sh`、`scripts/verify-sandbox.sh`，仅 App Sandbox entitlement | PASS | 签名验证成功，探针在容器内写入并读取数据。 |
| 同一签名包打开 Web Demo，再点 Reload | FAIL | 两次均显示 `Web content process exited`。05:42:25 的系统日志记录 `Application does not have permission to communicate with network resources` 和 `WebProcessProxy::processDidTerminateOrFailedToLaunch: reason=Crash`。WebContent 在加载本地页面前退出。 |
| 同一发布二进制和资源，在临时副本上额外签入 `com.apple.security.network.client` 后用 `open -n -W` 启动 | PASS | WebContent 启动，本地 HTML、CSS、SVG 和 JS 均显示。点击 Add one 后计数从 0 变为 1。 |
| 最终权限下执行 `scripts/verify-sandbox.sh` | PASS | `codesign --verify --strict` 通过，签名中两个值均为布尔真，探针在系统返回的容器 Data 内写入并回读成功。 |

### 工程检查

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --all`、`cargo fmt --all -- --check` | PASS |
| `cargo check --workspace` | PASS |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS |
| `cargo test --workspace` | PASS，8 项。新增用例覆盖开发与打包资源来源，以及资源缺失时的错误。 |
| `cargo build --workspace --release`、`scripts/build.sh`、`scripts/bundle.sh` | PASS，实际生成并验证 ad-hoc 签名包。 |
| `scripts/dev.sh` | PASS，WindowServer 记录开发进程的可见窗口为 1120 × 792 点。 |
| 启用桌面辅助功能后打开原有 Native Demo | FAIL，debug 进程在 `gpui-pre` 的 `window/a11y.rs:416` 触发 `Duplicate a11y node id: #10950699568710443844`，回溯经过 Kit `Label`。 |
| 为重复分组及滚动行分配稳定 ID 后复测 | PASS，debug 构建的辅助功能树可读取所有分组及 Scroll row 1 至 40，随后成功进入 Web Demo、点击计数、返回 Native Demo 并关闭。 |

桌面工具直接绑定开发二进制时返回 `Invalid app`。交互复测使用无 Resources 目录的临时 `DevShell.app`，其可执行文件符号链接指向同一个 `target/debug/opensolo-studio`。该二进制没有沙箱 entitlement，解析后的可执行文件路径触发内嵌资源分支。签名包通过 LaunchServices 单独启动并操作。[开发版截图](screenshots/00.3-development.jpg)

### W-01 至 W-15

| ID | 结果 | 实测证据 |
| --- | --- | --- |
| W-01 同窗嵌入 | PASS | 在原生侧栏点击 Web Demo，同一窗口内出现网页。上方两个原生工具区与左侧导航均可点击。 |
| W-02 本地 HTML | PASS | 开发版与沙箱发布版都显示页面标题 OpenSoloStudio Web Demo。 |
| W-03 CSS 和图片 | PASS | 实际截图可见布局和窗口 SVG，主题改为 Light 后页面换色。策略测试页的正对照图片成功解码。 |
| W-04 JavaScript | PASS | 首屏显示 JavaScript is running，鼠标点击 Add one 将 0 改为 1，Reload 后回到 0。 |
| W-05 离线运行 | PASS（WebKit 会话级断网） | 独立签名验收包使用拒绝连接且禁止直连回退的代理，共用数据存储的 HTTPS 对照请求返回系统断网错误 `NSURLErrorDomain -1009`。Demo 冷启动、Reload、图片与计数器均正常。 |
| W-06 鼠标和键盘 | PASS | 计数按钮、网页滚动和键盘输入生效；滚动可见最后一项 workspace.svg。 |
| W-07 中文输入与焦点 | PASS | 在 Web 输入框逐键输入 `n i h a o`，可见带下划线的 `ni'hao`，按空格后显示“你好”。移动包内从 Web 输入切回原生字段，实际输入进入该字段。 |
| W-08 窗口与侧栏 | PASS | 2× Retina 环境测得 60 次窗口尺寸更新均符合视图边界。侧栏收展后网页边缘跟随，系统缩放后截图从 2240 × 1584 变为 3840 × 2100。 |
| W-09 切页与生命周期 | PASS | 25 次 Web → Native → Web 往返，逐次检查选中页和加载状态。计数 1 与“你好”保留。连续 Reload 5 次后状态已重置。最小化、恢复、关闭与重新启动均实际执行。 |
| W-10 外部导航与远程请求 | PASS | 点击固定外部链接后留在原页面，原生委托输出 `webview: navigation denied`。另外，WebKit 触发 `img-src` 和 `connect-src` 策略事件，分别拒绝远程图片和 Fetch。 |
| W-11 越界文件读取 | PASS | 与可见本地图片字节相同的 `outside.svg` 放在 `Resources` 下、Demo 目录之外。通过 `file:` 读取失败，未列入清单的 `opensolo://local/outside.svg` 也失败。 |
| W-12 Release 打包 | PASS | bundle 中的 `Contents/Resources/web/demo` 含四项静态资源，签名验证通过。 |
| W-13 签名沙箱运行 | PASS | 完整 entitlement 字典检查、容器读写及同一签名配置下的实际网页渲染、输入均通过。单项权限对照的失败保留在上表。 |
| W-14 移动包 | PASS | `ditto` 将原签名包复制到仓库之外含空格的目录并改名为 `Studio Final.app`。`diff -rq` 无差异，`codesign --verify --strict` 成功。通过 LaunchServices 冷启动，HTML、CSS、JS、SVG 与输入均正常。 |
| W-15 原生 UI | PASS | Native Demo 的 Primary 计数加一，Settings 的 Light 选中并改变主题，Hybrid 显示占位，侧栏可收展。Page info 对话框可见、可关闭，页面随后恢复。 |

[签名包与中文上屏](screenshots/00.3-web-demo.jpg) · [拼音组字](screenshots/00.3-ime-composition.jpg) · [浅色主题](screenshots/00.3-light.jpg) · [侧栏收起](screenshots/00.3-sidebar-collapsed.jpg) · [原生对话框](screenshots/00.3-dialog.jpg) · [资源策略测试](screenshots/00.3-resource-policy.jpg) · [会话断网](screenshots/00.3-offline.jpg)

### 负向测试与离线对照

`scripts/prepare-web-policy-test.sh` 以发布包为模板生成临时副本，在里面换入固定 HTML 和 JS，然后使用正式权限重新签名。原生代码、响应头策略与四项 URL 清单相同。从项目根目录可执行：

```bash
scripts/bundle.sh
fixture="$(scripts/prepare-web-policy-test.sh)"
open -n -W --stderr "${fixture%/*}/policy.log" "$fixture"
```

进入 Web Demo，检查正对照图片的加载结果与三种图片失败结果，再点 Test external navigation。实际记录同时包含 `webview: created`、`webview: navigation denied` 和 `webview: released`。远程测试使用保留的 `.invalid` 域名，拒绝原因由 WebKit 策略事件确认。

W-05 和连续缩放使用临时验收构建。在生产配置创建非持久 `WKWebsiteDataStore` 后，测试夹具通过公开的 `proxyConfigurations` 给该 store 设置本机拒绝服务的 SOCKSv5 端点，显式设 `nw_proxy_config_set_failover_allowed(false)`。独立对照 WKWebView 复用该 store，访问保留的文档地址。代理只关闭连接，未转发任何数据。对照窗口收到 `NSURLErrorDomain -1009`。应用自己的入口、资源、CSP 和导航委托照常执行。测试对象及代理配置只存在于临时验收程序中。

```text
offline-control: denied NSURLErrorDomain -1009
layout-start: win 1120x760 child 232 0 888 679
layout-end: measured=60 mismatches=0 backingScale=2.0
```

夹具在主线程每 90 ms 调整一次测试窗口内容尺寸，从 1120 × 760 点到 850 × 580 点再返回。每次采样检查左边距、底边、右边与上方原生工具区预留高度，容差 1 点。单独在正式包中尝试拖拽窗口边缘时，桌面工具没有产生可测的连续尺寸变化；正式包另经系统缩放按钮验证。

### 生命周期观测

WindowServer 报告主显示器 1920 × 1080 逻辑点，对应 3840 × 2160 像素。签名进程进入 Web Demo 前 RSS 为 108000 KiB。使用 RunningBoard 的客户端 PID 关联三个 WebKit 进程，再以 `ps -p <PID列表> -o pid=,pcpu=,rss=,time=` 约每 0.5 秒采样一次，覆盖 50 次切页。CPU 是 `ps` 报告的采样值。

| 进程 | RSS 首次 / 峰值 / 末次（KiB） | CPU 采样峰值 |
| --- | --- | --- |
| OpenSoloStudio | 105200 / 113296 / 104736 | 13.0% |
| WebContent | 26544 / 37456 / 35264 | 2.6% |
| GPU | 14880 / 23840 / 19936 | 4.6% |
| Networking | 3152 / 5104 / 4736 | 0.1% |

该轮每个进程各有 120 个样本。宿主日志中创建和释放各一次。关闭最后窗口后，四个 PID 均已退出。最小化后 WindowServer 的 `onscreen` 由真变假，还原后恢复为真，再点 Reload 能重新加载。输入法操作期间出现 `error messaging the mach port for IMKCFRunLoopWakeUpReliable`，该次组字与上屏成功。早期失败的 WebKit 启动还记录过 AppKit 的负尺寸诊断，Host 随后改用已有父视图 bounds 作为初始 frame。

### 验收边界

- **NOT TESTED** 整台 Mac 物理断网。W-05 的故障注入只影响验收包的 WebKit 网络会话。整机复核可在已离线的 Mac 上启动签名包、进入 Web Demo、点 Add one、Reload 并输入文字。
- **NOT TESTED** VoiceOver 对 Web 控件的实际朗读及从原生工具栏纯键盘跨入页面的完整顺序。当前辅助功能快照可读原生控件，未列出网页内部节点。可在开启 VoiceOver 后按 Tab、Shift-Tab 与 VoiceOver 导航键复核。
- **NOT TESTED** 跨不同缩放比例显示器拖动、所有类型浮层的合成，以及长时间运行的内存回收。Page info 的隐藏与恢复方式只针对当前原生模态框。短时采样不足以判断长期泄漏或逐帧卡顿。

### 独立构建与交付包复核

从 Git 暂存区导出阶段 00.3 源码到临时目录，独立构建并签名。将签名包复制到含空格的 `Review copy/OpenSoloStudio.app`，从新位置冷启动。

| 命令或操作 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check`、`cargo check --workspace`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo build --workspace --release` | PASS，8 项单元测试通过。 |
| `scripts/bundle.sh`、`scripts/verify-sandbox.sh` | PASS，独立构建和工作区最终打包均通过签名、权限字典和容器读写校验。 |
| 移动包冷启动，点击 Add one，逐键输入拼音并上屏“你好”，连续切页 50 次 | PASS，返回 Web Demo 后计数仍为 1，输入内容保留。Reload 后计数归零，Page info 可正常打开和关闭。[签名包实测截图](screenshots/00.3-web-demo.jpg) |
| 关闭最后一个窗口，检查启动会话和日志 | PASS，会话退出码为 0。`webview: created` 和 `webview: released` 各出现一次。该轮也出现了上文记录的输入法系统日志。 |

用 `diff -rq` 比较工作区交付包与移动包，两个目录的文件内容一致。`shasum -a 256` 返回的签名可执行文件摘要均为 `1094b0dd6d556912a934808722a5ad275b7ae00d91845bc269d7c667a334398d`。

## Phase 00.4 · Hybrid UI 与 IPC（2026-12-12）

环境为 Apple Silicon、macOS 27.0.1（26A434）、macOS SDK 27.2、Rust/Cargo 1.100.1 和 Node.js 24.19.0。运行在默认的 gpui-pre 0.3.16 / Metal 后端。主屏幕为 1920 × 1080 逻辑点、3840 × 2160 物理像素。应用版本为 0.1.0，IPC 版本为 1。

### 工程检查

| 命令 | 结果 | 观测 |
| --- | --- | --- |
| `cargo fmt --all -- --check`、`cargo check --workspace` | PASS | 工作区与单独导出的阶段源码均通过。 |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS | 对全部 targets 检查通过。 |
| `cargo test --workspace` | PASS | 13 项通过。覆盖请求编解码、错误信封、UTF-8 字节上限、特殊字符回显、计数修改与溢出、相同待处理 ID 和并发上限，并包含既有阶段回归用例。 |
| `node --test scripts/tests/studio-sdk.test.cjs` | PASS | 5 项通过。直接加载交付的 SDK 和适配器，用替代时钟与消息通道验证乱序、ID 不匹配、重复与迟到响应、超时、并发上限、事件订阅、离页清理和重连。 |
| `cargo build --workspace --release`、`scripts/build.sh`、`scripts/bundle.sh` | PASS | 独立阶段源码和工作区均完成 release 构建，生成本地 ad-hoc 签名包。 |
| `scripts/verify-sandbox.sh` | PASS | 工作区最终包和独立阶段包均通过 `codesign --verify --strict`、完整 entitlement 字典和容器文件回读。签名包含 `app-sandbox`、`network.client` 两项，探针打印 `sandbox-probe: status=ok`。 |
| `scripts/dev.sh` | PASS | WindowServer 报告未沙箱开发进程的可见窗口为 1120 × 792 点。 |

### H-01 至 H-20

桌面交互使用签名应用。协议夹具由 `scripts/prepare-hybrid-test.sh` 从发布包复制并重新签名，只替换副本中的网页脚本。断网、执行前延迟、连续缩放和末轮自动操作使用单独构建的验收程序。下表注明各项观测的来源。

| ID | 结果 | 操作与观测 |
| --- | --- | --- |
| H-01 同窗混合布局 | PASS | 从 Sidebar 打开 Hybrid Demo，同窗显示原生 Toolbar、Rust 计数、IPC log 和网页。两侧均显示 Connected，网页显示 OpenSoloStudio 0.1.0、IPC 1。 |
| H-02 Web → Rust 请求 | PASS | 点击网页 Increment、输入“你好”并点 Send。宿主记录 `demo.increment` 和 `demo.echo` 的 ID、结果及耗时。 |
| H-03 Rust → Web 响应 | PASS | 网页 Native response 显示“你好”。真实 WebKit 夹具还核对了带引号、反斜杠、中文和 emoji 的逐字回显。 |
| H-04 Rust → Web 事件 | PASS | 原生 Increment 后网页显示 `demo.counter.changed` 和新值。改变有效主题后网页显示 `app.theme.changed`。 |
| H-05 双向状态 | PASS | 先后操作两侧 Increment，原生与网页均显示 2。原生 Reset 使两侧归零。末轮自动验收逐步读取 DOM 和 Rust 计数复核。 |
| H-06 主题同步 | PASS | 在原生主题菜单选择 Light，网页样式、Theme 和事件随之改变。从 Settings 切换主题再回 Hybrid，网页读取到新的有效主题。 |
| H-07 并发与乱序 | PASS | 真实 WebKit 同时返回三条 Echo。测试适配器把其中一条已收到的真实回复延后 150 ms 交给 SDK，三个 Promise 均收到自己的文本。 |
| H-08 超时和错误处理 | PASS | 夹具把真实回复延后 4.5 秒，SDK 在 4 秒返回 `TIMEOUT`，下一次 `app.getInfo` 成功。另一个签名夹具在握手中故意报错，原生显示 `IPC handshake failed. Reload the WebView to retry.`，原生计数仍能从 0 增至 1。 |
| H-09 非法调用 | PASS | 真实处理器拒绝无效 JSON、超过 16 KiB 的多字节文本、版本 2、未注册方法和多余参数。宿主诊断中可见 `INVALID_REQUEST`、`UNSUPPORTED_VERSION`、`METHOD_NOT_FOUND`、`INVALID_PARAMS`。 |
| H-10 来源与权限 | PASS | 可信主文档的 `app.getInfo` 成功。子 frame 即使携带当前令牌也收到 `PERMISSION_DENIED`。普通 Web Demo 报告无特权处理器。点击外部导航链接后页面留在原处，委托记录 `webview: navigation denied`。 |
| H-11 Reload 恢复 | PASS | 原生 Reload 释放并重建视图，网页重新握手并查询状态，计数恢复为 2。另在同一 WKWebView 中执行 `location.reload()`，新文档读取 Rust 状态，旧令牌被拒绝。 |
| H-12 离页清理 | PASS | 在页内重载时，等待中的 Promise 收到 `DISCONNECTED`。独立夹具把计数请求推迟 3 秒，其间切页再返回。执行前记录 `document active=false`，新页计数保持 0。 |
| H-13 原生浮层 | PASS | 打开 Theme 下拉菜单和 IPC log 对话框时网页暂时隐藏，选择或关闭后恢复。IPC log 的 tooltip 在原生区域可见。跨入网页区域的 tooltip 叠放仍待验证。 |
| H-14 Retina、裁剪与缩放 | PASS | 签名应用完成侧栏收展和窗口缩放。独立验收包在 2× 主屏进行了两轮各 60 次连续尺寸采样，两轮均为 `mismatches=0`。最小窗口的网页视口为 608 × 375 点，长 Echo 触发 DOM 滚动事件，`scrollY=628`，页脚可见。 |
| H-15 焦点与中文输入 | PASS | 点击网页输入框并逐键输入拼音，观察组字，按空格上屏“你好”，再通过 Send 取得 Rust 回显。随后原生工具区仍可操作。 |
| H-16 连续切页与释放 | PASS | 桌面交互连续切页 50 次。包含额外 Reload 和普通 Web Demo 在内的整轮运行中，日志 `webview: created` 与 `webview: released` 各 29 次。返回 Hybrid 后重新连接。 |
| H-17 离线运行 | PASS（WebKit 会话） / NOT TESTED（整机物理断网） | 独立签名验收包内，共用同一数据存储的 HTTPS 对照请求报 `NSURLErrorDomain -1009`，本地网页仍能握手、回显中文并在 Reload 后重连。 |
| H-18 发布打包与签名 | PASS | 最终包包含 Hybrid、SDK、普通 Web Demo 的本地资源。严格签名校验通过，交付二进制身份的复核见下文。 |
| H-19 签名沙箱 IPC | PASS | 沙箱容器探针成功。签名包的交互截图同时显示双向计数、Echo 和事件。相同权限的验收包复测了真实 WebKit 调用与拒绝路径。 |
| H-20 前置阶段回归 | PASS | 从 Native Demo 启动，切入普通 Web Demo，按钮把该页计数从 0 改为 1。Settings 切换主题后返回 Hybrid 正常。独立开发版和沙箱验收包关闭最后窗口后均以 0 退出。 |

[Hybrid 计数与中文回显](screenshots/00.4-hybrid.jpg) · [拼音组字](screenshots/00.4-ime.jpg) · [主题事件](screenshots/00.4-light.jpg) · [主题菜单](screenshots/00.4-menu.jpg) · [IPC log 对话框](screenshots/00.4-dialog.jpg) · [原生 tooltip](screenshots/00.4-tooltip.jpg)

[协议和权限对照](screenshots/00.4-policy.jpg) · [同视图文档重载](screenshots/00.4-document.jpg) · [普通视图权限对照](screenshots/00.4-ordinary.jpg) · [会话断网下的网页](screenshots/00.4-offline.jpg)

### 复测步骤与诊断

```bash
scripts/bundle.sh
scripts/verify-sandbox.sh
open -n -W dist/OpenSoloStudio.app
fixture="$(scripts/prepare-hybrid-test.sh)"
open -n -W --stderr "${fixture%/*}/hybrid.log" "$fixture"
```

在正式包中进入 Hybrid Demo，依次点击原生与网页 Increment，发送 Echo，再操作主题、Reload 和 Reset。在协议夹具中进入同一页可看到 11 项检查的逐项结果。点击 Test external navigation 和 Test document reload 后，核对旧令牌拒绝、待处理 Promise 取消和新文档读取状态三项结果。切到 Web Demo 查看对照文案。

末轮自动验收在独立的调试和签名 release 构建中驱动同一 Shell、Rust Host、WebKit 配置和 SDK，读取真实 DOM 和 Rust 状态。两个构建均观察到网页 Increment 为 1、原生 Increment 后为 2、Reload 后为 2、Reset 后为 0、普通网页计数为 1，以及带 emoji 的中文回显。协议夹具的 11 项初始检查、3 项重载检查与普通视图对照均通过。拒绝日志只包含接入阶段、可用的 ID、错误码和耗时。

会话断网夹具在非持久的 `WKWebsiteDataStore` 上设置一个拒绝连接的本地 SOCKSv5 端点并禁止直连回退。对照 WebView 复用该数据存储。连续缩放夹具检查网页的左、右、下边界及给原生工具区预留的高度，容差 1 点。延迟夹具在调度给 Rust 状态机之前等待。

```text
offline-control: denied NSURLErrorDomain -1009
layout-end: measured=60 mismatches=0 backingScale=2.0
fixture: dispatch resumed, document active=false
runtime-check PASS ordinary increment 1, no handler
runtime-check PASS scroll event, y=628 viewport=608x375
```

| 复核项 | 结果 | 记录 |
| --- | --- | --- |
| 构建最初的延迟验收夹具 | FAIL → PASS | 首次编译找不到 `gpui_kit::Timer`。改用已锁定 GPUI 的 `background_executor().timer(...)` 后，完成切页时的延迟请求验证。 |
| 多个临时工作区共用 Cargo 输出目录后的首次复打包 | FAIL → PASS | `dwarfdump --uuid` 和验收入口字符串检查发现一次打包取到了测试二进制。强制从工作区重编译 debug、release 并打包后，正式包的 Mach-O UUID 与创建末轮夹具前保留的发布二进制一致，均为 `DAA75323-50B3-3999-984F-67E3FEA6313E`。最终 debug、发布包、独立阶段包均未检出验收入口标记，最终包再次通过严格签名和容器探针。 |
| 末轮在标准开发包与发布包上重复桌面点击 | NOT TESTED | 两个窗口均由 WindowServer 报告为 1120 × 792 点且可见，桌面会话已锁定，驱动返回 `cgWindowNotFound`。桌面点击与截图来自此前的签名包运行，末轮程序化验证来自独立验收构建。 |

**NOT TESTED** 的扩展场景包括整机物理断网、跨不同缩放比例的显示器拖动、VoiceOver 实际朗读、纯键盘穿越原生与网页的完整顺序、跨网页边缘的 tooltip、长时间驻留的内存回收。当前页面切换数据只统计短时创建与释放次数。后续 GPU 对照场景见 [路线图](ROADMAP.md)。

## Phase 00.4 代码审查回归

2026-12-12，在 `15e54bc` 及工作区已有的 Tab 顺序、Settings 辅助功能改动上复测。环境为 Apple Silicon、macOS 27.0.1（26A434）、Rust/Cargo 1.100.1、Node.js 24.19.0。使用原有 `Cargo.lock`、GPUI 后端和两项沙箱权限。

### 工程与打包

| 命令或用例 | 结果 | 观测 |
| --- | --- | --- |
| `cargo fmt --all -- --check`、`cargo check --workspace`、`cargo clippy --workspace --all-targets -- -D warnings` | PASS | 全工作区格式、编译和严格 Clippy 检查通过。 |
| `cargo test --workspace` | PASS | 14 项通过。新增用例覆盖顶层位置数组、重复 ID，以及其他字段无效时保留唯一的转义 ID。修复前数组被解析为有效的 `demo.getState` 请求，测试报 `unwrap_err() on an Ok value`。 |
| `node --test scripts/tests/studio-sdk.test.cjs` | PASS | 10 项通过。修复前，无 ID 的 `INVALID_REQUEST` 被改成 `INVALID_RESPONSE`，缓存恢复缺少连接通知，离页时仍有 1 个握手计时器，底层通道关闭后 SDK 仍报告已连接。复测还检查了迟到的旧会话撤销不会断开新会话。 |
| `bash scripts/tests/bundle-workspace.sh`，两个同名同版本工作区按 A、B、A 构建 | FAIL → PASS | 旧脚本最后一次打包报 `FAIL: checkout A packaged another workspace's executable`。单独以相同顺序运行旧 `dev.sh` 和 `build.sh` 也得到 A、B、B。修复后三个入口都得到 A、B、A。两个检出、共享 target 和独立配置的共享 build 目录均包含空格。 |
| 同一脚本的 `build.sh --target-dir`、同检出并发打包、缺失 Web 资源 | PASS | 显式输出目录内的 release 二进制返回 A 标记。两个打包进程完成后签名校验成功。临时移走资源目录会使打包失败，上一次的完整签名包仍可使用。 |
| `cargo build --workspace --release`、`scripts/build.sh`、`scripts/bundle.sh` | PASS | 生成本地 ad-hoc 签名包。正式产物的身份和启动检查见下文。 |
| `xcrun dwarfdump --uuid`、`diff -rq apps/macos/resources/web dist/OpenSoloStudio.app/Contents/Resources/web` | PASS | 正式包、脚本的工作区专属产物和 `target/release/opensolo-studio` 的 Mach-O UUID 均为 `058A6713-0C27-3E67-9014-42D47BC849FD`。资源逐文件相同，正式包中未检出验收驱动标记。 |
| `scripts/verify-sandbox.sh` | PASS | `codesign --verify --strict` 和完整 entitlement 字典检查通过。正式包打印 `sandbox-probe: status=ok`，探针文件在应用容器内且回读内容正确。 |
| `scripts/dev.sh` 与 `dist/OpenSoloStudio.app/Contents/MacOS/opensolo-studio` | PASS | 两个正式入口分别启动。WindowServer 连续四次采样得到同一尺寸，均为可见的 1120 × 792 点窗口。请求正常退出，两个进程均以 0 结束。 |

共享目录的回归通过仓库脚本执行。直接运行 Cargo 并手动为多个检出指定相同的中间产物目录时，构建缓存仍由调用方配置。

### 真实 WKWebView 与 App Sandbox

独立验收构建使用本轮的应用源码、SDK、GPUI 和系统 WKWebView。临时驱动只在验收副本中触发操作、读取 DOM 与原生状态，单独的 release 验收包使用正式权限签名。日志和验收副本位于本机临时目录 `/private/tmp/oss-review-004.mPvKDd`。

| 操作 | 结果 | 观测 |
| --- | --- | --- |
| 在第二次 `didStartProvisionalNavigation` 中对该视图调用 `stopLoading()`，保留一个等待回复的 Echo | FAIL → PASS | 修复前 WebKit 返回 `NSURLErrorDomain -999` 后，原生状态仍为 `Loading`，旧页 `connected=true`，Promise 仍待处理。修复后原生显示 `Navigation cancelled. Reload to retry.`，仍存活的网页报告 `connected=false`，旧调用收到 `DISCONNECTED`。原生 Reload 后握手和读状态恢复。 |
| 第四次导航开始时立即从原生再次请求同一入口 | PASS | 前一次导航取消时 WebKit 报 `loading=true`，最后一个导航完成后，原生和网页均已连接，`demo.getState` 成功。单独取消且没有后继加载时，WebKit 报 `loading=false`。开发与签名验收包均验证了这两种顺序。 |
| 签名副本的 `connect()` 正常返回但没有发送就绪消息 | PASS | 原生显示 `IPC handshake failed. Reload the WebView to retry.`，原生计数还能从 0 增至 1。 |
| 打开 IPC log，再通过网页 SDK 发出一条空方法名请求 | PASS | SDK 收到 `INVALID_REQUEST`。同一条 admission 记录进入原生摘要和仍打开的对话框。观察的是 GPUI 渲染时提供给标签的内容。 |
| 开发与签名验收包运行 Hybrid Demo | PASS | 真实 DOM 和 Rust 状态均验证了网页 Increment 至 1、原生 Increment 至 2、Reload 后仍为 2、Reset 归零、中文及 emoji 回显、主题同步和普通 Web Demo 无特权处理器。签名验收包在同一进程先执行容器探针，再运行 IPC。 |
| `scripts/prepare-hybrid-test.sh` 对签名验收包制作协议夹具，运行 `--fixture-policy` | PASS | 11 项初始协议检查和 3 项重载检查全部通过，包括真实 WebKit 乱序回复、超时后继续调用、来源隔离、旧令牌拒绝和新文档读取状态。普通 Web Demo 的无处理器对照也通过。 |
| WebKit 后退缓存恢复 `pagehide.persisted=true` | NOT TESTED（真实页面缓存） | 在正式导航策略下连续访问同一固定入口，`history.length=1`，`canGoBack=false`，未触发缓存恢复。SDK 替代通道测试中，旧调用清理、原订阅恢复和新会话事件投递均为 PASS。 |

对验收构建可分别运行 `--review-nav`、`--review-log` 和 `--review-history`。临时 release 夹具第一次使用复制的缓存时，二进制标记检查为 **FAIL**。在夹具目录执行 `cargo clean -p opensolo-studio --release` 因 `missing or invalid CACHEDIR.TAG` 中止。使用独立目录和 `cargo rustc --release … -- --cfg review_runtime_fixture` 重新编译应用目标后，标记检查为 **PASS**，上述签名夹具使用该次产物。

本轮桌面驱动报告 `AX trusted=false`。正式包的启动验证使用 WindowServer，交互验证使用签名验收包内的真实 GPUI/WKWebView。正式包手工点击、中文输入法组字和 VoiceOver 朗读本轮为 **NOT TESTED**。

```text
runtime-check PASS surviving document connected=false old promise=DISCONNECTED
runtime-check PASS native after replacement: Connected
runtime-check PASS superseding navigation connected
runtime-check PASS admission INVALID_REQUEST
runtime-check PASS reconnect restored 2
```

### 本轮改动路径

| 内容 | 路径 |
| --- | --- |
| 构建、打包及回归 | `scripts/cargo-dirs.sh`、`scripts/dev.sh`、`scripts/build.sh`、`scripts/bundle.sh`、`scripts/tests/bundle-workspace.sh` |
| Rust 协议和测试 | `apps/macos/src/ipc/protocol.rs`、`apps/macos/src/ipc/mod.rs` |
| 导航和 IPC 会话 | `apps/macos/src/platform/webview/mod.rs`、`apps/macos/src/platform/webview/delegate.rs`、`apps/macos/src/platform/webview/bridge.rs` |
| Web SDK 和测试 | `apps/macos/resources/web/sdk/studio.js`、`apps/macos/resources/web/sdk/transports/wkwebview.js`、`scripts/tests/studio-sdk.test.cjs` |
| 原生诊断 | `apps/macos/src/views/hybrid_demo.rs` |
| 文档 | `AGENTS.md`、`README.md`、`docs/ARCHITECTURE.md`、`docs/IPC_PROTOCOL.md`、`docs/ROADMAP.md`、`docs/TEST_REPORT.md` |

工作区原有的原生控件 Tab 顺序和主题按钮辅助功能改动见 `apps/macos/src/views/native_demo.rs` 与 `apps/macos/src/views/settings.rs`。本轮保留了这两处改动。
