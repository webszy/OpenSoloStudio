//! OpenSoloStudio macOS shell.
//!
//! This binary is the native host for Phase 00.1. It opens one system window,
//! follows the system appearance, and can probe read/write inside the
//! application home directory. Business features stay out of this stage.

use std::path::{Path, PathBuf};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::label::Label;
use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, ClickEvent, QuitMode, SharedString, Subscription, TitlebarOptions, Window,
    WindowAppearance, WindowBounds, WindowOptions, application, assets, init, open_window, px,
    size,
};

const PRODUCT_NAME: &str = "OpenSoloStudio";
const PHASE_LABEL: &str = "Phase 00.1: project initialization";
const PROBE_ENV: &str = "OPENSOLOSTUDIO_SANDBOX_PROBE";
const PROBE_TOKEN: &str = "opensolo-studio sandbox probe ok";

fn main() {
    match probe_mode() {
        Ok(ProbeMode::Off) => {}
        Ok(mode) => {
            if let Err(error) = run_sandbox_probe() {
                eprintln!("sandbox-probe: status=fail error={error}");
                std::process::exit(1);
            }
            if matches!(mode, ProbeMode::Only) {
                std::process::exit(0);
            }
        }
        Err(error) => {
            eprintln!("sandbox-probe: status=fail error={error}");
            std::process::exit(1);
        }
    }

    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);
            let options = window_options(cx);
            eprintln!("opensolo-studio: opening window");
            open_window(options, cx, |window, cx| {
                window.set_window_title(PRODUCT_NAME);
                cx.new(|cx| FoundationView::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}

enum ProbeMode {
    Off,
    WithUi,
    Only,
}

fn probe_mode() -> Result<ProbeMode, String> {
    match std::env::var(PROBE_ENV) {
        Err(std::env::VarError::NotPresent) => Ok(ProbeMode::Off),
        Err(std::env::VarError::NotUnicode(_)) => Err(format!("{PROBE_ENV} is not unicode")),
        Ok(value) if value == "1" => Ok(ProbeMode::WithUi),
        Ok(value) if value == "only" => Ok(ProbeMode::Only),
        Ok(value) => Err(format!("unsupported {PROBE_ENV}={value}")),
    }
}

/// File used to prove the process can write and read inside its home directory.
/// Inside App Sandbox, `NSHomeDirectory` is the container Data directory.
fn probe_file(home: &Path) -> PathBuf {
    home.join("Library")
        .join("Application Support")
        .join(PRODUCT_NAME)
        .join("sandbox-probe.txt")
}

fn run_sandbox_probe() -> Result<(), String> {
    let home = application_home().ok_or_else(|| "NSHomeDirectory returned no path".to_string())?;
    let path = probe_file(&home);
    let directory = path
        .parent()
        .ok_or_else(|| format!("probe path has no parent: {}", path.display()))?;
    std::fs::create_dir_all(directory)
        .map_err(|error| format!("create {}: {error}", directory.display()))?;
    std::fs::write(&path, PROBE_TOKEN)
        .map_err(|error| format!("write {}: {error}", path.display()))?;
    let read_back = std::fs::read_to_string(&path)
        .map_err(|error| format!("read {}: {error}", path.display()))?;
    if read_back != PROBE_TOKEN {
        return Err(format!("read mismatch at {}", path.display()));
    }
    println!("sandbox-probe: status=ok");
    println!("sandbox-probe: home={}", home.display());
    println!("sandbox-probe: file={}", path.display());
    Ok(())
}

fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(720.), px(480.)), cx)),
        titlebar: Some(TitlebarOptions {
            title: Some(SharedString::from(PRODUCT_NAME)),
            // Keep the system title bar. A transparent title bar would make
            // the application draw and drag its own chrome.
            appears_transparent: false,
            traffic_light_position: None,
        }),
        is_resizable: true,
        window_min_size: Some(size(px(480.), px(320.))),
        ..Default::default()
    }
}

struct FoundationView {
    system_appearance: &'static str,
    button_clicks: u32,
    _system_appearance: Subscription,
}

impl FoundationView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        apply_system_theme(window, cx);
        let subscription = cx.observe_window_appearance(window, |this, window, cx| {
            apply_system_theme(window, cx);
            this.system_appearance = appearance_name(window.appearance());
            cx.notify();
        });
        Self {
            system_appearance: appearance_name(window.appearance()),
            button_clicks: 0,
            _system_appearance: subscription,
        }
    }
}

fn apply_system_theme(window: &mut Window, cx: &mut App) {
    // Do not call `set_window_appearance`. An override stops native chrome
    // from tracking the system. `sync_system_appearance` only updates Kit.
    Theme::sync_system_appearance(Some(window), cx);
}

fn appearance_name(appearance: WindowAppearance) -> &'static str {
    match ThemeMode::from(appearance) {
        ThemeMode::Light => "Light",
        ThemeMode::Dark => "Dark",
    }
}

impl Render for FoundationView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme_mode = cx.theme().mode.name();
        let clicks = self.button_clicks;
        let system_appearance = self.system_appearance;
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(Label::new(PRODUCT_NAME))
            .child(Label::new(PHASE_LABEL))
            .child(Label::new(format!(
                "System appearance: {system_appearance}"
            )))
            .child(Label::new(format!("GPUI Kit theme: {theme_mode}")))
            .child(
                Button::new("stack-check")
                    .primary()
                    .label("GPUI Kit button")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.button_clicks = this.button_clicks.saturating_add(1);
                        cx.notify();
                    })),
            )
            .child(Label::new(format!("Button events: {clicks}")))
    }
}

/// `NSHomeDirectory()` as an owned path.
///
/// Sandboxed apps receive the container Data directory. Unsandboxed apps
/// receive the user home directory. Callers must not replace this with a
/// hardcoded user or container path.
fn application_home() -> Option<PathBuf> {
    use std::ffi::{CStr, c_char, c_void};

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringGetCStringPtr(string: *mut c_void, encoding: u32) -> *const c_char;
        fn CFStringGetCString(
            string: *mut c_void,
            buffer: *mut c_char,
            buffer_size: isize,
            encoding: u32,
        ) -> u8;
    }

    #[link(name = "Foundation", kind = "framework")]
    unsafe extern "C" {
        fn NSHomeDirectory() -> *mut c_void;
    }

    #[link(name = "objc", kind = "dylib")]
    unsafe extern "C" {
        fn objc_autoreleasePoolPush() -> *mut c_void;
        fn objc_autoreleasePoolPop(pool: *mut c_void);
    }

    const UTF8: u32 = 0x0800_0100;

    // SAFETY: `NSHomeDirectory` returns an autoreleased `NSString`. `NSString`
    // is toll-free bridged to `CFString`. The bytes are copied into an owned
    // `String` before the pool is popped, so the returned path does not borrow
    // the temporary object.
    unsafe {
        let pool = objc_autoreleasePoolPush();
        let home = NSHomeDirectory();
        let path = if home.is_null() {
            None
        } else {
            copy_cfstring(home, UTF8)
        };
        objc_autoreleasePoolPop(pool);
        return path;
    }

    unsafe fn copy_cfstring(string: *mut c_void, encoding: u32) -> Option<PathBuf> {
        unsafe {
            let direct = CFStringGetCStringPtr(string, encoding);
            if !direct.is_null() {
                return cstr_path(direct);
            }
            let mut buffer = [0u8; 4096];
            let buffer_size = isize::try_from(buffer.len()).ok()?;
            let ok = CFStringGetCString(string, buffer.as_mut_ptr().cast(), buffer_size, encoding);
            if ok == 0 {
                return None;
            }
            cstr_path(buffer.as_ptr().cast())
        }
    }

    unsafe fn cstr_path(ptr: *const c_char) -> Option<PathBuf> {
        unsafe {
            let text = CStr::from_ptr(ptr).to_str().ok()?;
            if text.is_empty() {
                None
            } else {
                Some(PathBuf::from(text))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_label_identifies_this_stage() {
        assert_eq!(PRODUCT_NAME, "OpenSoloStudio");
        assert!(PHASE_LABEL.contains("00.1"));
    }

    #[test]
    fn system_appearance_maps_onto_kit_theme_mode() {
        assert_eq!(ThemeMode::from(WindowAppearance::Light), ThemeMode::Light);
        assert_eq!(
            ThemeMode::from(WindowAppearance::VibrantLight),
            ThemeMode::Light
        );
        assert_eq!(ThemeMode::from(WindowAppearance::Dark), ThemeMode::Dark);
        assert_eq!(
            ThemeMode::from(WindowAppearance::VibrantDark),
            ThemeMode::Dark
        );
        assert_eq!(appearance_name(WindowAppearance::Light), "Light");
        assert_eq!(appearance_name(WindowAppearance::Dark), "Dark");
    }

    #[test]
    fn probe_file_stays_under_the_given_home() {
        let home = Path::new("/container/Data");
        let path = probe_file(home);
        assert!(path.starts_with(home));
        assert!(path.ends_with("sandbox-probe.txt"));
        assert!(!path.to_string_lossy().contains("/Users/"));
    }

    #[test]
    fn application_home_comes_from_the_system() {
        let home = application_home().expect("NSHomeDirectory");
        assert!(home.is_absolute());
        assert!(!home.as_os_str().is_empty());
    }
}
