use gpui_kit::component::label::Label;
use gpui_kit::component::sidebar::SidebarToggleButton;
use gpui_kit::component::toolbar::Toolbar;
use gpui_kit::prelude::*;
use gpui_kit::{App, ClickEvent, Window, div};

use crate::navigation::Page;
use crate::theme::ShellMetrics;

pub fn toolbar(
    page: Page,
    collapsed: bool,
    metrics: ShellMetrics,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let toggle_label = if collapsed {
        "Expand sidebar"
    } else {
        "Collapse sidebar"
    };

    div()
        .w_full()
        .flex_shrink_0()
        .border_b_1()
        .border_color(metrics.border)
        .px(metrics.gap)
        .child(
            Toolbar::new("main-toolbar")
                .w_full()
                .content(
                    // The toggle is a Kit button with its own size. Toolbar::child
                    // only accepts Sizable controls, which this type is not.
                    SidebarToggleButton::new()
                        .collapsed(collapsed)
                        .accessibility_label(toggle_label)
                        .on_click(on_toggle),
                )
                .content(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .child(Label::new(page.title())),
                )
                .content(Label::new(crate::app::PHASE_LABEL).text_color(metrics.muted_foreground)),
        )
}
