use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::label::Label;
use gpui_kit::component::{Selectable as _, h_flex, v_flex};
use gpui_kit::prelude::*;

use crate::theme::{ShellMetrics, ThemeChoice, ThemePreference};

pub fn settings(
    preference: ThemePreference,
    system_appearance: &'static str,
    kit_mode: &str,
    metrics: ShellMetrics,
    on_select: ThemeChoice,
) -> impl IntoElement {
    let kit_mode = kit_mode.to_string();
    v_flex()
        .size_full()
        .gap(metrics.gap)
        .p(metrics.padding)
        .child(Label::new("Theme"))
        .child(
            Label::new(format!(
                "Preference {preference}. System appearance {system_appearance}. GPUI Kit theme {kit_mode}.",
                preference = preference.label(),
            ))
            .text_color(metrics.muted_foreground),
        )
        .child(
            Label::new(
                "The choice applies to the shell and Kit components. The macOS title bar keeps following the system. This setting is not saved.",
            )
            .text_color(metrics.muted_foreground),
        )
        .child(h_flex().gap(metrics.gap).children(ThemePreference::ALL.map(
            |choice| {
                let on_select = on_select.clone();
                let selected = choice == preference;
                Button::new(format!("theme-{}", choice.label()))
                    .label(choice.label())
                    .selected(selected)
                    .toggled(selected)
                    .when(selected, |this| this.primary())
                    .on_click(move |_, window, cx| on_select(choice, window, cx))
            },
        )))
}
