use gpui_kit::component::{label::Label, v_flex};
use gpui_kit::prelude::*;

use crate::theme::ShellMetrics;

pub fn hybrid_demo(metrics: ShellMetrics) -> impl IntoElement {
    v_flex()
        .size_full()
        .gap(metrics.gap)
        .p(metrics.padding)
        .child(Label::new("Hybrid Demo"))
        .child(
            Label::new("Reserved for a later native and web layout.")
                .text_color(metrics.muted_foreground),
        )
}
