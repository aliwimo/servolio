use crate::shared::theme::DesignTokens;
use gpui::{App, IntoElement, ParentElement, SharedString, Styled, div};
use gpui_kit::assets::IconName;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};

pub fn empty_state(
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    icon: IconName,
    cx: &App,
) -> impl IntoElement {
    div()
        .w_full()
        .py_7()
        .px_4()
        .rounded(DesignTokens::RADIUS_LG)
        .bg(cx.theme().background)
        .border_1()
        .border_dashed()
        .border_color(cx.theme().border)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .child(
            div()
                .size(DesignTokens::AVATAR_SIZE)
                .rounded(DesignTokens::RADIUS_MD)
                .bg(cx.theme().muted)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(icon)
                        .small()
                        .text_color(cx.theme().muted_foreground),
                ),
        )
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(cx.theme().foreground)
                .child(title.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(description.into()),
        )
}
