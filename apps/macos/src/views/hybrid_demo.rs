use std::{cell::Cell, rc::Rc};

use gpui_kit::component::{
    ActiveTheme as _, WindowExt as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    label::Label,
    menu::{DropdownMenu as _, PopupMenuItem},
    scroll::ScrollableElement as _,
    v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{Window, canvas, div, px};

use crate::ipc::{DemoHost, DiagnosticLog, Event, Outcome};
use crate::platform::{HybridChannel, LoadState, Pending, Resource, WebViewHost};
use crate::theme::{ShellMetrics, ThemeChoice, ThemePreference};

const ASSETS: &[Resource] = &[
    web_asset!("hybrid-demo/index.html", "text/html; charset=utf-8"),
    web_asset!("hybrid-demo/styles.css", "text/css; charset=utf-8"),
    web_asset!("hybrid-demo/main.js", "text/javascript; charset=utf-8"),
    web_asset!("sdk/studio.js", "text/javascript; charset=utf-8"),
    web_asset!(
        "sdk/transports/wkwebview.js",
        "text/javascript; charset=utf-8"
    ),
];

enum Delivery {
    Load(LoadState),
    Request(Pending),
    LogChanged,
}

pub struct HybridDemo {
    model: DemoHost,
    web: Option<WebViewHost>,
    generation: u64,
    state: LoadState,
    menu_open: bool,
    logs: DiagnosticLog,
    choose_theme: ThemeChoice,
}

impl HybridDemo {
    pub fn new(dark: bool, choose_theme: ThemeChoice) -> Self {
        Self {
            model: DemoHost::new(dark),
            web: None,
            generation: 0,
            state: LoadState::Loading,
            menu_open: false,
            logs: DiagnosticLog::default(),
            choose_theme,
        }
    }

    pub fn leave(&mut self) {
        self.generation += 1;
        self.menu_open = false;
        if let Some(web) = self.web.take() {
            web.hide();
            drop(web);
            self.logs.record("Disconnected · WebView released".into());
        }
    }

    pub fn open(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.leave();
        self.state = LoadState::Loading;
        let generation = self.generation;
        let weak = cx.weak_entity();
        let app = cx.to_async();
        let foreground = cx.foreground_executor().clone();
        let refresh_pending = Rc::new(Cell::new(false));
        let refreshed = refresh_pending.clone();
        let deliver = Rc::new(move |message| {
            let weak = weak.clone();
            let mut app = app.clone();
            let refreshed = refreshed.clone();
            foreground
                .spawn(async move {
                    let _ = weak.update(&mut app, |page, cx| {
                        if page.generation != generation {
                            return;
                        }
                        match message {
                            Delivery::Load(state) => {
                                page.state = state;
                                page.logs.record(page.status().to_owned());
                            }
                            Delivery::Request(call) if call.active() => page.request(call),
                            Delivery::Request(_) => return,
                            Delivery::LogChanged => refreshed.set(false),
                        }
                        cx.notify();
                    });
                })
                .detach();
        });
        let load = deliver.clone();
        let refresh = deliver.clone();
        let logs = self.logs.clone();
        match WebViewHost::hybrid(
            window,
            ASSETS,
            move |state| load(Delivery::Load(state)),
            HybridChannel {
                request: Box::new(move |call| deliver(Delivery::Request(call))),
                rejected: Box::new(move |line| {
                    logs.record(line);
                    if !refresh_pending.replace(true) {
                        refresh(Delivery::LogChanged);
                    }
                }),
            },
        )
        .and_then(|web| {
            web.reload()?;
            Ok(web)
        }) {
            Ok(web) => {
                self.web = Some(web);
                self.logs.record("WebView created".into());
            }
            Err(reason) => {
                self.logs.record(reason.clone());
                self.state = LoadState::Failed(reason);
            }
        }
        cx.notify();
    }

    fn status(&self) -> &str {
        match &self.state {
            LoadState::Loading => "Loading",
            LoadState::Ready => "Connecting",
            LoadState::Connected => "Connected",
            LoadState::Failed(message) => message,
        }
    }

    fn open_log(&self, window: &mut Window, cx: &mut Context<Self>) {
        let page = cx.entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let rows = page.read(cx).logs.recent();
            dialog.title("IPC log").child(
                v_flex()
                    .id("ipc-log-rows")
                    .max_h(px(360.))
                    .overflow_scrollbar()
                    .children(rows.into_iter().enumerate().map(|(i, line)| {
                        div().id(("ipc-row", i)).child(Label::new(line).text_sm())
                    })),
            )
        });
    }

    fn request(&mut self, call: Pending) {
        let (response, event) = self.model.dispatch(&call.request);
        let mut method = call.request.method.as_str();
        let status = match &response.outcome {
            Outcome::Success { .. } => "OK",
            Outcome::Failure { error } => {
                if error.code == crate::ipc::Code::MethodNotFound {
                    method = "unregistered";
                }
                error.code.as_str()
            }
        };
        self.logs.record(format!(
            "Web → Rust → Web · {method} · {} · {status} · {} µs",
            call.request.id,
            call.received.elapsed().as_micros()
        ));
        call.respond(&response);
        if let Some(event) = event {
            self.push(event);
        }
    }

    fn push(&mut self, event: Event) {
        if self.web.as_ref().is_some_and(|view| view.send(&event)) {
            self.logs.record(format!("Rust → Web · {}", event.event));
        }
    }

    pub fn sync_theme(&mut self, dark: bool, cx: &mut Context<Self>) {
        if let Some(event) = self.model.set_theme(dark) {
            self.push(event);
            cx.notify();
        }
    }
}

impl Render for HybridDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = ShellMetrics::current(cx);
        let dark = cx.theme().mode.is_dark();
        let choose = self.choose_theme.clone();
        let entity = cx.entity();
        let menu = Button::new("hybrid-theme")
            .label(if dark {
                "Theme · Dark"
            } else {
                "Theme · Light"
            })
            .dropdown_menu(move |mut menu, _, _| {
                for preference in ThemePreference::ALL {
                    let choose = choose.clone();
                    menu = menu.item(
                        PopupMenuItem::new(preference.label())
                            .on_click(move |_, window, cx| choose(preference, window, cx)),
                    );
                }
                menu
            })
            .on_open_change(cx.listener(|this, open, _, cx| {
                this.menu_open = *open;
                cx.notify();
            }));
        let log_button = Button::new("hybrid-log")
            .label("IPC log")
            .tooltip("Show the last 32 entries")
            .on_click(cx.listener(|this, _, window, cx| this.open_log(window, cx)));
        let controls = h_flex()
            .flex_wrap()
            .gap(metrics.gap)
            .child(Label::new(format!("Rust counter   {}", self.model.counter())).text_lg())
            .child(
                Button::new("host-increment")
                    .label("Increment")
                    .primary()
                    .on_click(cx.listener(|this, _, _, cx| {
                        match this.model.increment() {
                            Ok(event) => this.push(event),
                            Err(code) => this.logs.record(code.message().into()),
                        }
                        cx.notify();
                    })),
            )
            .child(
                Button::new("host-reset")
                    .label("Reset")
                    .on_click(cx.listener(|this, _, _, cx| {
                        let event = this.model.reset();
                        this.push(event);
                        cx.notify();
                    })),
            )
            .child(menu)
            .child(
                Button::new("hybrid-reload")
                    .label("Reload WebView")
                    .on_click(cx.listener(|this, _, window, cx| this.open(window, cx))),
            )
            .child(log_button);
        let latest = self.logs.latest();
        let header = v_flex()
            .flex_shrink_0()
            .gap(metrics.gap)
            .p(metrics.padding)
            .child(
                h_flex()
                    .justify_between()
                    .child(Label::new("Native host").text_lg())
                    .child(
                        Label::new(self.status().to_owned()).text_color(metrics.muted_foreground),
                    ),
            )
            .child(controls)
            .child(
                div().overflow_hidden().child(
                    Label::new(latest)
                        .text_sm()
                        .text_color(metrics.muted_foreground),
                ),
            );
        let content = canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let dialog = window.has_active_dialog(cx);
                entity.update(cx, |page, _| {
                    if let Some(web) = &mut page.web {
                        if dialog || page.menu_open || matches!(page.state, LoadState::Failed(_)) {
                            web.hide();
                        } else {
                            web.layout(bounds, dark);
                        }
                    }
                });
            },
        )
        .w_full()
        .flex_1()
        .min_h_0();
        v_flex().size_full().child(header).child(content)
    }
}
