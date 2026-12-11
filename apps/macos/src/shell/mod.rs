mod sidebar;
mod toolbar;

use std::rc::Rc;

use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ClickEvent, Entity, FocusHandle, Subscription, Window, div};

use crate::navigation::Page;
use crate::theme::{self, ShellMetrics, ThemeChoice, ThemePreference};
use crate::views::{self, HybridDemo, NativeDemo, WebDemo};

pub(crate) const SIDEBAR_WIDTH: f32 = sidebar::WIDTH;

pub(crate) type PageSelect = Rc<dyn Fn(Page, &mut Window, &mut App)>;

pub struct AppShell {
    page: Page,
    sidebar_collapsed: bool,
    theme: ThemePreference,
    system_appearance: &'static str,
    content_focus: FocusHandle,
    native_demo: Entity<NativeDemo>,
    web_demo: Option<Entity<WebDemo>>,
    hybrid: Option<Entity<HybridDemo>>,
    _system_appearance: Subscription,
}

impl AppShell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        theme::apply(ThemePreference::System, window, cx);
        let system_appearance = theme::appearance_name(window.appearance());
        let subscription = cx.observe_window_appearance(window, |this, window, cx| {
            this.system_appearance = theme::appearance_name(window.appearance());
            if this.theme == ThemePreference::System {
                theme::apply(ThemePreference::System, window, cx);
                this.sync_hybrid_theme(cx);
            }
            cx.notify();
        });
        let native_demo = cx.new(|cx| NativeDemo::new(window, cx));
        Self {
            page: Page::NativeDemo,
            sidebar_collapsed: false,
            theme: ThemePreference::System,
            system_appearance,
            content_focus: cx.focus_handle(),
            native_demo,
            web_demo: None,
            hybrid: None,
            _system_appearance: subscription,
        }
    }

    fn select_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        if self.page == page {
            return;
        }
        if self.page == Page::WebDemo
            && let Some(web) = &self.web_demo
        {
            web.read(cx).hide();
        }
        if self.page == Page::HybridDemo
            && let Some(hybrid) = &self.hybrid
        {
            hybrid.update(cx, |page, _| page.leave());
        }
        if page == Page::WebDemo {
            self.web_demo
                .get_or_insert_with(|| cx.new(|cx| WebDemo::new(window, cx)));
        }
        if page == Page::HybridDemo {
            let choose = Self::theme_choice(cx);
            let dark = cx.theme().mode.is_dark();
            self.hybrid
                .get_or_insert_with(|| cx.new(|_| HybridDemo::new(dark, choose)))
                .update(cx, |page, cx| page.open(window, cx));
        }
        self.page = page;
        // Move focus off the page that is about to unmount.
        self.content_focus.focus(window, cx);
        cx.notify();
    }

    fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        cx.notify();
    }

    fn set_theme(
        &mut self,
        preference: ThemePreference,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.theme = preference;
        theme::apply(preference, window, cx);
        self.sync_hybrid_theme(cx);
        cx.notify();
    }

    fn sync_hybrid_theme(&self, cx: &mut App) {
        let dark = cx.theme().mode.is_dark();
        if let Some(page) = &self.hybrid {
            page.update(cx, |page, cx| page.sync_theme(dark, cx));
        }
    }

    fn theme_choice(cx: &Context<Self>) -> ThemeChoice {
        let shell = cx.weak_entity();
        Rc::new(move |preference, window, cx| {
            shell
                .update(cx, |this, cx| this.set_theme(preference, window, cx))
                .ok();
        })
    }

    fn content(&self, metrics: ShellMetrics, on_theme: ThemeChoice, cx: &App) -> AnyElement {
        match self.page {
            Page::NativeDemo => self.native_demo.clone().into_any_element(),
            Page::WebDemo => self
                .web_demo
                .as_ref()
                .expect("Web Demo mounted")
                .clone()
                .into_any_element(),
            Page::HybridDemo => self
                .hybrid
                .as_ref()
                .expect("Hybrid Demo mounted")
                .clone()
                .into_any_element(),
            Page::Settings => views::settings(
                self.theme,
                self.system_appearance,
                cx.theme().mode.name(),
                metrics,
                on_theme,
            )
            .into_any_element(),
        }
    }
}

impl Render for AppShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = ShellMetrics::current(cx);
        let page = self.page;
        let collapsed = self.sidebar_collapsed;
        let shell = cx.entity().downgrade();
        let on_select: PageSelect = Rc::new(move |page, window, cx| {
            shell
                .update(cx, |this, cx| this.select_page(page, window, cx))
                .ok();
        });
        let shell = cx.entity().downgrade();
        let on_toggle = move |_: &ClickEvent, _window: &mut Window, cx: &mut App| {
            shell.update(cx, |this, cx| this.toggle_sidebar(cx)).ok();
        };
        let on_theme = Self::theme_choice(cx);

        h_flex()
            .size_full()
            .bg(metrics.background)
            .text_color(metrics.foreground)
            .child(sidebar::sidebar(collapsed, page, on_select))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .min_h_0()
                    .child(toolbar::toolbar(page, collapsed, metrics, on_toggle))
                    .child(
                        div()
                            .id("shell-content")
                            .track_focus(&self.content_focus)
                            .flex_1()
                            .min_h_0()
                            .min_w_0()
                            .overflow_hidden()
                            .child(self.content(metrics, on_theme, cx)),
                    ),
            )
    }
}
