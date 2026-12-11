use gpui_kit::component::{
    ActiveTheme as _, WindowExt as _, button::Button, h_flex, label::Label, v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{Window, canvas};

use crate::platform::{LoadState, Resource, WebViewHost};
use crate::theme::ShellMetrics;

macro_rules! asset {
    ($file:literal, $mime:literal) => {
        Resource {
            path: concat!("web/demo/", $file),
            mime: $mime,
            embedded: include_bytes!(concat!("../../resources/web/demo/", $file)),
        }
    };
}

const ENTRY: &str = "web/demo/index.html";
const ASSETS: &[Resource] = &[
    asset!("index.html", "text/html; charset=utf-8"),
    asset!("styles.css", "text/css; charset=utf-8"),
    asset!("main.js", "text/javascript; charset=utf-8"),
    asset!("assets/workspace.svg", "image/svg+xml"),
];

pub struct WebDemo {
    host: Option<WebViewHost>,
    state: LoadState,
}

impl WebDemo {
    pub fn new(window: &Window, cx: &mut Context<Self>) -> Self {
        let mut page = Self {
            host: None,
            state: LoadState::Loading,
        };
        page.reload(window, cx);
        page
    }

    pub fn hide(&self) {
        if let Some(host) = &self.host {
            host.hide();
        }
    }

    fn reload(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.state = match self.load(window, cx) {
            Ok(()) => LoadState::Loading,
            Err(error) => LoadState::Failed(error),
        };
        cx.notify();
    }

    fn load(&mut self, window: &Window, cx: &Context<Self>) -> Result<(), String> {
        if let Some(host) = &self.host {
            return host.reload();
        }
        let weak = cx.weak_entity();
        let app = cx.to_async();
        let foreground = cx.foreground_executor().clone();
        let host = WebViewHost::new(window, ENTRY, ASSETS, move |state| {
            // WebKit can call back while GPUI holds a mutable borrow.
            // Return to GPUI on the next turn, if the page is still alive.
            let weak = weak.clone();
            let mut app = app.clone();
            foreground
                .spawn(async move {
                    let _ = weak.update(&mut app, |page, cx| {
                        page.state = state;
                        cx.notify();
                    });
                })
                .detach();
        })?;
        self.host.insert(host).reload()
    }
}

impl Render for WebDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = ShellMetrics::current(cx);
        let dark = cx.theme().mode.is_dark();
        let entity = cx.entity();
        let status = match &self.state {
            LoadState::Loading => "Loading local page…".to_string(),
            LoadState::Ready => "Local page loaded".to_string(),
            LoadState::Failed(reason) => reason.clone(),
        };
        let reload = Button::new("web-reload")
            .label("Reload")
            .on_click(cx.listener(|page, _, window, cx| page.reload(window, cx)));
        let info = Button::new("web-info").label("Page info").on_click(|_, window, cx| {
            window.open_dialog(cx, |dialog, _, _| {
                dialog.title("Local Web Demo").child(Label::new(
                    "The page loads HTML, CSS, JavaScript and an image packaged with OpenSoloStudio. Reload resets the page.",
                ))
            });
        });
        let controls = h_flex()
            .w_full()
            .flex_shrink_0()
            .gap(metrics.gap)
            .p(metrics.gap)
            .child(Label::new(status).text_color(metrics.muted_foreground))
            .child(reload)
            .child(info);
        let content = canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let modal = window.has_active_dialog(cx);
                entity.update(cx, |page, _| {
                    if let Some(host) = &mut page.host {
                        if modal || matches!(page.state, LoadState::Failed(_)) {
                            host.hide();
                        } else {
                            host.layout(bounds, dark);
                        }
                    }
                });
            },
        )
        .w_full()
        .flex_1()
        .min_h_0();
        v_flex().size_full().child(controls).child(content)
    }
}
