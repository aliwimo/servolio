use crate::shared::theme::{DesignTokens, studio_palette};
use gpui::{App, IntoElement, ParentElement, SharedString, Styled, div};
use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable};

pub fn empty_state(
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    icon: IconName,
    cx: &App,
) -> impl IntoElement {
    let pal = studio_palette(cx);
    div()
        .w_full()
        .py_7()
        .px_4()
        .rounded(DesignTokens::RADIUS_LG)
        .bg(pal.card)
        .border_1()
        .border_dashed()
        .border_color(pal.outline_variant)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .child(
            div()
                .size(DesignTokens::AVATAR_SIZE)
                .rounded(DesignTokens::RADIUS_MD)
                .bg(pal.tag_bg)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Icon::new(icon)
                        .small()
                        .text_color(pal.on_surface_variant),
                ),
        )
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(pal.on_surface)
                .child(title.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(pal.on_surface_variant)
                .child(description.into()),
        )
}
