use gpui::{App, Div, ParentElement, SharedString, Styled, div};
use gpui_kit::component::theme::ActiveTheme;

/// Renders text in `Roboto Mono` (the global mono_font_family) for commands, paths, and code.
pub fn mono_text(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .font_family(cx.theme().mono_font_family.clone())
        .child(text.into())
}
