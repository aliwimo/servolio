use crate::shared::theme::DesignTokens;
use gpui::{AnyElement, App, Div, ParentElement, SharedString, Styled, div, px};
use gpui_kit::component::theme::ActiveTheme;

/// Shared card surface with crisp elevated background, hairline border, and consistent radius.
pub fn surface_card(cx: &App) -> Div {
    div()
        .bg(cx.theme().background)
        .border_1()
        .border_color(cx.theme().border)
        .rounded(DesignTokens::RADIUS_LG)
        .px(DesignTokens::CARD_PADDING_X)
        .py(DesignTokens::CARD_PADDING_Y)
}

/// Centered max-width page column used by all screens for consistent rhythm.
pub fn page_container() -> Div {
    div()
        .w_full()
        .max_w(DesignTokens::PAGE_MAX_WIDTH)
        .mx_auto()
        .flex()
        .flex_col()
        .gap(DesignTokens::GAP_LG)
}

/// Compact inline monospace command snippet (`$ git status`) with safe truncation.
pub fn command_pill(cmd: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .max_w_full()
        .px_2()
        .py(px(3.0))
        .rounded(DesignTokens::RADIUS_SM)
        .bg(cx.theme().muted)
        .border_1()
        .border_color(cx.theme().border)
        .font_family(cx.theme().mono_font_family.clone())
        .text_xs()
        .text_color(cx.theme().foreground)
        .overflow_hidden()
        .truncate()
        .child(format!("$ {}", cmd.into()))
}

/// Small muted pill tag (e.g. `1/2 online`, `machine`, `dev`).
pub fn subtle_pill(label: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .flex_shrink_0()
        .px_2()
        .py(DesignTokens::PILL_PADDING_Y)
        .rounded(DesignTokens::RADIUS_PILL)
        .bg(cx.theme().muted)
        .border_1()
        .border_color(cx.theme().border)
        .text_xs()
        .text_color(cx.theme().muted_foreground)
        .child(label.into())
}

/// Consistent page title + subtitle with optional right-side action slot.
pub fn page_header(
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    actions: Option<AnyElement>,
    cx: &App,
) -> Div {
    let mut row = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(DesignTokens::GAP_MD)
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .min_w_0()
                .child(
                    div()
                        .text_lg()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(cx.theme().foreground)
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(subtitle.into()),
                ),
        );

    if let Some(actions) = actions {
        row = row.child(div().flex_shrink_0().child(actions));
    }

    row
}

/// Consistent uppercase section heading with optional count pill and right-side slot.
pub fn section_header(
    title: impl Into<SharedString>,
    count: Option<usize>,
    right: Option<gpui::AnyElement>,
    cx: &App,
) -> Div {
    let mut left = div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(cx.theme().muted_foreground)
                .child(title.into()),
        );

    if let Some(n) = count {
        left = left.child(subtle_pill(n.to_string(), cx));
    }

    let mut row = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(left);

    if let Some(r) = right {
        row = row.child(r);
    }

    row
}
