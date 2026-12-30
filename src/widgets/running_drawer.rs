use crate::app::AppStore;
use crate::shared::theme::DesignTokens;
use crate::ui::{AppButton, command_pill, empty_state, execution_status_badge, mono_text, surface_card};
use gpui::{
    App, ClipboardItem, Entity, ParentElement, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::Sizable;
use gpui_kit::component::WindowExt;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::theme::ActiveTheme;

pub fn open_running_drawer(store: Entity<AppStore>, window: &mut Window, cx: &mut App) {
    window.open_sheet(cx, move |sheet, _, cx| {
        let state = store.read(cx);
        let executions = state.executions.clone();
        let running_count = executions.iter().filter(|e| e.status.is_running()).count();

        sheet
            .title(format!("Processes ({} running)", running_count))
            .size(px(460.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(DesignTokens::GAP_MD)
                    .when(executions.is_empty(), |el| {
                        el.child(empty_state(
                            "No command executions yet",
                            "Run a command or use the Quick Terminal below.",
                            IconName::SquareTerminal,
                            cx,
                        ))
                    })
                    .children(executions.into_iter().enumerate().map(|(idx, exec)| {
                        let exec_id_stop = exec.id.clone();
                        let exec_id_restart = exec.id.clone();
                        let exec_id_view = exec.id.clone();
                        let output_copy = exec.combined_output();
                        let store_stop = store.clone();
                        let store_restart = store.clone();
                        let store_view = store.clone();
                        let is_running = exec.status.is_running();

                        surface_card(cx)
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_sm()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(cx.theme().foreground)
                                            .truncate()
                                            .child(exec.command_name.clone()),
                                    )
                                    .child(execution_status_badge(exec.status, cx)),
                            )
                            .child(
                                mono_text(
                                    format!("{} · {}", exec.machine_name, exec.working_dir),
                                    cx,
                                )
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .truncate(),
                            )
                            .child(command_pill(exec.command_text.clone(), cx))
                            .child(
                                div()
                                    .pt_1()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        mono_text(
                                            match (exec.exit_code, exec.duration_ms) {
                                                (Some(code), Some(ms)) => {
                                                    format!("exit {} · {}ms", code, ms)
                                                }
                                                (None, Some(ms)) => format!("{}ms", ms),
                                                _ => "running...".to_string(),
                                            },
                                            cx,
                                        )
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_1()
                                            .when(is_running, |el| {
                                                el.child(
                                                    AppButton::new(("drawer-stop", idx))
                                                        .label("Stop")
                                                        .danger()
                                                        .xsmall()
                                                        .tooltip("Stop running command")
                                                        .on_click(move |_, _, cx| {
                                                            store_stop.update(cx, |s, cx| {
                                                                s.stop_execution(&exec_id_stop, cx);
                                                            });
                                                        }),
                                                )
                                            })
                                            .child(
                                                AppButton::new(("drawer-restart", idx))
                                                    .label("Restart")
                                                    .outline()
                                                    .xsmall()
                                                    .tooltip("Restart command")
                                                    .on_click(move |_, window, cx| {
                                                        store_restart.update(cx, |s, cx| {
                                                            s.restart_execution(
                                                                &exec_id_restart,
                                                                window,
                                                                cx,
                                                            );
                                                        });
                                                    }),
                                            )
                                            .child(
                                                AppButton::new(("drawer-copy", idx))
                                                    .label("Copy")
                                                    .outline()
                                                    .xsmall()
                                                    .tooltip("Copy command output")
                                                    .on_click(move |_, window, cx| {
                                                        cx.write_to_clipboard(
                                                            ClipboardItem::new_string(
                                                                output_copy.clone(),
                                                            ),
                                                        );
                                                        AppStore::toast_success(
                                                            "Output copied",
                                                            window,
                                                            cx,
                                                        );
                                                    }),
                                            )
                                            .child(
                                                AppButton::new(("drawer-term", idx))
                                                    .label("Output")
                                                    .outline()
                                                    .xsmall()
                                                    .tooltip("View output in terminal")
                                                    .on_click(move |_, window, cx| {
                                                        store_view.update(cx, |s, cx| {
                                                            s.terminal_execution_id =
                                                                Some(exec_id_view.clone());
                                                            s.terminal_open = true;
                                                            cx.notify();
                                                        });
                                                        window.close_sheet(cx);
                                                    }),
                                            ),
                                    ),
                            )
                    })),
            )
    });
}
