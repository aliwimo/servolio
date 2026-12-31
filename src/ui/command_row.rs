use crate::app::AppStore;
use crate::entities::{CommandItem, Execution};
use crate::ui::{AppButton, command_pill, execution_status_badge, scope_badge, subtle_pill, surface_card};
use crate::widgets::command_dialog::open_command_dialog;
use gpui::{
    App, ClipboardItem, Entity, IntoElement, ParentElement, SharedString, Styled, div,
    prelude::FluentBuilder as _,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::theme::ActiveTheme;

/// Shared command row used across `CommandsPage` and `ProjectDetailPage`.
/// Enforces safe truncation on long shell commands and consistent compact action buttons.
pub fn command_row(
    id_prefix: &'static str,
    idx: usize,
    cmd: CommandItem,
    latest_exec: Option<Execution>,
    editable: bool,
    show_scope: bool,
    store: Entity<AppStore>,
    cx: &App,
) -> impl IntoElement {
    let is_running = latest_exec
        .as_ref()
        .map(|e| e.status.is_running())
        .unwrap_or(false);

    let cmd_run = cmd.clone();
    let cmd_edit = cmd.clone();
    let cmd_copy = cmd.command.clone();
    let cmd_id_del = cmd.id.clone();

    let store_run = store.clone();
    let store_stop = store.clone();
    let store_edit = store.clone();
    let store_del = store;

    surface_card(cx)
        .py_3()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .items_start()
                .gap_1p5()
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap_1p5()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(cx.theme().foreground)
                                .child(cmd.name.clone()),
                        )
                        .when(show_scope, |el| el.child(scope_badge(cmd.scope, cx)))
                        .when_some(latest_exec.as_ref(), |el, ex| {
                            el.child(execution_status_badge(ex.status, cx))
                        })
                        .children(cmd.tags.iter().take(3).map(|t| subtle_pill(t.clone(), cx))),
                )
                .child(command_pill(cmd.command.clone(), cx))
                .when_some(cmd.description.clone(), |el, desc| {
                    el.child(
                        div()
                            .w_full()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .truncate()
                            .child(desc),
                    )
                }),
        )
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap_1()
                .when(!is_running, |el| {
                    el.child(
                        AppButton::new(SharedString::from(format!("{}-run-{}", id_prefix, idx)))
                            .outline()
                            .sm()
                            .icon(IconName::Play)
                            .label("Run")
                            .tooltip("Run command")
                            .on_click(move |_, window, cx| {
                                store_run.update(cx, |s, cx| {
                                    s.run_command_item(&cmd_run, true, window, cx);
                                });
                            }),
                    )
                })
                .when(is_running, |el| {
                    let ex_id_stop = latest_exec.as_ref().unwrap().id.clone();
                    el.child(
                        AppButton::new(SharedString::from(format!("{}-stop-{}", id_prefix, idx)))
                            .danger()
                            .sm()
                            .label("Stop")
                            .tooltip("Stop running command")
                            .on_click(move |_, _, cx| {
                                store_stop.update(cx, |s, cx| {
                                    s.stop_execution(&ex_id_stop, cx);
                                });
                            }),
                    )
                })
                .when(editable, |el| {
                    el.child(
                        AppButton::new(SharedString::from(format!("{}-edit-{}", id_prefix, idx)))
                            .ghost()
                            .icon_only_sm()
                            .icon(IconName::Settings2)
                            .tooltip("Edit command")
                            .on_click(move |_, window, cx| {
                                open_command_dialog(
                                    store_edit.clone(),
                                    Some(cmd_edit.clone()),
                                    cmd_edit.scope,
                                    cmd_edit.machine_id.clone(),
                                    cmd_edit.application_id.clone(),
                                    cmd_edit.working_dir.clone(),
                                    window,
                                    cx,
                                );
                            }),
                    )
                })
                .child(
                    AppButton::new(SharedString::from(format!("{}-copy-{}", id_prefix, idx)))
                        .ghost()
                        .icon_only_sm()
                        .icon(IconName::Copy)
                        .tooltip("Copy command")
                        .on_click(move |_, window, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(cmd_copy.clone()));
                            AppStore::toast_success("Command copied", window, cx);
                        }),
                )
                .when(editable, |el| {
                    el.child(
                        AppButton::new(SharedString::from(format!("{}-del-{}", id_prefix, idx)))
                            .ghost()
                            .icon_only_sm()
                            .icon(IconName::Trash)
                            .tooltip("Delete command")
                            .on_click(move |_, window, cx| {
                                AppStore::request_delete_command(
                                    store_del.clone(),
                                    cmd_id_del.clone(),
                                    window,
                                    cx,
                                );
                            }),
                    )
                }),
        )
}
