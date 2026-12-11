use gpui_kit::component::label::Label;
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;

use crate::theme::ShellMetrics;

pub fn web_demo(metrics: ShellMetrics) -> impl IntoElement {
    placeholder(
        metrics,
        "Web Demo",
        "This page is reserved for the next phase. WKWebView is not connected.",
    )
}

pub(crate) fn placeholder(
    metrics: ShellMetrics,
    title: &'static str,
    body: &'static str,
) -> impl IntoElement {
    v_flex()
        .size_full()
        .gap(metrics.gap)
        .p(metrics.padding)
        .child(Label::new(title))
        .child(Label::new(body).text_color(metrics.muted_foreground))
}
