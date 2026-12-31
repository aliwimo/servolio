use crate::app::AppStore;
use crate::entities::Application;
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{execution_status_badge, mono_text, stack_badge, surface_card};
use crate::entities::ExecutionStatus;
use gpui::{
    App, Entity, Hsla, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder as _, px, rgb,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, Sizable};

/// Shared project card used in `MachineOverviewPage` and `ProjectsPage`
/// matching the Servolio Studio Stitch `card-interactive` design.
pub fn project_card(
    id_prefix: &'static str,
    idx: usize,
    app: &Application,
    cmd_count: usize,
    is_running: bool,
    store: Entity<AppStore>,
    cx: &App,
) -> impl IntoElement {
    let pal = studio_palette(cx);
    let accent: Hsla = rgb(app.color().hex).into();
    let icon = app.icon();
    let display_path = app.display_path();
    let aid = app.id.clone();

    surface_card(cx)
        .id((id_prefix, idx))
        .w_full()
        .min_w_0()
        .p(px(20.0))
        .cursor_pointer()
        .hover(move |s| s.border_color(pal.primary))
        .on_click(move |_, _, cx| {
            store.update(cx, |s, cx| {
                s.select_application(Some(aid.clone()), true, cx);
            });
        })
        .flex()
        .flex_col()
        .justify_between()
        .gap(DesignTokens::GAP_MD)
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .items_start()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex_1()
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
                                        .text_size(px(15.0))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(pal.on_surface)
                                        .truncate()
                                        .child(app.name.clone()),
                                )
                                .child(
                                    mono_text(display_path, cx)
                                        .text_xs()
                                        .text_color(pal.on_surface_variant)
                                        .truncate(),
                                ),
                        ),
                )
                .child(
                    Icon::new(IconName::ArrowRight)
                        .small()
                        .text_color(pal.on_surface_variant),
                ),
        )
        .child(
            div()
                .pt_2p5()
                .border_t_1()
                .border_color(pal.outline_variant)
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .min_w_0()
                        .child(stack_badge(app.project_type, cx))
                        .child(
                            div()
                                .text_xs()
                                .text_color(pal.on_surface_variant)
                                .child(format!(
                                    "{} command{}",
                                    cmd_count,
                                    if cmd_count == 1 { "" } else { "s" }
                                )),
                        )
                        .when(is_running, |el| {
                            el.child(execution_status_badge(ExecutionStatus::Running, cx))
                        }),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(pal.text_accent)
                        .child("Open →"),
                ),
        )
}
