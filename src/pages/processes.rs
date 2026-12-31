use crate::app::AppStore;
use crate::shared::theme::DesignTokens;
use crate::ui::{
    AppButton, command_pill, empty_state, execution_status_badge, mono_text, surface_card,
};
use gpui::{
    ClipboardItem, Context, Entity, ParentElement, Render, Styled, Window, div,
    prelude::FluentBuilder as _,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::Sizable;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::theme::ActiveTheme;

pub struct ProcessesPage {
    store: Entity<AppStore>,
}

impl ProcessesPage {
    pub fn new(store: Entity<AppStore>) -> Self {
        Self { store }
    }
}

impl Render for ProcessesPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let state = self.store.read(cx);
        let executions = state.executions.clone();
        let running_count = executions.iter().filter(|e| e.status.is_running()).count();
        let total_count = executions.len();

        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scrollbar()
            .p_5()
            .flex()
            .flex_col()
            .gap(DesignTokens::GAP_LG)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(DesignTokens::GAP_MD)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_xl()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(cx.theme().foreground)
                                    .child(format!("Processes ({} running)", running_count)),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(format!(
                                        "{} total command execution{} across machines",
                                        total_count,
                                        if total_count == 1 { "" } else { "s" }
                                    )),
                            ),
                    ),
            )
            .when(executions.is_empty(), |el| {
                el.child(empty_state(
                    "No command executions yet",
                    "Run a command or use the Quick Terminal below.",
                    IconName::SquareTerminal,
                    cx,
                ))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(DesignTokens::GAP_MD)
                    .children(executions.into_iter().enumerate().map(|(idx, exec)| {
                        let exec_id_stop = exec.id.clone();
                        let exec_id_restart = exec.id.clone();
                        let exec_id_view = exec.id.clone();
                        let output_copy = exec.combined_output();
                        let store_stop = self.store.clone();
                        let store_restart = self.store.clone();
                        let store_view = self.store.clone();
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
                                                    AppButton::new(("proc-stop", idx))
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
                                                AppButton::new(("proc-restart", idx))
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
                                                AppButton::new(("proc-copy", idx))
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
                                                AppButton::new(("proc-term", idx))
                                                    .label("Output")
                                                    .outline()
                                                    .xsmall()
                                                    .tooltip("View output in terminal")
                                                    .on_click(move |_, _, cx| {
                                                        store_view.update(cx, |s, cx| {
                                                            s.terminal_execution_id =
                                                                Some(exec_id_view.clone());
                                                            s.terminal_open = true;
                                                            cx.notify();
                                                        });
                                                    }),
                                            ),
                                    ),
                            )
                    })),
            )
    }
}
