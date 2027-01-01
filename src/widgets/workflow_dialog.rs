use crate::app::AppStore;
use crate::entities::{
    OnFailurePolicy, WorkflowDefinition, WorkflowScope, WorkflowStep,
};
use crate::features::workflow_ops::{
    default_starter_step, slugify_workflow_filename, workflow_paths,
};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{AppButton, AppInput, form_field, mono_text};
use gpui::{
    App, AppContext, Entity, InteractiveElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::component::{Sizable, WindowExt};

/// Opens a dialog to create a new project-based or machine-based workflow YAML file
/// under `.servolio/workflows/<slug>.yaml`.
pub fn open_new_workflow_dialog(
    store: Entity<AppStore>,
    window: &mut Window,
    cx: &mut App,
) {
    let (machine_opt, machine_apps) = {
        let s = store.read(cx);
        let machine = s.selected_machine().cloned();
        let apps: Vec<_> = machine
            .as_ref()
            .map(|m| {
                s.applications
                    .iter()
                    .filter(|a| a.machine_id == m.id)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        (machine, apps)
    };

    let Some(machine) = machine_opt else {
        AppStore::toast_error("No machine selected", window, cx);
        return;
    };

    let default_scope = if machine_apps.is_empty() {
        WorkflowScope::Machine
    } else {
        WorkflowScope::Project
    };
    let default_app_id = machine_apps.first().map(|a| a.id.clone());

    let scope_state = cx.new(|_| default_scope);
    let selected_app_state = cx.new(|_| default_app_id);

    let name_input = cx.new(|cx| InputState::new(window, cx).placeholder("e.g. Deploy minima-web"));
    let desc_input = cx.new(|cx| {
        InputState::new(window, cx).placeholder("Optional description of what this workflow does")
    });
    let env_input = cx.new(|cx| InputState::new(window, cx).placeholder("e.g. .env.production"));

    window.open_dialog(cx, move |dialog, _, cx| {
        let pal = studio_palette(cx);
        let current_scope = *scope_state.read(cx);
        let current_app_id = selected_app_state.read(cx).clone();
        let current_name = name_input.read(cx).value().to_string();
        let preview_filename = slugify_workflow_filename(if current_name.trim().is_empty() {
            "example_workflow"
        } else {
            &current_name
        });
        let selected_app = current_app_id
            .as_ref()
            .and_then(|id| machine_apps.iter().find(|a| &a.id == id));
        let (_, preview_display_path) = workflow_paths(
            &machine,
            if current_scope == WorkflowScope::Project {
                selected_app
            } else {
                None
            },
            &preview_filename,
        );

        let scope_proj = scope_state.clone();
        let scope_mach = scope_state.clone();
        let has_apps = !machine_apps.is_empty();

        let store_create = store.clone();
        let machine_create = machine.clone();
        let apps_create = machine_apps.clone();
        let scope_create = scope_state.clone();
        let app_create = selected_app_state.clone();
        let name_create = name_input.clone();
        let desc_create = desc_input.clone();
        let env_create = env_input.clone();

        dialog
            .title("New Workflow")
            .width(DesignTokens::DIALOG_WIDTH_MD)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    // Scope toggle
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(pal.on_surface_variant)
                                    .child("Scope"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id("wf-scope-project")
                                            .flex_1()
                                            .px_3()
                                            .py_2()
                                            .rounded(DesignTokens::RADIUS_MD)
                                            .border_1()
                                            .cursor_pointer()
                                            .when(current_scope == WorkflowScope::Project, |d| {
                                                d.bg(pal.success_container)
                                                    .border_color(pal.primary)
                                                    .text_color(pal.text_accent)
                                            })
                                            .when(current_scope != WorkflowScope::Project, |d| {
                                                d.bg(pal.card)
                                                    .border_color(pal.outline_variant)
                                                    .text_color(pal.on_surface_variant)
                                            })
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .on_click(move |_, _, cx| {
                                                if has_apps {
                                                    scope_proj.update(cx, |s, cx| {
                                                        *s = WorkflowScope::Project;
                                                        cx.notify();
                                                    });
                                                }
                                            })
                                            .child("Project-based"),
                                    )
                                    .child(
                                        div()
                                            .id("wf-scope-machine")
                                            .flex_1()
                                            .px_3()
                                            .py_2()
                                            .rounded(DesignTokens::RADIUS_MD)
                                            .border_1()
                                            .cursor_pointer()
                                            .when(current_scope == WorkflowScope::Machine, |d| {
                                                d.bg(pal.success_container)
                                                    .border_color(pal.primary)
                                                    .text_color(pal.text_accent)
                                            })
                                            .when(current_scope != WorkflowScope::Machine, |d| {
                                                d.bg(pal.card)
                                                    .border_color(pal.outline_variant)
                                                    .text_color(pal.on_surface_variant)
                                            })
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .on_click(move |_, _, cx| {
                                                scope_mach.update(cx, |s, cx| {
                                                    *s = WorkflowScope::Machine;
                                                    cx.notify();
                                                });
                                            })
                                            .child(format!("Machine-based ({})", machine.name)),
                                    ),
                            ),
                    )
                    // Project selector when Project-based
                    .when(current_scope == WorkflowScope::Project && !machine_apps.is_empty(), |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1p5()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(pal.on_surface_variant)
                                        .child("Project"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap_1p5()
                                        .children(machine_apps.iter().map(|app| {
                                            let is_sel =
                                                current_app_id.as_deref() == Some(app.id.as_str());
                                            let app_id = app.id.clone();
                                            let app_st = selected_app_state.clone();
                                            div()
                                                .id(SharedString::from(format!(
                                                    "wf-pick-app-{}",
                                                    app.id
                                                )))
                                                .px_2p5()
                                                .py_1()
                                                .rounded(DesignTokens::RADIUS_SM)
                                                .border_1()
                                                .cursor_pointer()
                                                .text_xs()
                                                .when(is_sel, |d| {
                                                    d.bg(pal.success_container)
                                                        .border_color(pal.primary)
                                                        .text_color(pal.text_accent)
                                                        .font_weight(gpui::FontWeight::MEDIUM)
                                                })
                                                .when(!is_sel, |d| {
                                                    d.bg(pal.card)
                                                        .border_color(pal.outline_variant)
                                                        .text_color(pal.on_surface_variant)
                                                })
                                                .on_click(move |_, _, cx| {
                                                    app_st.update(cx, |s, cx| {
                                                        *s = Some(app_id.clone());
                                                        cx.notify();
                                                    });
                                                })
                                                .child(app.name.clone())
                                        })),
                                ),
                        )
                    })
                    .child(form_field("Workflow Name", AppInput::new(&name_input), cx))
                    .child(form_field("Description (optional)", AppInput::new(&desc_input), cx))
                    .child(form_field("Env File (optional)", AppInput::new(&env_input), cx))
                    // Preview storage path
                    .child(
                        div()
                            .px_3()
                            .py_2()
                            .rounded(DesignTokens::RADIUS_MD)
                            .bg(pal.surface_container)
                            .border_1()
                            .border_color(pal.outline_variant)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(pal.on_surface_variant)
                                    .child("Saved to"),
                            )
                            .child(
                                mono_text(preview_display_path, cx)
                                    .text_xs()
                                    .text_color(pal.on_surface),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .pt_2()
                            .child(
                                AppButton::new("wf-new-cancel")
                                    .label("Cancel")
                                    .outline()
                                    .small()
                                    .on_click(|_, window, cx| {
                                        window.close_dialog(cx);
                                    }),
                            )
                            .child(
                                AppButton::new("wf-new-create")
                                    .label("Create Workflow")
                                    .primary()
                                    .small()
                                    .on_click(move |_, window, cx| {
                                        let name = name_create.read(cx).value().trim().to_string();
                                        if name.is_empty() {
                                            AppStore::toast_error(
                                                "Workflow name is required",
                                                window,
                                                cx,
                                            );
                                            return;
                                        }
                                        let scope = *scope_create.read(cx);
                                        let app = if scope == WorkflowScope::Project {
                                            app_create
                                                .read(cx)
                                                .as_ref()
                                                .and_then(|id| apps_create.iter().find(|a| &a.id == id))
                                        } else {
                                            None
                                        };
                                        if scope == WorkflowScope::Project && app.is_none() {
                                            AppStore::toast_error("Select a project first", window, cx);
                                            return;
                                        }

                                        let filename = slugify_workflow_filename(&name);
                                        let (file_path, display_path) =
                                            workflow_paths(&machine_create, app, &filename);
                                        let id = match app {
                                            Some(a) => format!("project:{}:{}", a.id, filename),
                                            None => format!("machine:{}:{}", machine_create.id, filename),
                                        };
                                        let desc = desc_create.read(cx).value().trim().to_string();
                                        let env_file = env_create.read(cx).value().trim().to_string();

                                        let wf = WorkflowDefinition {
                                            id,
                                            name,
                                            description: if desc.is_empty() { None } else { Some(desc) },
                                            scope,
                                            machine_id: machine_create.id.clone(),
                                            application_id: app.map(|a| a.id.clone()),
                                            application_name: app.map(|a| a.name.clone()),
                                            working_dir: app.map(|a| a.path.clone()),
                                            env_file: if env_file.is_empty() {
                                                None
                                            } else {
                                                Some(env_file)
                                            },
                                            schedule: None,
                                            file_path,
                                            display_path,
                                            steps: vec![default_starter_step()],
                                        };

                                        store_create.update(cx, |s, cx| {
                                            s.save_workflow(wf, window, cx);
                                        });
                                        window.close_dialog(cx);
                                    }),
                            ),
                    ),
            )
    });
}

/// Opens a dialog to add a new step or edit an existing step in a workflow.
pub fn open_workflow_step_dialog(
    store: Entity<AppStore>,
    workflow: WorkflowDefinition,
    step_index: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) {
    let existing = step_index.and_then(|i| workflow.steps.get(i).cloned());
    let is_edit = existing.is_some();

    let name_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("e.g. Install Dependencies");
        if let Some(ref st) = existing {
            s.set_value(st.name.clone(), window, cx);
        }
        s
    });
    let run_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("e.g. npm ci");
        if let Some(ref st) = existing {
            s.set_value(st.run.clone(), window, cx);
        }
        s
    });
    let working_dir_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("Optional working directory override");
        if let Some(ref st) = existing {
            if let Some(ref wd) = st.working_dir {
                s.set_value(wd.clone(), window, cx);
            }
        }
        s
    });
    let env_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("e.g. .env.production");
        if let Some(ref st) = existing {
            if let Some(ref ef) = st.env_file {
                s.set_value(ef.clone(), window, cx);
            }
        }
        s
    });
    let timeout_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("e.g. 30");
        if let Some(ref st) = existing {
            if let Some(t) = st.timeout_secs {
                s.set_value(t.to_string(), window, cx);
            }
        }
        s
    });
    let needs_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("e.g. install, lint");
        if let Some(ref st) = existing {
            if !st.needs.is_empty() {
                s.set_value(st.needs.join(", "), window, cx);
            }
        }
        s
    });

    let on_failure_state = cx.new(|_| {
        existing
            .as_ref()
            .map(|s| s.on_failure)
            .unwrap_or(OnFailurePolicy::Abort)
    });

    window.open_dialog(cx, move |dialog, _, cx| {
        let pal = studio_palette(cx);
        let current_policy = *on_failure_state.read(cx);
        let pol_abort = on_failure_state.clone();
        let pol_cont = on_failure_state.clone();

        let store_save = store.clone();
        let wf_save = workflow.clone();
        let name_s = name_input.clone();
        let run_s = run_input.clone();
        let wd_s = working_dir_input.clone();
        let env_s = env_input.clone();
        let to_s = timeout_input.clone();
        let needs_s = needs_input.clone();
        let pol_s = on_failure_state.clone();
        let existing_id = existing.as_ref().and_then(|s| s.id.clone());

        dialog
            .title(if is_edit { "Edit Step" } else { "Add Step" })
            .width(DesignTokens::DIALOG_WIDTH_MD)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3p5()
                    .child(form_field("Step Name", AppInput::new(&name_input), cx))
                    .child(form_field("Command", AppInput::new(&run_input), cx))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .child(form_field("Env File (optional)", AppInput::new(&env_input), cx)),
                            )
                            .child(
                                div()
                                    .w(px(130.0))
                                    .child(form_field("Timeout (sec)", AppInput::new(&timeout_input), cx)),
                            ),
                    )
                    .child(form_field(
                        "Working Directory Override (optional)",
                        AppInput::new(&working_dir_input),
                        cx,
                    ))
                    .child(form_field(
                        "Needs (comma-separated step IDs)",
                        AppInput::new(&needs_input),
                        cx,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(pal.on_surface_variant)
                                    .child("On Failure"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id("wf-step-abort")
                                            .flex_1()
                                            .px_3()
                                            .py_1p5()
                                            .rounded(DesignTokens::RADIUS_MD)
                                            .border_1()
                                            .cursor_pointer()
                                            .text_xs()
                                            .when(current_policy == OnFailurePolicy::Abort, |d| {
                                                d.bg(pal.success_container)
                                                    .border_color(pal.primary)
                                                    .text_color(pal.text_accent)
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                            })
                                            .when(current_policy != OnFailurePolicy::Abort, |d| {
                                                d.bg(pal.card)
                                                    .border_color(pal.outline_variant)
                                                    .text_color(pal.on_surface_variant)
                                            })
                                            .on_click(move |_, _, cx| {
                                                pol_abort.update(cx, |p, cx| {
                                                    *p = OnFailurePolicy::Abort;
                                                    cx.notify();
                                                });
                                            })
                                            .child("Abort workflow"),
                                    )
                                    .child(
                                        div()
                                            .id("wf-step-continue")
                                            .flex_1()
                                            .px_3()
                                            .py_1p5()
                                            .rounded(DesignTokens::RADIUS_MD)
                                            .border_1()
                                            .cursor_pointer()
                                            .text_xs()
                                            .when(current_policy == OnFailurePolicy::Continue, |d| {
                                                d.bg(pal.success_container)
                                                    .border_color(pal.primary)
                                                    .text_color(pal.text_accent)
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                            })
                                            .when(current_policy != OnFailurePolicy::Continue, |d| {
                                                d.bg(pal.card)
                                                    .border_color(pal.outline_variant)
                                                    .text_color(pal.on_surface_variant)
                                            })
                                            .on_click(move |_, _, cx| {
                                                pol_cont.update(cx, |p, cx| {
                                                    *p = OnFailurePolicy::Continue;
                                                    cx.notify();
                                                });
                                            })
                                            .child("Continue next step"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .pt_2()
                            .child(
                                AppButton::new("wf-step-cancel")
                                    .label("Cancel")
                                    .outline()
                                    .small()
                                    .on_click(|_, window, cx| {
                                        window.close_dialog(cx);
                                    }),
                            )
                            .child(
                                AppButton::new("wf-step-save")
                                    .label(if is_edit { "Save Step" } else { "Add Step" })
                                    .primary()
                                    .small()
                                    .on_click(move |_, window, cx| {
                                        let name = name_s.read(cx).value().trim().to_string();
                                        let run = run_s.read(cx).value().trim().to_string();
                                        if name.is_empty() || run.is_empty() {
                                            AppStore::toast_error(
                                                "Step name and command are required",
                                                window,
                                                cx,
                                            );
                                            return;
                                        }
                                        let wd = wd_s.read(cx).value().trim().to_string();
                                        let ef = env_s.read(cx).value().trim().to_string();
                                        let to_raw = to_s.read(cx).value().trim().to_string();
                                        let timeout_secs = if to_raw.is_empty() {
                                            None
                                        } else {
                                            match to_raw.parse::<u64>() {
                                                Ok(v) if v > 0 => Some(v),
                                                _ => {
                                                    AppStore::toast_error(
                                                        "Timeout must be a positive number of seconds",
                                                        window,
                                                        cx,
                                                    );
                                                    return;
                                                }
                                            }
                                        };
                                        let needs: Vec<String> = needs_s
                                            .read(cx)
                                            .value()
                                            .split(',')
                                            .map(|s| s.trim().to_string())
                                            .filter(|s| !s.is_empty())
                                            .collect();

                                        let new_step = WorkflowStep {
                                            id: existing_id.clone(),
                                            name,
                                            run,
                                            working_dir: if wd.is_empty() { None } else { Some(wd) },
                                            env_file: if ef.is_empty() { None } else { Some(ef) },
                                            timeout_secs,
                                            on_failure: *pol_s.read(cx),
                                            needs,
                                        };

                                        let mut updated = wf_save.clone();
                                        if let Some(idx) = step_index {
                                            if idx < updated.steps.len() {
                                                updated.steps[idx] = new_step;
                                            }
                                        } else {
                                            updated.steps.push(new_step);
                                        }

                                        store_save.update(cx, |s, cx| {
                                            s.save_workflow(updated, window, cx);
                                        });
                                        window.close_dialog(cx);
                                    }),
                            ),
                    ),
            )
    });
}
