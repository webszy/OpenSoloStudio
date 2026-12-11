//! Application theme preference on top of GPUI Kit.
//!
//! Colors, radius, and spacing come from the active Kit theme. This module
//! does not define a second component palette.

use std::rc::Rc;

use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::{App, Hsla, Pixels, Window, WindowAppearance};

/// What the shell should follow. `System` is the default and is not persisted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemePreference {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemePreference {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

/// Settings tells the shell which preference the user picked.
pub type ThemeChoice = Rc<dyn Fn(ThemePreference, &mut Window, &mut App)>;

/// The Kit mode a preference resolves to for the current window appearance.
pub fn resolved_mode(preference: ThemePreference, appearance: WindowAppearance) -> ThemeMode {
    match preference {
        ThemePreference::System => ThemeMode::from(appearance),
        ThemePreference::Light => ThemeMode::Light,
        ThemePreference::Dark => ThemeMode::Dark,
    }
}

/// Apply a preference to GPUI Kit only.
///
/// This never calls `Window::set_window_appearance`. That API replaces the
/// system appearance and stops the native title bar from tracking it.
pub fn apply(preference: ThemePreference, window: &mut Window, cx: &mut App) {
    match preference {
        ThemePreference::System => Theme::sync_system_appearance(Some(window), cx),
        ThemePreference::Light | ThemePreference::Dark => {
            Theme::change(
                resolved_mode(preference, window.appearance()),
                Some(window),
                cx,
            );
        }
    }
}

/// Spacing and colors read from the active Kit theme for shell and pages.
#[derive(Clone, Copy)]
pub struct ShellMetrics {
    pub padding: Pixels,
    pub gap: Pixels,
    pub radius: Pixels,
    pub background: Hsla,
    pub foreground: Hsla,
    pub muted_foreground: Hsla,
    pub border: Hsla,
}

impl ShellMetrics {
    pub fn current(cx: &App) -> Self {
        let theme = cx.theme();
        let semantic = theme.semantic_tokens();
        Self {
            padding: semantic.spacing.md,
            gap: semantic.spacing.sm,
            radius: semantic.radius.md,
            background: theme.background,
            foreground: theme.foreground,
            muted_foreground: theme.muted_foreground,
            border: theme.border,
        }
    }
}

pub fn appearance_name(appearance: WindowAppearance) -> &'static str {
    match ThemeMode::from(appearance) {
        ThemeMode::Light => "Light",
        ThemeMode::Dark => "Dark",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_preference_follows_the_window_appearance() {
        assert_eq!(
            resolved_mode(ThemePreference::System, WindowAppearance::Light),
            ThemeMode::Light
        );
        assert_eq!(
            resolved_mode(ThemePreference::System, WindowAppearance::VibrantLight),
            ThemeMode::Light
        );
        assert_eq!(
            resolved_mode(ThemePreference::System, WindowAppearance::Dark),
            ThemeMode::Dark
        );
        assert_eq!(
            resolved_mode(ThemePreference::System, WindowAppearance::VibrantDark),
            ThemeMode::Dark
        );
    }

    #[test]
    fn explicit_preference_ignores_the_window_appearance() {
        assert_eq!(
            resolved_mode(ThemePreference::Light, WindowAppearance::Dark),
            ThemeMode::Light
        );
        assert_eq!(
            resolved_mode(ThemePreference::Dark, WindowAppearance::Light),
            ThemeMode::Dark
        );
        assert_eq!(appearance_name(WindowAppearance::Light), "Light");
        assert_eq!(appearance_name(WindowAppearance::Dark), "Dark");
    }
}
