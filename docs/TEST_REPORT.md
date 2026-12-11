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
