//! Application startup. The shell owns the window after this returns.

use gpui_kit::component::init;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, QuitMode, SharedString, TitlebarOptions, WindowBounds, WindowOptions, application, assets,
    open_window, px, size,
};

use crate::PRODUCT_NAME;
use crate::shell::{AppShell, SIDEBAR_WIDTH};

pub const PHASE_LABEL: &str = "Phase 00.2: native UI foundation";

const WINDOW_MIN_WIDTH: f32 = 840.;
const WINDOW_MIN_HEIGHT: f32 = 560.;
const _: () = assert!(WINDOW_MIN_WIDTH > SIDEBAR_WIDTH);

pub fn run() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);
            let options = window_options(cx);
            eprintln!("opensolo-studio: opening window");
            open_window(options, cx, |window, cx| {
                window.set_window_title(PRODUCT_NAME);
                cx.new(|cx| AppShell::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}

fn window_options(cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(1120.), px(760.)), cx)),
        titlebar: Some(TitlebarOptions {
            title: Some(SharedString::from(PRODUCT_NAME)),
            appears_transparent: false,
            traffic_light_position: None,
        }),
        is_resizable: true,
        window_min_size: Some(size(px(WINDOW_MIN_WIDTH), px(WINDOW_MIN_HEIGHT))),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_label_identifies_this_stage() {
        assert!(PHASE_LABEL.contains("00.2"));
    }
}
