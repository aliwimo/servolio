use crate::app::AppStore;
use crate::entities::Application;
use crate::shared::theme::DesignTokens;
use crate::ui::{mono_text, stack_badge, subtle_pill, surface_card};
use gpui::{
    App, Entity, Hsla, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder as _, rgb,
};
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};

/// Shared project card used in `MachineOverviewPage` and `ProjectsPage`.
/// Uses `w_full()` so it fills grid columns evenly without awkward wrapping gaps.
pub fn project_card(
    id_prefix: &'static str,
    idx: usize,
    app: &Application,
    cmd_count: usize,
    is_running: bool,
    store: Entity<AppStore>,
    cx: &App,
) -> impl IntoElement {
    let accent: Hsla = rgb(app.color().hex).into();
    let icon = app.icon();
    let display_path = app.display_path();
    let aid = app.id.clone();

    surface_card(cx)
        .id((id_prefix, idx))
        .w_full()
        .min_w_0()
        .cursor_pointer()
        .hover(|s| s.border_color(cx.theme().ring))
        .on_click(move |_, _, cx| {
            store.update(cx, |s, cx| {
                s.select_application(Some(aid.clone()), true, cx);
            });
        })
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .flex_shrink_0()
                        .size(DesignTokens::AVATAR_SIZE)
                        .rounded(DesignTokens::RADIUS_MD)
                        .bg(accent.opacity(0.14))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(icon).small().text_color(accent)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(cx.theme().foreground)
                                .truncate()
                                .child(app.name.clone()),
                        )
                        .child(
                            mono_text(display_path, cx)
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .truncate(),
                        ),
                ),
        )
        .child(
            div()
                .pt_2p5()
                .border_t_1()
                .border_color(cx.theme().border)
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .min_w_0()
                        .child(stack_badge(app.project_type, cx))
                        .child(
                            mono_text(format!("{} cmds", cmd_count), cx)
                                .text_xs()
                                .text_color(cx.theme().muted_foreground),
                        )
                        .when(is_running, |el| el.child(subtle_pill("Running", cx))),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child("→"),
                ),
        )
}
