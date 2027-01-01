use crate::app::AppStore;
use crate::entities::{
    WorkflowDefinition, WorkflowRunState, WorkflowRunStatus, WorkflowScope, WorkflowStepRunStatus,
};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{AppButton, AppInput, empty_state, mono_text, open_confirm_dialog};
use chrono::{DateTime, Utc};
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, StatefulInteractiveElement, Styled, Subscription, Window, div,
    prelude::FluentBuilder as _, px, rgb,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};
use std::collections::HashSet;

pub struct WorkflowsPage {
    store: Entity<AppStore>,
    project_scoped: bool,
    search_input: Entity<InputState>,
    expanded_workflows: HashSet<String>,
    _search_sub: Subscription,
}

impl WorkflowsPage {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new_inner(store, false, window, cx)
    }

    pub fn new_for_project(
        store: Entity<AppStore>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::new_inner(store, true, window, cx)
    }

    fn new_inner(
        store: Entity<AppStore>,
        project_scoped: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter workflows..."));
        let _search_sub = cx.subscribe(&search_input, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });

        Self {
            store,
            project_scoped,
            search_input,
            expanded_workflows: HashSet::new(),
            _search_sub,
        }
    }
}

fn format_relative_time(dt: DateTime<Utc>) -> String {
    let secs = (Utc::now() - dt).num_seconds().max(0);
    if secs < 60 {
        "just now".to_string()
    } else if secs < 3600 {
        format!("{}m ago", secs / 60)
    } else if secs < 86400 {
        format!("{}h ago", secs / 3600)
    } else {
        format!("{}d ago", secs / 86400)
    }
}

fn format_elapsed(dt: DateTime<Utc>) -> String {
    let secs = (Utc::now() - dt).num_seconds().max(0);
    if secs < 60 {
        format!("Elapsed {}s", secs)
    } else {
        format!("Elapsed {}m {}s", secs / 60, secs % 60)
    }
}

impl Render for WorkflowsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);
        let query = self.search_input.read(cx).value().trim().to_lowercase();

        let (machine_name, all_workflows, runs, executions, is_loading) = {
            let s = self.store.read(cx);
            let m_name = s
                .selected_machine()
                .map(|m| m.name.clone())
                .unwrap_or_else(|| "Local Machine".to_string());
            let mid = s.selected_machine_id.clone();
            let app_id = s.selected_application_id.clone();
            let list: Vec<WorkflowDefinition> = s
                .workflows
                .iter()
                .filter(|w| {
                    if self.project_scoped {
                        app_id.is_some() && w.application_id == app_id
                    } else {
                        w.machine_id == mid
                    }
                })
                .cloned()
                .collect();
            (
                m_name,
                list,
                s.workflow_runs.clone(),
                s.executions.clone(),
                s.workflows_loading,
            )
        };

        let total_count = all_workflows.len();

        let filtered: Vec<WorkflowDefinition> = all_workflows
            .iter()
            .filter(|w| {
                if query.is_empty() {
                    return true;
                }
                w.name.to_lowercase().contains(&query)
                    || w.display_path.to_lowercase().contains(&query)
                    || w.application_name
                        .as_deref()
                        .unwrap_or("")
                        .to_lowercase()
                        .contains(&query)
            })
            .cloned()
            .collect();

        let section_title = if self.project_scoped {
            "Project Workflows"
        } else {
            "Machine Workflows"
        };

        div()
            .id("workflows-page")
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .px(DesignTokens::PAGE_PADDING)
            .py(DesignTokens::GAP_LG)
            .gap(DesignTokens::GAP_MD)
            // Scoped header bar: section title + count pill + search input
            .child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(DesignTokens::GAP_MD)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.on_surface)
                                    .child(section_title),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py(px(1.0))
                                    .rounded_full()
                                    .bg(pal.tag_bg)
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(pal.on_surface_variant)
                                    .child(total_count.to_string()),
                            ),
                    )
                    .child(
                        div()
                            .w(px(260.0))
                            .child(AppInput::new(&self.search_input).small()),
                    ),
            )
            // Main unified list card or empty state
            .child(if filtered.is_empty() {
                let store_new = self.store.clone();
                let project_scoped = self.project_scoped;
                let subtitle = if is_loading {
                    "Scanning .servolio/workflows directories...".to_string()
                } else if total_count == 0 {
                    "Create a workflow stored in .servolio/workflows/*.yaml.".to_string()
                } else {
                    "No workflows match the current filter.".to_string()
                };
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_4()
                    .child(empty_state(
                        if total_count == 0 {
                            "No workflows yet"
                        } else {
                            "No matching workflows"
                        },
                        subtitle,
                        IconName::ListChecks,
                        cx,
                    ))
                    .when(total_count == 0 && !is_loading, |el| {
                        el.child(
                            AppButton::new("wf-empty-new")
                                .label("New Workflow")
                                .icon(IconName::Plus)
                                .primary()
                                .small()
                                .on_click(move |_, _, cx| {
                                    store_new.update(cx, |s, cx| {
                                        s.open_workflow_editor(None, project_scoped, None, cx);
                                    });
                                }),
                        )
                    })
                    .into_any_element()
            } else {
                let row_count = filtered.len();
                let rows: Vec<_> = filtered
                    .iter()
                    .enumerate()
                    .map(|(row_idx, wf)| {
                        let is_last = row_idx + 1 == row_count;
                        let run_state = runs.get(&wf.id).cloned().unwrap_or_default();
                        let is_running = run_state.status.is_running();
                        let is_expanded =
                            is_running || self.expanded_workflows.contains(&wf.id);

                        let scope_label = match wf.scope {
                            WorkflowScope::Project => format!(
                                "Project · {}",
                                wf.application_name.as_deref().unwrap_or("Project")
                            ),
                            WorkflowScope::Machine => format!(
                                "Machine · {}",
                                if machine_name == "Local Machine" {
                                    "Local"
                                } else {
                                    machine_name.as_str()
                                }
                            ),
                        };

                        let steps_label = format!(
                            "{} {}",
                            wf.steps.len(),
                            if wf.steps.len() == 1 { "step" } else { "steps" }
                        );

                        let timing_label = if is_running {
                            run_state.last_run_at.map(format_elapsed)
                        } else if let Some(last) = run_state.last_run_at {
                            Some(format!("Last run {}", format_relative_time(last)))
                        } else {
                            wf.schedule.as_ref().map(|s| format!("Scheduled {}", s))
                        };

                        let status_pill = render_workflow_status_pill(
                            &run_state,
                            wf.schedule.is_some(),
                            cx,
                        );

                        // Grab recent output lines for this workflow's execution
                        let output_lines: Vec<(String, bool)> = run_state
                            .last_execution_id
                            .as_ref()
                            .and_then(|eid| executions.iter().find(|e| &e.id == eid))
                            .map(|e| {
                                let start = e.lines.len().saturating_sub(8);
                                e.lines[start..]
                                    .iter()
                                    .map(|l| (l.text.clone(), l.is_stderr))
                                    .collect()
                            })
                            .unwrap_or_default();

                        let wf_id_toggle = wf.id.clone();
                        let wf_id_run = wf.id.clone();
                        let store_run = self.store.clone();
                        let exec_id_stop = run_state.last_execution_id.clone();
                        let store_stop = self.store.clone();
                        let wf_id_edit = wf.id.clone();
                        let wf_proj_edit = wf.scope == WorkflowScope::Project;
                        let store_edit = self.store.clone();

                        let store_menu = self.store.clone();
                        let wf_id_menu = wf.id.clone();
                        let wf_name_menu = wf.name.clone();
                        let wf_proj_menu = wf.scope == WorkflowScope::Project;

                        div()
                            .id(SharedString::from(format!("wf-row-{}", wf.id)))
                            .w_full()
                            .px_5()
                            .py_4()
                            .when(!is_last, |d| {
                                d.border_b_1()
                                    .border_color(pal.outline_variant.opacity(0.6))
                            })
                            .flex()
                            .flex_col()
                            .gap_3()
                            // Row header
                            .child(
                                div()
                                    .id(SharedString::from(format!("wf-row-hdr-{}", wf.id)))
                                    .w_full()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if this.expanded_workflows.contains(&wf_id_toggle) {
                                            this.expanded_workflows.remove(&wf_id_toggle);
                                        } else {
                                            this.expanded_workflows.insert(wf_id_toggle.clone());
                                        }
                                        cx.notify();
                                    }))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_4()
                                    // Left: Title + scope + status, and metadata line
                                    .child(
                                        div()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            // Line 1
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .flex_wrap()
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(pal.on_surface)
                                                            .child(wf.name.clone()),
                                                    )
                                                    .child(
                                                        div()
                                                            .flex_shrink_0()
                                                            .px_2()
                                                            .py(px(2.0))
                                                            .rounded(DesignTokens::RADIUS_SM)
                                                            .bg(if wf.scope == WorkflowScope::Project {
                                                                pal.success_container
                                                            } else {
                                                                pal.tag_bg
                                                            })
                                                            .text_size(px(11.0))
                                                            .font_weight(gpui::FontWeight::MEDIUM)
                                                            .text_color(
                                                                if wf.scope == WorkflowScope::Project {
                                                                    pal.text_accent
                                                                } else {
                                                                    pal.on_surface_variant
                                                                },
                                                            )
                                                            .child(scope_label),
                                                    )
                                                    .child(status_pill),
                                            )
                                            // Line 2: path · steps · timing
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .text_xs()
                                                    .text_color(pal.on_surface_variant)
                                                    .child(
                                                        mono_text(wf.display_path.clone(), cx)
                                                            .text_xs()
                                                            .text_color(pal.on_surface_variant),
                                                    )
                                                    .child("·")
                                                    .child(steps_label)
                                                    .when_some(timing_label, |d, t| {
                                                        d.child("·").child(t)
                                                    }),
                                            ),
                                    )
                                    // Right: Run/Stop + Edit + More menu
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(if is_running {
                                                div()
                                                    .id(SharedString::from(format!(
                                                        "wf-stop-{}",
                                                        wf.id
                                                    )))
                                                    .px_3()
                                                    .py_1()
                                                    .rounded(DesignTokens::RADIUS_MD)
                                                    .bg(pal.error_container)
                                                    .text_color(pal.on_error_container)
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .cursor_pointer()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .on_click(move |_, _, cx| {
                                                        cx.stop_propagation();
                                                        if let Some(ref eid) = exec_id_stop {
                                                            store_stop.update(cx, |s, cx| {
                                                                s.stop_execution(eid, cx);
                                                            });
                                                        }
                                                    })
                                                    .child(
                                                        Icon::new(IconName::Square)
                                                            .xsmall()
                                                            .text_color(pal.on_error_container),
                                                    )
                                                    .child("Stop")
                                                    .into_any_element()
                                            } else {
                                                AppButton::new(SharedString::from(format!(
                                                    "wf-run-{}",
                                                    wf.id
                                                )))
                                                .label("Run")
                                                .icon(IconName::Play)
                                                .primary()
                                                .xsmall()
                                                .on_click(move |_, window, cx| {
                                                    cx.stop_propagation();
                                                    store_run.update(cx, |s, cx| {
                                                        s.run_workflow(&wf_id_run, window, cx);
                                                    });
                                                })
                                                .into_any_element()
                                            })
                                            .child(
                                                AppButton::new(SharedString::from(format!(
                                                    "wf-edit-{}",
                                                    wf.id
                                                )))
                                                .label("Edit")
                                                .icon(IconName::Pencil)
                                                .outline()
                                                .xsmall()
                                                .on_click(move |_, _, cx| {
                                                    cx.stop_propagation();
                                                    store_edit.update(cx, |s, cx| {
                                                        s.open_workflow_editor(
                                                            Some(wf_id_edit.clone()),
                                                            wf_proj_edit,
                                                            Some(0),
                                                            cx,
                                                        );
                                                    });
                                                }),
                                            )
                                            .child(
                                                Button::new(SharedString::from(format!(
                                                    "wf-more-{}",
                                                    wf.id
                                                )))
                                                .ghost()
                                                .xsmall()
                                                .icon(IconName::Ellipsis)
                                                .dropdown_menu(move |menu, _, _| {
                                                    let s_r = store_menu.clone();
                                                    let id_r = wf_id_menu.clone();
                                                    let s_e = store_menu.clone();
                                                    let id_e = wf_id_menu.clone();
                                                    let s_d = store_menu.clone();
                                                    let id_d = wf_id_menu.clone();
                                                    let name_d = wf_name_menu.clone();
                                                    menu.item(
                                                        PopupMenuItem::new("Run workflow")
                                                            .icon(IconName::Play)
                                                            .on_click(move |_, window, cx| {
                                                                s_r.update(cx, |s, cx| {
                                                                    s.run_workflow(
                                                                        &id_r, window, cx,
                                                                    );
                                                                });
                                                            }),
                                                    )
                                                    .item(
                                                        PopupMenuItem::new("Edit workflow")
                                                            .icon(IconName::Pencil)
                                                            .on_click(move |_, _, cx| {
                                                                s_e.update(cx, |s, cx| {
                                                                    s.open_workflow_editor(
                                                                        Some(id_e.clone()),
                                                                        wf_proj_menu,
                                                                        Some(0),
                                                                        cx,
                                                                    );
                                                                });
                                                            }),
                                                    )
                                                    .separator()
                                                    .item(
                                                        PopupMenuItem::new("Delete workflow")
                                                            .icon(IconName::Trash)
                                                            .on_click(move |_, window, cx| {
                                                                let s_c = s_d.clone();
                                                                let id_c = id_d.clone();
                                                                open_confirm_dialog(
                                                                    "Delete Workflow",
                                                                    format!(
                                                                        "Delete \"{}\" and remove its YAML file from disk?",
                                                                        name_d
                                                                    ),
                                                                    "Delete",
                                                                    true,
                                                                    move |_, window, cx| {
                                                                        s_c.update(cx, |s, cx| {
                                                                            s.delete_workflow(
                                                                                &id_c, window, cx,
                                                                            );
                                                                        });
                                                                    },
                                                                    window,
                                                                    cx,
                                                                );
                                                            }),
                                                    )
                                                }),
                                            ),
                                    ),
                            )
                            // Body: Expanded steps OR Collapsed step pipeline preview
                            .child(if is_expanded {
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .children(wf.steps.iter().enumerate().map(|(idx, step)| {
                                        let step_status = run_state
                                            .step_statuses
                                            .get(idx)
                                            .copied()
                                            .unwrap_or(WorkflowStepRunStatus::Pending);
                                        render_expanded_step_row(
                                            idx,
                                            &step.name,
                                            &step.run,
                                            step_status,
                                            &output_lines,
                                            cx,
                                        )
                                    }))
                                    .into_any_element()
                            } else {
                                // Compact horizontal pipeline chips: `1. Typecheck` → `2. Unit Tests`
                                let mut pipeline_items: Vec<gpui::AnyElement> = Vec::new();
                                for (idx, step) in wf.steps.iter().enumerate() {
                                    if idx > 0 {
                                        pipeline_items.push(
                                            div()
                                                .text_xs()
                                                .text_color(pal.on_surface_variant)
                                                .child("→")
                                                .into_any_element(),
                                        );
                                    }
                                    pipeline_items.push(
                                        div()
                                            .px_2()
                                            .py(px(2.0))
                                            .rounded(DesignTokens::RADIUS_SM)
                                            .bg(pal.surface_container)
                                            .border_1()
                                            .border_color(pal.outline_variant)
                                            .child(
                                                mono_text(
                                                    format!("{}. {}", idx + 1, step.name),
                                                    cx,
                                                )
                                                .text_size(px(11.0))
                                                .text_color(pal.on_surface_variant),
                                            )
                                            .into_any_element(),
                                    );
                                }
                                div()
                                    .w_full()
                                    .flex()
                                    .items_center()
                                    .flex_wrap()
                                    .gap_1p5()
                                    .children(pipeline_items)
                                    .into_any_element()
                            })
                            .into_any_element()
                    })
                    .collect();

                div()
                    .id("wf-unified-scroll")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scrollbar()
                    .child(
                        div()
                            .w_full()
                            .rounded(DesignTokens::RADIUS_LG)
                            .bg(pal.card)
                            .border_1()
                            .border_color(pal.outline_variant)
                            .flex()
                            .flex_col()
                            .children(rows),
                    )
                    .into_any_element()
            })
    }
}

fn render_expanded_step_row(
    idx: usize,
    name: &str,
    command: &str,
    status: WorkflowStepRunStatus,
    output_lines: &[(String, bool)],
    cx: &gpui::App,
) -> gpui::AnyElement {
    let pal = studio_palette(cx);
    let is_running = status == WorkflowStepRunStatus::Running;
    let is_failed = status == WorkflowStepRunStatus::Failed;
    let show_terminal = (is_running || is_failed) && !output_lines.is_empty();

    let border_col = if is_running {
        pal.primary
    } else if is_failed {
        pal.error
    } else {
        pal.outline_variant
    };

    let status_icon = match status {
        WorkflowStepRunStatus::Passed => div()
            .size(px(22.0))
            .flex_shrink_0()
            .rounded_full()
            .bg(pal.success_container)
            .flex()
            .items_center()
            .justify_center()
            .child(
                Icon::new(IconName::Check)
                    .xsmall()
                    .text_color(pal.on_success_container),
            )
            .into_any_element(),
        WorkflowStepRunStatus::Running => div()
            .size(px(22.0))
            .flex_shrink_0()
            .rounded_full()
            .bg(pal.primary)
            .flex()
            .items_center()
            .justify_center()
            .child(
                Icon::new(IconName::RefreshCw)
                    .xsmall()
                    .text_color(pal.on_primary),
            )
            .into_any_element(),
        WorkflowStepRunStatus::Failed => div()
            .size(px(22.0))
            .flex_shrink_0()
            .rounded_full()
            .bg(pal.error_container)
            .flex()
            .items_center()
            .justify_center()
            .child(
                Icon::new(IconName::Close)
                    .xsmall()
                    .text_color(pal.on_error_container),
            )
            .into_any_element(),
        _ => div()
            .size(px(22.0))
            .flex_shrink_0()
            .rounded_full()
            .bg(pal.tag_bg)
            .text_color(pal.on_surface_variant)
            .text_xs()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .flex()
            .items_center()
            .justify_center()
            .child(format!("{}", idx + 1))
            .into_any_element(),
    };

    let status_badge = match status {
        WorkflowStepRunStatus::Passed => div()
            .px_2()
            .py(px(2.0))
            .rounded_full()
            .bg(pal.success_container)
            .text_color(pal.on_success_container)
            .text_size(px(11.0))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child("Passed")
            .into_any_element(),
        WorkflowStepRunStatus::Running => div()
            .px_2()
            .py(px(2.0))
            .rounded_full()
            .bg(pal.success_container)
            .border_1()
            .border_color(pal.primary)
            .text_color(pal.text_accent)
            .text_size(px(11.0))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child("Running")
            .into_any_element(),
        WorkflowStepRunStatus::Failed => div()
            .px_2()
            .py(px(2.0))
            .rounded_full()
            .bg(pal.error_container)
            .text_color(pal.on_error_container)
            .text_size(px(11.0))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child("Failed")
            .into_any_element(),
        WorkflowStepRunStatus::Skipped => div()
            .px_2()
            .py(px(2.0))
            .rounded_full()
            .bg(pal.tag_bg)
            .text_color(pal.on_surface_variant)
            .text_size(px(11.0))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child("Skipped")
            .into_any_element(),
        WorkflowStepRunStatus::Pending => div()
            .px_2()
            .py(px(2.0))
            .rounded_full()
            .bg(pal.tag_bg)
            .text_color(pal.on_surface_variant)
            .text_size(px(11.0))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child("Pending")
            .into_any_element(),
    };

    div()
        .w_full()
        .rounded(DesignTokens::RADIUS_MD)
        .bg(pal.surface)
        .border_1()
        .border_color(border_col)
        .overflow_hidden()
        .flex()
        .flex_col()
        // Step header row
        .child(
            div()
                .w_full()
                .px_3p5()
                .py_2p5()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap_2p5()
                        .child(status_icon)
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(pal.on_surface)
                                .child(format!("{}. {}", idx + 1, name)),
                        )
                        .child(
                            mono_text(command.to_string(), cx)
                                .text_xs()
                                .text_color(pal.on_surface_variant)
                                .truncate(),
                        ),
                )
                .child(status_badge),
        )
        // Live terminal output for running / failed step
        .when(show_terminal, |el| {
            el.child(
                div()
                    .w_full()
                    .px_3p5()
                    .py_3()
                    .bg(rgb(0x0d1117))
                    .font_family(cx.theme().mono_font_family.clone())
                    .text_xs()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(output_lines.iter().map(|(line, is_err)| {
                        let color = if *is_err {
                            rgb(0xf87171)
                        } else if line.contains('✓') || line.starts_with("===") {
                            rgb(0x4ade80)
                        } else {
                            rgb(0xc9d1d9)
                        };
                        div().text_color(color).child(line.clone())
                    })),
            )
        })
        .into_any_element()
}

fn render_workflow_status_pill(
    run_state: &WorkflowRunState,
    has_schedule: bool,
    cx: &gpui::App,
) -> gpui::AnyElement {
    let pal = studio_palette(cx);
    match &run_state.status {
        WorkflowRunStatus::Passed => div()
            .flex_shrink_0()
            .px_2()
            .py(px(2.0))
            .rounded_full()
            .bg(pal.success_container)
            .text_color(pal.on_success_container)
            .text_size(px(11.0))
            .font_weight(gpui::FontWeight::MEDIUM)
            .flex()
            .items_center()
            .gap_1()
            .child(div().size(px(6.0)).rounded_full().bg(pal.success))
            .child("Passed")
            .into_any_element(),
        WorkflowRunStatus::Running {
            current_step,
            total_steps,
        } => div()
            .flex_shrink_0()
            .px_2p5()
            .py(px(2.0))
            .rounded_full()
            .bg(pal.success_container)
            .border_1()
            .border_color(pal.primary)
            .text_color(pal.text_accent)
            .text_size(px(11.0))
            .font_weight(gpui::FontWeight::MEDIUM)
            .flex()
            .items_center()
            .gap_1p5()
            .child(div().size(px(6.0)).rounded_full().bg(pal.primary))
            .child(format!("Running · Step {} of {}", current_step, total_steps))
            .into_any_element(),
        WorkflowRunStatus::Failed { .. } => div()
            .flex_shrink_0()
            .px_2()
            .py(px(2.0))
            .rounded_full()
            .bg(pal.error_container)
            .text_color(pal.on_error_container)
            .text_size(px(11.0))
            .font_weight(gpui::FontWeight::MEDIUM)
            .flex()
            .items_center()
            .gap_1()
            .child(div().size(px(6.0)).rounded_full().bg(pal.error))
            .child("Failed")
            .into_any_element(),
        WorkflowRunStatus::Ready => div()
            .flex_shrink_0()
            .px_2()
            .py(px(2.0))
            .rounded_full()
            .bg(pal.tag_bg)
            .text_color(pal.on_surface_variant)
            .text_size(px(11.0))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child(if has_schedule { "Cron" } else { "Ready" })
            .into_any_element(),
    }
}
