use crate::app::{AppRoute, AppStore};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{
    AppButton, AppInput, execution_status_badge, grouped_list_card, mono_text, page_container,
    surface_card,
};
use gpui::{
    AppContext, ClipboardItem, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, Sizable};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProcessFilter {
    All,
    Running,
    Completed,
}

/// Processes Page (`servolio_processes`) featuring:
/// - Segmented filter tabs (`All (N)`, `Running (R)`, `Completed (C)`) + search box
/// - Rich interactive Empty State with quick-start buttons (`Run from <project>`, `Browse Built-in Commands`)
/// - Unified grouped list of active & historical executions with Stop, Restart, Copy, and Output actions
pub struct ProcessesPage {
    store: Entity<AppStore>,
    search_input: Entity<InputState>,
    filter: ProcessFilter,
}

impl ProcessesPage {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Filter by command or machine...")
        });
        Self {
            store,
            search_input,
            filter: ProcessFilter::All,
        }
    }
}

impl Render for ProcessesPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);
        let query = self.search_input.read(cx).value().trim().to_lowercase();
        let state = self.store.read(cx);
        let executions = state.executions.clone();
        let first_project = state.applications.first().cloned();

        let total_count = executions.len();
        let running_count = executions.iter().filter(|e| e.status.is_running()).count();
        let completed_count = total_count.saturating_sub(running_count);
        let active_filter = self.filter;

        let filtered: Vec<_> = executions
            .into_iter()
            .filter(|e| match active_filter {
                ProcessFilter::All => true,
                ProcessFilter::Running => e.status.is_running(),
                ProcessFilter::Completed => !e.status.is_running(),
            })
            .filter(|e| {
                query.is_empty()
                    || e.command_name.to_lowercase().contains(&query)
                    || e.command_text.to_lowercase().contains(&query)
                    || e.machine_name.to_lowercase().contains(&query)
                    || e.working_dir.to_lowercase().contains(&query)
            })
            .collect();

        let tabs = [
            (
                "proc-tab-all",
                ProcessFilter::All,
                format!("All ({})", total_count),
            ),
            (
                "proc-tab-running",
                ProcessFilter::Running,
                format!("Running ({})", running_count),
            ),
            (
                "proc-tab-completed",
                ProcessFilter::Completed,
                format!("Completed ({})", completed_count),
            ),
        ];

        let store_proj_cta = self.store.clone();
        let store_cmds_cta = self.store.clone();

        div()
            .id("processes-page-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(DesignTokens::PAGE_PADDING)
            .child(
                page_container()
                    // Filter Controls Row
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_4()
                            .child(
                                div()
                                    .p_0p5()
                                    .rounded(DesignTokens::RADIUS_MD)
                                    .bg(pal.surface_low)
                                    .border_1()
                                    .border_color(pal.outline_variant)
                                    .flex()
                                    .items_center()
                                    .gap_0p5()
                                    .children(tabs.into_iter().map(|(id, f, label)| {
                                        let is_sel = active_filter == f;
                                        div()
                                            .id(id)
                                            .px_3()
                                            .py_1()
                                            .rounded(DesignTokens::RADIUS_SM)
                                            .cursor_pointer()
                                            .when(is_sel, |d| {
                                                d.bg(pal.surface_lowest)
                                                    .shadow_xs()
                                                    .text_color(pal.on_surface)
                                            })
                                            .when(!is_sel, |d| {
                                                d.text_color(pal.on_surface_variant).hover(
                                                    move |s| s.text_color(pal.on_surface),
                                                )
                                            })
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.filter = f;
                                                cx.notify();
                                            }))
                                            .child(label)
                                    })),
                            )
                            .child(
                                div()
                                    .w(px(256.0))
                                    .child(
                                        AppInput::new(&self.search_input)
                                            .prefix(
                                                Icon::new(IconName::Search)
                                                    .xsmall()
                                                    .text_color(pal.on_surface_variant),
                                            )
                                            .cleanable(true),
                                    ),
                            ),
                    )
                    // Empty State matching Stitch (`No command executions yet`)
                    .when(filtered.is_empty(), |el| {
                        el.child(
                            surface_card(cx)
                                .min_h(px(280.0))
                                .p_8()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap_4()
                                .child(
                                    div()
                                        .size(px(48.0))
                                        .rounded(DesignTokens::RADIUS_LG)
                                        .bg(pal.surface_container)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            Icon::new(IconName::SquareTerminal)
                                                .large()
                                                .text_color(pal.primary),
                                        ),
                                )
                                .child(
                                    div()
                                        .max_w(px(420.0))
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap_1()
                                        .child(
                                            div()
                                                .text_size(px(15.0))
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(pal.on_surface)
                                                .child(if total_count == 0 {
                                                    "No command executions yet"
                                                } else {
                                                    "No matching executions"
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_center()
                                                .text_size(px(13.0))
                                                .text_color(pal.on_surface_variant)
                                                .child("Start a dev server from a project or type a shell command in the Quick Terminal below to stream live output here."),
                                        ),
                                )
                                .when(total_count == 0, |d| {
                                    d.child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .when_some(first_project, |row, proj| {
                                                let pid = proj.id.clone();
                                                let pname = proj.name.clone();
                                                row.child(
                                                    AppButton::new("proc-empty-run-proj")
                                                        .primary()
                                                        .icon(IconName::Play)
                                                        .label(format!("Run from {}", pname))
                                                        .on_click(move |_, _, cx| {
                                                            store_proj_cta.update(cx, |s, cx| {
                                                                s.select_application(
                                                                    Some(pid.clone()),
                                                                    true,
                                                                    cx,
                                                                );
                                                            });
                                                        }),
                                                )
                                            })
                                            .child(
                                                AppButton::new("proc-empty-browse-cmds")
                                                    .outline()
                                                    .label("Browse Built-in Commands")
                                                    .on_click(move |_, _, cx| {
                                                        store_cmds_cta.update(cx, |s, cx| {
                                                            s.navigate(AppRoute::Commands, cx);
                                                        });
                                                    }),
                                            ),
                                    )
                                }),
                        )
                    })
                    // Grouped list of executions when present
                    .when(!filtered.is_empty(), |el| {
                        el.child(
                            grouped_list_card(cx).children(
                                filtered.into_iter().enumerate().map(|(idx, exec)| {
                                    let exec_id_stop = exec.id.clone();
                                    let exec_id_restart = exec.id.clone();
                                    let exec_id_view = exec.id.clone();
                                    let output_copy = exec.combined_output();
                                    let store_stop = self.store.clone();
                                    let store_restart = self.store.clone();
                                    let store_view = self.store.clone();
                                    let is_running = exec.status.is_running();

                                    let meta_line = if is_running {
                                        let pid_txt = exec
                                            .pid
                                            .map(|p| format!("PID {} · ", p))
                                            .unwrap_or_default();
                                        format!(
                                            "{}{} · {} · {}",
                                            pid_txt,
                                            exec.elapsed_mm_ss(),
                                            exec.machine_name,
                                            exec.working_dir
                                        )
                                    } else {
                                        let exit_txt = match (exec.exit_code, exec.duration_ms) {
                                            (Some(code), Some(ms)) => {
                                                format!("exit {} · {}ms", code, ms)
                                            }
                                            (None, Some(ms)) => format!("{}ms", ms),
                                            _ => exec.finished_ago_label(),
                                        };
                                        format!(
                                            "{} · {} · {}",
                                            exit_txt, exec.machine_name, exec.working_dir
                                        )
                                    };

                                    div()
                                        .w_full()
                                        .px_6()
                                        .py_4()
                                        .when(idx > 0, |d| {
                                            d.border_t_1().border_color(pal.outline_variant)
                                        })
                                        .hover(move |s| s.bg(pal.surface_low))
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
                                                .gap_1()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap_2()
                                                        .child(
                                                            div()
                                                                .text_size(px(15.0))
                                                                .font_weight(
                                                                    gpui::FontWeight::SEMIBOLD,
                                                                )
                                                                .text_color(pal.on_surface)
                                                                .truncate()
                                                                .child(exec.command_name.clone()),
                                                        )
                                                        .child(execution_status_badge(
                                                            exec.status, cx,
                                                        ))
                                                        .child(
                                                            mono_text(meta_line, cx)
                                                                .text_xs()
                                                                .text_color(pal.on_surface_variant)
                                                                .truncate(),
                                                        ),
                                                )
                                                .child(
                                                    mono_text(exec.command_text.clone(), cx)
                                                        .text_xs()
                                                        .text_color(pal.on_surface_variant)
                                                        .truncate(),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex_shrink_0()
                                                .flex()
                                                .items_center()
                                                .gap_1p5()
                                                .child(
                                                    AppButton::new(("proc-term", idx))
                                                        .outline()
                                                        .sm()
                                                        .icon(IconName::SquareTerminal)
                                                        .label("Output")
                                                        .tooltip("View output in Quick Terminal")
                                                        .on_click(move |_, _, cx| {
                                                            store_view.update(cx, |s, cx| {
                                                                s.terminal_execution_id =
                                                                    Some(exec_id_view.clone());
                                                                s.terminal_open = true;
                                                                cx.notify();
                                                            });
                                                        }),
                                                )
                                                .when(is_running, |d| {
                                                    d.child(
                                                        AppButton::new(("proc-stop", idx))
                                                            .danger()
                                                            .sm()
                                                            .label("Stop")
                                                            .on_click(move |_, _, cx| {
                                                                store_stop.update(cx, |s, cx| {
                                                                    s.stop_execution(
                                                                        &exec_id_stop,
                                                                        cx,
                                                                    );
                                                                });
                                                            }),
                                                    )
                                                })
                                                .child(
                                                    AppButton::new(("proc-restart", idx))
                                                        .outline()
                                                        .sm()
                                                        .icon(IconName::RotateCcw)
                                                        .label("Restart")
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
                                                        .ghost()
                                                        .icon_only_sm()
                                                        .icon(IconName::Copy)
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
                                                ),
                                        )
                                }),
                            ),
                        )
                    }),
            )
    }
}
