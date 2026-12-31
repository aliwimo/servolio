use crate::shared::theme::{DesignTokens, studio_palette};
use gpui::{App, Div, ParentElement, SharedString, Styled, div, px};
use gpui_kit::component::theme::ActiveTheme;

/// Shared card surface with crisp elevated background, `1px` hairline border, and soft modern `12px` radius.
pub fn surface_card(cx: &App) -> Div {
    let pal = studio_palette(cx);
    div()
        .bg(pal.surface_lowest)
        .border_1()
        .border_color(pal.outline_variant)
        .rounded(DesignTokens::RADIUS_LG)
        .shadow_xs()
        .px(DesignTokens::CARD_PADDING_X)
        .py(DesignTokens::CARD_PADDING_Y)
}

/// Unified grouped list container (`rounded-lg`, `bg-surface-container-lowest`, `1px` border, `shadow-xs`).
pub fn grouped_list_card(cx: &App) -> Div {
    let pal = studio_palette(cx);
    div()
        .w_full()
        .bg(pal.surface_lowest)
        .border_1()
        .border_color(pal.outline_variant)
        .rounded(DesignTokens::RADIUS_LG)
        .shadow_xs()
        .overflow_hidden()
        .flex()
        .flex_col()
}

/// Centered max-width (`1024px`) page column used by all screens for consistent rhythm.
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
#[allow(dead_code)]
pub fn command_pill(cmd: impl Into<SharedString>, cx: &App) -> Div {
    let pal = studio_palette(cx);
    div()
        .max_w_full()
        .px_2()
        .py(px(2.0))
        .rounded(DesignTokens::RADIUS_SM)
        .bg(pal.surface_container)
        .font_family(cx.theme().mono_font_family.clone())
        .text_xs()
        .text_color(pal.on_surface_variant)
        .overflow_hidden()
        .truncate()
        .child(cmd.into())
}

/// Small muted rectangular tag (`minima-web`, `machine`, `System`) matching Stitch `rounded-sm bg-surface-container`.
pub fn subtle_pill(label: impl Into<SharedString>, cx: &App) -> Div {
    let pal = studio_palette(cx);
    div()
        .flex_shrink_0()
        .px_2()
        .py(px(2.0))
        .rounded(DesignTokens::RADIUS_SM)
        .bg(pal.surface_container)
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(pal.on_surface_variant)
        .child(label.into())
}

/// Circular/pill numeric count badge (`min-w-[20px] h-5 rounded-full bg-surface-container-high`).
pub fn numeric_badge(count: impl Into<SharedString>, cx: &App) -> Div {
    let pal = studio_palette(cx);
    div()
        .flex_shrink_0()
        .min_w(px(20.0))
        .h(px(20.0))
        .px_1p5()
        .rounded(DesignTokens::RADIUS_PILL)
        .bg(pal.surface_high)
        .flex()
        .items_center()
        .justify_center()
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(pal.on_surface_variant)
        .child(count.into())
}

/// Clean Title Case section heading (`15px`, semibold) with optional numeric count pill and right-side slot.
pub fn section_header(
    title: impl Into<SharedString>,
    count: Option<usize>,
    right: Option<gpui::AnyElement>,
    cx: &App,
) -> Div {
    let pal = studio_palette(cx);
    let mut left = div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .text_size(px(15.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(pal.on_surface)
                .child(title.into()),
        );

    if let Some(n) = count {
        left = left.child(numeric_badge(n.to_string(), cx));
    }

    let mut row = div()
        .w_full()
        .px_1()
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
