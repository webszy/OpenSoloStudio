use gpui_kit::prelude::*;

use crate::theme::ShellMetrics;

use super::web_demo::placeholder;

pub fn hybrid_demo(metrics: ShellMetrics) -> impl IntoElement {
    placeholder(
        metrics,
        "Hybrid Demo",
        "This page is reserved for a later native and web layout. There is no WebView and no IPC.",
    )
}
