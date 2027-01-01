use crate::app::AppStore;
use crate::entities::{
    OnFailurePolicy, WorkflowDefinition, WorkflowEditorMode, WorkflowScope, WorkflowStep,
};
use crate::features::workflow_ops::{
    default_starter_step, parse_workflow_yaml, serialize_workflow_yaml, slugify_workflow_filename,
    workflow_paths,
};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{AppButton, AppInput, mono_text};
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, StatefulInteractiveElement, Styled, Subscription, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::{Editor, EditorState, InputEvent, InputState};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};

pub struct WorkflowEditorPage {
    store: Entity<AppStore>,
    seen_open_nonce: u64,
    seen_save_nonce: u64,

    // Draft metadata
    editing_workflow_id: Option<String>,
    scope: WorkflowScope,
    machine_id: String,
    application_id: Option<String>,
    application_name: Option<String>,
    description: Option<String>,
    working_dir: Option<String>,
    env_file: Option<String>,
    schedule: Option<String>,
    path_manually_edited: bool,

    // Form inputs
    name_input: Entity<InputState>,
    file_path_input: Entity<InputState>,
    suppress_path_sync: bool,

    // Steps state
    steps: Vec<WorkflowStep>,
    editing_step_index: Option<usize>,
    step_name_input: Entity<InputState>,
    step_cmd_input: Entity<InputState>,
    step_timeout_input: Entity<InputState>,
    step_on_failure: OnFailurePolicy,
    suppress_step_sync: bool,

    // GUI / YAML mode
    editor_mode: WorkflowEditorMode,
    yaml_editor_state: Entity<EditorState>,
    suppress_yaml_sync: bool,
    yaml_error: Option<String>,

    _subs: Vec<Subscription>,
}

impl WorkflowEditorPage {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("e.g. Deploy minima-web"));
        let file_path_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(".servolio/workflows/deploy.yaml")
        });
        let step_name_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("e.g. Install Dependencies"));
        let step_cmd_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("e.g. npm ci"));
        let step_timeout_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("e.g. 120s"));
        let yaml_editor_state = cx.new(|cx| EditorState::new(window, cx).language("yaml"));

        let sub_name = cx.subscribe(&name_input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) && !this.suppress_path_sync {
                if this.editing_workflow_id.is_none() && !this.path_manually_edited {
                    let name = this.name_input.read(cx).value().to_string();
                    let slug = slugify_workflow_filename(if name.trim().is_empty() {
                        "workflow"
                    } else {
                        &name
                    });
                    let display = if this.scope == WorkflowScope::Project {
                        format!(".servolio/workflows/{}", slug)
                    } else {
                        format!("~/.servolio/workflows/{}", slug)
                    };
                    this.store.update(cx, |s, cx| {
                        s.workflow_editor_path_preview = display.clone();
                        cx.notify();
                    });
                }
                cx.notify();
            }
        });

        let sub_path = cx.subscribe(&file_path_input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) && !this.suppress_path_sync {
                this.path_manually_edited = true;
                let path = this.file_path_input.read(cx).value().to_string();
                this.store.update(cx, |s, cx| {
                    s.workflow_editor_path_preview = path;
                    cx.notify();
                });
                cx.notify();
            }
        });

        let sub_step_name = cx.subscribe(&step_name_input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) && !this.suppress_step_sync {
                this.commit_active_step_inputs(cx);
                cx.notify();
            }
        });

        let sub_step_cmd = cx.subscribe(&step_cmd_input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) && !this.suppress_step_sync {
                this.commit_active_step_inputs(cx);
                cx.notify();
            }
        });

        let sub_step_timeout =
            cx.subscribe(&step_timeout_input, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) && !this.suppress_step_sync {
                    this.commit_active_step_inputs(cx);
                    cx.notify();
                }
            });

        let sub_yaml = cx.subscribe(&yaml_editor_state, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) && !this.suppress_yaml_sync {
                let raw = this.yaml_editor_state.read(cx).value().to_string();
                match parse_workflow_yaml(
                    &raw,
                    this.scope,
                    &this.machine_id,
                    None,
                    "workflow.yaml".to_string(),
                    "workflow.yaml".to_string(),
                ) {
                    Ok(_) => this.yaml_error = None,
                    Err(e) => this.yaml_error = Some(e),
                }
                cx.notify();
            }
        });

        Self {
            store,
            seen_open_nonce: 0,
            seen_save_nonce: 0,
            editing_workflow_id: None,
            scope: WorkflowScope::Machine,
            machine_id: String::new(),
            application_id: None,
            application_name: None,
            description: None,
            working_dir: None,
            env_file: None,
            schedule: None,
            path_manually_edited: false,
            name_input,
            file_path_input,
            suppress_path_sync: false,
            steps: Vec::new(),
            editing_step_index: None,
            step_name_input,
            step_cmd_input,
            step_timeout_input,
            step_on_failure: OnFailurePolicy::Abort,
            suppress_step_sync: false,
            editor_mode: WorkflowEditorMode::Gui,
            yaml_editor_state,
            suppress_yaml_sync: false,
            yaml_error: None,
            _subs: vec![
                sub_name,
                sub_path,
                sub_step_name,
                sub_step_cmd,
                sub_step_timeout,
                sub_yaml,
            ],
        }
    }

    fn load_from_store(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (target_id, project_scoped, initial_step, existing_wf, machine_id, selected_app) = {
            let s = self.store.read(cx);
            let existing = s
                .workflow_editor_target_id
                .as_ref()
                .and_then(|id| s.workflows.iter().find(|w| &w.id == id))
                .cloned();
            (
                s.workflow_editor_target_id.clone(),
                s.workflow_editor_project_scoped,
                s.workflow_editor_initial_step,
                existing,
                s.selected_machine_id.clone(),
                s.selected_application().cloned(),
            )
        };

        self.editor_mode = WorkflowEditorMode::Gui;
        self.yaml_error = None;
        self.suppress_path_sync = true;

        if let Some(wf) = existing_wf {
            self.editing_workflow_id = Some(wf.id.clone());
            self.scope = wf.scope;
            self.machine_id = wf.machine_id.clone();
            self.application_id = wf.application_id.clone();
            self.application_name = wf.application_name.clone();
            self.description = wf.description.clone();
            self.working_dir = wf.working_dir.clone();
            self.env_file = wf.env_file.clone();
            self.schedule = wf.schedule.clone();
            self.path_manually_edited = true;
            self.steps = wf.steps.clone();

            self.name_input.update(cx, |inp, cx| {
                inp.set_value(wf.name.clone(), window, cx);
            });
            self.file_path_input.update(cx, |inp, cx| {
                inp.set_value(wf.display_path.clone(), window, cx);
            });

            let target_idx = match initial_step {
                Some(idx) if idx >= self.steps.len() => {
                    self.steps.push(WorkflowStep {
                        id: None,
                        name: String::new(),
                        run: String::new(),
                        working_dir: None,
                        env_file: None,
                        timeout_secs: None,
                        on_failure: OnFailurePolicy::Abort,
                        needs: Vec::new(),
                    });
                    Some(self.steps.len() - 1)
                }
                Some(idx) => Some(idx),
                None => {
                    if self.steps.is_empty() {
                        None
                    } else {
                        Some(0)
                    }
                }
            };
            self.select_step_for_edit(target_idx, window, cx);
        } else {
            self.editing_workflow_id = target_id;
            let use_project = project_scoped && selected_app.is_some();
            self.scope = if use_project {
                WorkflowScope::Project
            } else {
                WorkflowScope::Machine
            };
            self.machine_id = machine_id;
            self.application_id = if use_project {
                selected_app.as_ref().map(|a| a.id.clone())
            } else {
                None
            };
            self.application_name = if use_project {
                selected_app.as_ref().map(|a| a.name.clone())
            } else {
                None
            };
            self.description = None;
            self.working_dir = if use_project {
                selected_app.as_ref().map(|a| a.path.clone())
            } else {
                None
            };
            self.env_file = None;
            self.schedule = None;
            self.path_manually_edited = false;
            self.steps = vec![default_starter_step()];

            let default_display = if self.scope == WorkflowScope::Project {
                ".servolio/workflows/workflow.yaml".to_string()
            } else {
                "~/.servolio/workflows/workflow.yaml".to_string()
            };

            self.name_input.update(cx, |inp, cx| {
                inp.set_value(String::new(), window, cx);
            });
            self.file_path_input.update(cx, |inp, cx| {
                inp.set_value(default_display, window, cx);
            });

            self.select_step_for_edit(Some(0), window, cx);
        }

        self.suppress_path_sync = false;
    }

    fn select_step_for_edit(
        &mut self,
        index: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.commit_active_step_inputs(cx);
        self.editing_step_index = index;
        self.suppress_step_sync = true;

        if let Some(idx) = index {
            if let Some(step) = self.steps.get(idx).cloned() {
                self.step_name_input.update(cx, |inp, cx| {
                    inp.set_value(step.name, window, cx);
                });
                self.step_cmd_input.update(cx, |inp, cx| {
                    inp.set_value(step.run, window, cx);
                });
                self.step_timeout_input.update(cx, |inp, cx| {
                    let val = step
                        .timeout_secs
                        .map(|t| format!("{}s", t))
                        .unwrap_or_default();
                    inp.set_value(val, window, cx);
                });
                self.step_on_failure = step.on_failure;
            }
        }

        self.suppress_step_sync = false;
    }

    fn commit_active_step_inputs(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.editing_step_index else {
            return;
        };
        if let Some(step) = self.steps.get_mut(idx) {
            step.name = self.step_name_input.read(cx).value().to_string();
            step.run = self.step_cmd_input.read(cx).value().to_string();
            let raw_timeout = self
                .step_timeout_input
                .read(cx)
                .value()
                .trim()
                .trim_end_matches('s')
                .trim()
                .to_string();
            step.timeout_secs = raw_timeout.parse::<u64>().ok().filter(|&v| v > 0);
            step.on_failure = self.step_on_failure;
        }
    }

    fn build_draft_definition(&self, cx: &AppContextWrapper<'_>) -> Result<WorkflowDefinition, String> {
        let name = self.name_input.read(cx.app).value().trim().to_string();
        let display_path_input = self.file_path_input.read(cx.app).value().trim().to_string();

        let (machine_opt, app_opt) = {
            let s = self.store.read(cx.app);
            let m = s
                .machines
                .iter()
                .find(|m| m.id == self.machine_id)
                .cloned();
            let a = self
                .application_id
                .as_ref()
                .and_then(|aid| s.applications.iter().find(|a| &a.id == aid).cloned());
            (m, a)
        };
        let machine = machine_opt.ok_or_else(|| "Target machine not found".to_string())?;

        let filename = if !display_path_input.is_empty() {
            std::path::Path::new(&display_path_input)
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| slugify_workflow_filename(&name))
        } else {
            slugify_workflow_filename(&name)
        };

        let (file_path, display_path) = workflow_paths(&machine, app_opt.as_ref(), &filename);
        let id = self.editing_workflow_id.clone().unwrap_or_else(|| match app_opt.as_ref() {
            Some(a) => format!("project:{}:{}", a.id, filename),
            None => format!("machine:{}:{}", machine.id, filename),
        });

        Ok(WorkflowDefinition {
            id,
            name,
            description: self.description.clone(),
            scope: self.scope,
            machine_id: self.machine_id.clone(),
            application_id: self.application_id.clone(),
            application_name: self.application_name.clone(),
            working_dir: self.working_dir.clone(),
            env_file: self.env_file.clone(),
            schedule: self.schedule.clone(),
            file_path,
            display_path,
            steps: self.steps.clone(),
        })
    }

    fn switch_to_yaml(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.commit_active_step_inputs(cx);
        let draft = match self.build_draft_definition(&AppContextWrapper { app: cx }) {
            Ok(d) => d,
            Err(_) => return,
        };
        if let Ok(yaml) = serialize_workflow_yaml(&draft) {
            self.suppress_yaml_sync = true;
            self.yaml_editor_state.update(cx, |ed, cx| {
                ed.set_value(yaml, window, cx);
            });
            self.suppress_yaml_sync = false;
            self.yaml_error = None;
        }
        self.editor_mode = WorkflowEditorMode::Yaml;
        cx.notify();
    }

    fn switch_to_gui(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self.yaml_editor_state.read(cx).value().to_string();
        let app_opt = {
            let s = self.store.read(cx);
            self.application_id
                .as_ref()
                .and_then(|aid| s.applications.iter().find(|a| &a.id == aid).cloned())
        };
        match parse_workflow_yaml(
            &raw,
            self.scope,
            &self.machine_id,
            app_opt.as_ref(),
            "workflow.yaml".to_string(),
            "workflow.yaml".to_string(),
        ) {
            Ok(parsed) => {
                self.yaml_error = None;
                self.suppress_path_sync = true;
                self.name_input.update(cx, |inp, cx| {
                    inp.set_value(parsed.name.clone(), window, cx);
                });
                self.suppress_path_sync = false;
                self.description = parsed.description;
                self.working_dir = parsed.working_dir;
                self.env_file = parsed.env_file;
                self.schedule = parsed.schedule;
                self.steps = parsed.steps;
                let next_idx = if self.steps.is_empty() { None } else { Some(0) };
                self.editing_step_index = None;
                self.select_step_for_edit(next_idx, window, cx);
                self.editor_mode = WorkflowEditorMode::Gui;
                cx.notify();
            }
            Err(e) => {
                self.yaml_error = Some(e.clone());
                AppStore::toast_error(e, window, cx);
                cx.notify();
            }
        }
    }

    fn add_step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editor_mode == WorkflowEditorMode::Yaml {
            self.switch_to_gui(window, cx);
            if self.editor_mode == WorkflowEditorMode::Yaml {
                return;
            }
        }
        self.commit_active_step_inputs(cx);
        self.steps.push(WorkflowStep {
            id: None,
            name: String::new(),
            run: String::new(),
            working_dir: None,
            env_file: None,
            timeout_secs: None,
            on_failure: OnFailurePolicy::Abort,
            needs: Vec::new(),
        });
        let new_idx = self.steps.len() - 1;
        self.select_step_for_edit(Some(new_idx), window, cx);
        cx.notify();
    }

    fn remove_step(&mut self, idx: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.commit_active_step_inputs(cx);
        if idx >= self.steps.len() {
            return;
        }
        self.steps.remove(idx);
        let next_edit = match self.editing_step_index {
            Some(cur) if cur == idx => None,
            Some(cur) if cur > idx => Some(cur - 1),
            other => other,
        };
        self.editing_step_index = None;
        self.select_step_for_edit(next_edit, window, cx);
        cx.notify();
    }

    fn move_step(&mut self, idx: usize, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        self.commit_active_step_inputs(cx);
        let new_idx = idx as isize + delta;
        if new_idx < 0 || (new_idx as usize) >= self.steps.len() {
            return;
        }
        let target = new_idx as usize;
        self.steps.swap(idx, target);
        self.editing_step_index = None;
        self.select_step_for_edit(Some(target), window, cx);
        cx.notify();
    }

    fn handle_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editor_mode == WorkflowEditorMode::Yaml {
            self.switch_to_gui(window, cx);
            if self.editor_mode == WorkflowEditorMode::Yaml {
                return;
            }
        } else {
            self.commit_active_step_inputs(cx);
        }

        let name = self.name_input.read(cx).value().trim().to_string();
        if name.is_empty() {
            AppStore::toast_error("Workflow name is required", window, cx);
            return;
        }
        if self.steps.is_empty() {
            AppStore::toast_error("Add at least one step to the workflow", window, cx);
            return;
        }
        for (i, st) in self.steps.iter().enumerate() {
            if st.name.trim().is_empty() || st.run.trim().is_empty() {
                AppStore::toast_error(
                    format!("Step {} requires a name and shell command", i + 1),
                    window,
                    cx,
                );
                self.select_step_for_edit(Some(i), window, cx);
                cx.notify();
                return;
            }
        }

        match self.build_draft_definition(&AppContextWrapper { app: cx }) {
            Ok(wf) => {
                self.store.update(cx, |s, cx| {
                    s.save_workflow(wf, window, cx);
                    s.close_workflow_editor(cx);
                });
            }
            Err(e) => {
                AppStore::toast_error(e, window, cx);
            }
        }
    }
}

struct AppContextWrapper<'a> {
    app: &'a gpui::App,
}

fn render_grip_dots(cx: &gpui::App) -> impl IntoElement {
    let pal = studio_palette(cx);
    let dot = || div().size(px(3.0)).rounded_full().bg(pal.outline);
    div()
        .flex()
        .flex_col()
        .gap(px(2.5))
        .flex_shrink_0()
        .child(div().flex().gap(px(2.5)).child(dot()).child(dot()))
        .child(div().flex().gap(px(2.5)).child(dot()).child(dot()))
        .child(div().flex().gap(px(2.5)).child(dot()).child(dot()))
}

impl Render for WorkflowEditorPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (open_nonce, save_nonce) = {
            let s = self.store.read(cx);
            (s.workflow_editor_open_nonce, s.workflow_editor_save_nonce)
        };

        if open_nonce != self.seen_open_nonce {
            self.seen_open_nonce = open_nonce;
            self.seen_save_nonce = save_nonce;
            self.load_from_store(window, cx);
        } else if save_nonce != self.seen_save_nonce {
            self.seen_save_nonce = save_nonce;
            self.handle_save(window, cx);
        }

        // Keep file path synced when creating new workflow & user hasn't edited path manually
        if self.editing_workflow_id.is_none() && !self.path_manually_edited {
            let expected = self.store.read(cx).workflow_editor_path_preview.clone();
            let current = self.file_path_input.read(cx).value().to_string();
            if !expected.is_empty() && expected != current {
                self.suppress_path_sync = true;
                self.file_path_input.update(cx, |inp, cx| {
                    inp.set_value(expected, window, cx);
                });
                self.suppress_path_sync = false;
            }
        }

        let pal = studio_palette(cx);
        let is_gui = self.editor_mode == WorkflowEditorMode::Gui;
        let is_valid_yaml = self.yaml_error.is_none();
        let step_count = self.steps.len();

        div()
            .id("workflow-editor-page")
            .size_full()
            .overflow_y_scrollbar()
            .px(DesignTokens::PAGE_PADDING)
            .py(DesignTokens::GAP_LG)
            .flex()
            .flex_col()
            .gap(DesignTokens::GAP_LG)
            // Card 1: Workflow Details
            .child(
                div()
                    .w_full()
                    .p_5()
                    .rounded(DesignTokens::RADIUS_LG)
                    .bg(pal.card)
                    .border_1()
                    .border_color(pal.outline_variant)
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.on_surface)
                                    .child("Workflow Details"),
                            )
                            .child(
                                div()
                                    .px_2p5()
                                    .py(px(3.0))
                                    .rounded_full()
                                    .bg(if is_valid_yaml {
                                        pal.success_container
                                    } else {
                                        pal.error_container
                                    })
                                    .text_color(if is_valid_yaml {
                                        pal.on_success_container
                                    } else {
                                        pal.on_error_container
                                    })
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .size(px(6.0))
                                            .rounded_full()
                                            .bg(if is_valid_yaml {
                                                pal.success
                                            } else {
                                                pal.error
                                            }),
                                    )
                                    .child(if is_valid_yaml {
                                        "Valid YAML"
                                    } else {
                                        "Invalid YAML"
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .gap_4()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(pal.on_surface_variant)
                                            .child("NAME"),
                                    )
                                    .child(AppInput::new(&self.name_input).small()),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(pal.on_surface_variant)
                                            .child("FILE PATH"),
                                    )
                                    .child(
                                        div()
                                            .font_family(cx.theme().mono_font_family.clone())
                                            .child(AppInput::new(&self.file_path_input).small()),
                                    ),
                            ),
                    ),
            )
            // Card 2: Steps
            .child(
                div()
                    .w_full()
                    .p_5()
                    .rounded(DesignTokens::RADIUS_LG)
                    .bg(pal.card)
                    .border_1()
                    .border_color(pal.outline_variant)
                    .flex()
                    .flex_col()
                    .gap_4()
                    // Steps header
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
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
                                            .child("Steps"),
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
                                            .child(step_count.to_string()),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    // GUI / YAML segmented toggle
                                    .child(
                                        div()
                                            .p(px(2.0))
                                            .rounded(DesignTokens::RADIUS_MD)
                                            .bg(pal.surface_container)
                                            .border_1()
                                            .border_color(pal.outline_variant)
                                            .flex()
                                            .items_center()
                                            .gap(px(2.0))
                                            .child(
                                                div()
                                                    .id("wfe-mode-gui")
                                                    .px_2p5()
                                                    .py_1()
                                                    .rounded(DesignTokens::RADIUS_SM)
                                                    .cursor_pointer()
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .when(is_gui, |d| {
                                                        d.bg(pal.card)
                                                            .shadow_xs()
                                                            .text_color(pal.on_surface)
                                                    })
                                                    .when(!is_gui, |d| {
                                                        d.text_color(pal.on_surface_variant)
                                                    })
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        if this.editor_mode
                                                            != WorkflowEditorMode::Gui
                                                        {
                                                            this.switch_to_gui(window, cx);
                                                        }
                                                    }))
                                                    .child("GUI"),
                                            )
                                            .child(
                                                div()
                                                    .id("wfe-mode-yaml")
                                                    .px_2p5()
                                                    .py_1()
                                                    .rounded(DesignTokens::RADIUS_SM)
                                                    .cursor_pointer()
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .when(!is_gui, |d| {
                                                        d.bg(pal.card)
                                                            .shadow_xs()
                                                            .text_color(pal.on_surface)
                                                    })
                                                    .when(is_gui, |d| {
                                                        d.text_color(pal.on_surface_variant)
                                                    })
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        if this.editor_mode
                                                            != WorkflowEditorMode::Yaml
                                                        {
                                                            this.switch_to_yaml(window, cx);
                                                        }
                                                    }))
                                                    .child("YAML"),
                                            ),
                                    )
                                    .child(
                                        AppButton::new("wfe-header-add-step")
                                            .label("Add Step")
                                            .icon(IconName::Plus)
                                            .outline()
                                            .small()
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.add_step(window, cx);
                                            })),
                                    ),
                            ),
                    )
                    // Steps body: GUI or YAML
                    .child(if is_gui {
                        let step_items: Vec<_> = self
                            .steps
                            .iter()
                            .enumerate()
                            .map(|(idx, step)| {
                                let is_expanded = self.editing_step_index == Some(idx);
                                if is_expanded {
                                    let policy_label = self.step_on_failure.label();
                                    let title = if step.name.trim().is_empty() {
                                        "New Step".to_string()
                                    } else {
                                        step.name.clone()
                                    };
                                    let can_up = idx > 0;
                                    let can_down = idx + 1 < step_count;

                                    div()
                                        .id(SharedString::from(format!("wfe-step-open-{}", idx)))
                                        .w_full()
                                        .p_4()
                                        .rounded(DesignTokens::RADIUS_MD)
                                        .bg(pal.card)
                                        .border_1()
                                        .border_color(pal.primary)
                                        .flex()
                                        .flex_col()
                                        .gap_3p5()
                                        // Step header row
                                        .child(
                                            div()
                                                .w_full()
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap_2p5()
                                                        .child(render_grip_dots(cx))
                                                        .child(
                                                            div()
                                                                .size(px(26.0))
                                                                .flex_shrink_0()
                                                                .rounded_full()
                                                                .bg(pal.primary)
                                                                .text_color(pal.on_primary)
                                                                .text_xs()
                                                                .font_weight(
                                                                    gpui::FontWeight::SEMIBOLD,
                                                                )
                                                                .flex()
                                                                .items_center()
                                                                .justify_center()
                                                                .child(format!("{}", idx + 1)),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_sm()
                                                                .font_weight(
                                                                    gpui::FontWeight::SEMIBOLD,
                                                                )
                                                                .text_color(pal.on_surface)
                                                                .child(title),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .gap_1()
                                                        .when(can_up, |d| {
                                                            d.child(
                                                                AppButton::new(
                                                                    SharedString::from(format!(
                                                                        "wfe-up-{}",
                                                                        idx
                                                                    )),
                                                                )
                                                                .icon(IconName::ChevronUp)
                                                                .ghost()
                                                                .xsmall()
                                                                .on_click(cx.listener(
                                                                    move |this, _, window, cx| {
                                                                        this.move_step(
                                                                            idx, -1, window, cx,
                                                                        );
                                                                    },
                                                                )),
                                                            )
                                                        })
                                                        .when(can_down, |d| {
                                                            d.child(
                                                                AppButton::new(
                                                                    SharedString::from(format!(
                                                                        "wfe-down-{}",
                                                                        idx
                                                                    )),
                                                                )
                                                                .icon(IconName::ChevronDown)
                                                                .ghost()
                                                                .xsmall()
                                                                .on_click(cx.listener(
                                                                    move |this, _, window, cx| {
                                                                        this.move_step(
                                                                            idx, 1, window, cx,
                                                                        );
                                                                    },
                                                                )),
                                                            )
                                                        })
                                                        .child(
                                                            AppButton::new(SharedString::from(
                                                                format!("wfe-del-open-{}", idx),
                                                            ))
                                                            .icon(IconName::Trash)
                                                            .ghost()
                                                            .xsmall()
                                                            .on_click(cx.listener(
                                                                move |this, _, window, cx| {
                                                                    this.remove_step(
                                                                        idx, window, cx,
                                                                    );
                                                                },
                                                            )),
                                                        ),
                                                ),
                                        )
                                        // Form row 1: Step Name, On Failure, Timeout
                                        .child(
                                            div()
                                                .w_full()
                                                .pl(px(34.0))
                                                .flex()
                                                .flex_row()
                                                .gap_3()
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .flex()
                                                        .flex_col()
                                                        .gap_1()
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(
                                                                    gpui::FontWeight::MEDIUM,
                                                                )
                                                                .text_color(pal.on_surface_variant)
                                                                .child("Step Name"),
                                                        )
                                                        .child(
                                                            AppInput::new(&self.step_name_input)
                                                                .small(),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .w(px(180.0))
                                                        .flex_shrink_0()
                                                        .flex()
                                                        .flex_col()
                                                        .gap_1()
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(
                                                                    gpui::FontWeight::MEDIUM,
                                                                )
                                                                .text_color(pal.on_surface_variant)
                                                                .child("On Failure"),
                                                        )
                                                        .child(
                                                            gpui_kit::component::button::Button::new("wfe-on-failure-dd")
                                                                .outline()
                                                                .small()
                                                                .w_full()
                                                                .label(policy_label)
                                                                .dropdown_menu({
                                                                    let entity = cx.entity().clone();
                                                                    move |menu, _, _| {
                                                                        let e1 = entity.clone();
                                                                        let e2 = entity.clone();
                                                                        menu.item(
                                                                            PopupMenuItem::new("abort")
                                                                                .on_click(move |_, _, cx| {
                                                                                    e1.update(cx, |this, cx| {
                                                                                        this.step_on_failure = OnFailurePolicy::Abort;
                                                                                        this.commit_active_step_inputs(cx);
                                                                                        cx.notify();
                                                                                    });
                                                                                }),
                                                                        )
                                                                        .item(
                                                                            PopupMenuItem::new("continue")
                                                                                .on_click(move |_, _, cx| {
                                                                                    e2.update(cx, |this, cx| {
                                                                                        this.step_on_failure = OnFailurePolicy::Continue;
                                                                                        this.commit_active_step_inputs(cx);
                                                                                        cx.notify();
                                                                                    });
                                                                                }),
                                                                        )
                                                                    }
                                                                }),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .w(px(140.0))
                                                        .flex_shrink_0()
                                                        .flex()
                                                        .flex_col()
                                                        .gap_1()
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(
                                                                    gpui::FontWeight::MEDIUM,
                                                                )
                                                                .text_color(pal.on_surface_variant)
                                                                .child("Timeout"),
                                                        )
                                                        .child(
                                                            AppInput::new(&self.step_timeout_input)
                                                                .small(),
                                                        ),
                                                ),
                                        )
                                        // Form row 2: Shell Command
                                        .child(
                                            div()
                                                .w_full()
                                                .pl(px(34.0))
                                                .flex()
                                                .flex_col()
                                                .gap_1()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(gpui::FontWeight::MEDIUM)
                                                        .text_color(pal.on_surface_variant)
                                                        .child("Shell Command"),
                                                )
                                                .child(
                                                    div()
                                                        .font_family(
                                                            cx.theme().mono_font_family.clone(),
                                                        )
                                                        .child(
                                                            AppInput::new(&self.step_cmd_input)
                                                                .small(),
                                                        ),
                                                ),
                                        )
                                        .into_any_element()
                                } else {
                                    // Collapsed step card
                                    let mut pills: Vec<String> = Vec::new();
                                    if step.on_failure == OnFailurePolicy::Continue {
                                        pills.push("on-failure: continue".to_string());
                                    }
                                    if !step.needs.is_empty() {
                                        pills.push(format!("needs: {}", step.needs.join(", ")));
                                    }
                                    if let Some(ref ef) = step.env_file {
                                        pills.push(format!("env: {}", ef));
                                    }
                                    if let Some(t) = step.timeout_secs {
                                        pills.push(format!("timeout: {}s", t));
                                    }

                                    div()
                                        .id(SharedString::from(format!("wfe-step-row-{}", idx)))
                                        .w_full()
                                        .p_3p5()
                                        .rounded(DesignTokens::RADIUS_MD)
                                        .bg(pal.surface)
                                        .border_1()
                                        .border_color(pal.outline_variant)
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(pal.card_hover))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.select_step_for_edit(Some(idx), window, cx);
                                            cx.notify();
                                        }))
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
                                                .child(render_grip_dots(cx))
                                                .child(
                                                    div()
                                                        .size(px(26.0))
                                                        .flex_shrink_0()
                                                        .rounded_full()
                                                        .bg(pal.tag_bg)
                                                        .text_color(pal.on_surface_variant)
                                                        .text_xs()
                                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .child(format!("{}", idx + 1)),
                                                )
                                                .child(
                                                    div()
                                                        .min_w_0()
                                                        .flex()
                                                        .flex_col()
                                                        .gap_1()
                                                        .child(
                                                            div()
                                                                .flex()
                                                                .items_center()
                                                                .gap_2()
                                                                .flex_wrap()
                                                                .child(
                                                                    div()
                                                                        .text_sm()
                                                                        .font_weight(
                                                                            gpui::FontWeight::SEMIBOLD,
                                                                        )
                                                                        .text_color(pal.on_surface)
                                                                        .child(
                                                                            if step
                                                                                .name
                                                                                .trim()
                                                                                .is_empty()
                                                                            {
                                                                                "Untitled Step"
                                                                                    .to_string()
                                                                            } else {
                                                                                step.name.clone()
                                                                            },
                                                                        ),
                                                                )
                                                                .children(pills.into_iter().map(
                                                                    |p| {
                                                                        div()
                                                                            .px_1p5()
                                                                            .py(px(1.0))
                                                                            .rounded(
                                                                                DesignTokens::RADIUS_SM,
                                                                            )
                                                                            .bg(pal.tag_bg)
                                                                            .child(
                                                                                mono_text(p, cx)
                                                                                    .text_size(px(
                                                                                        11.0,
                                                                                    ))
                                                                                    .text_color(
                                                                                        pal.on_surface_variant,
                                                                                    ),
                                                                            )
                                                                    },
                                                                )),
                                                        )
                                                        .child(
                                                            mono_text(step.run.clone(), cx)
                                                                .text_xs()
                                                                .text_color(pal.on_surface_variant)
                                                                .truncate(),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex_shrink_0()
                                                .flex()
                                                .items_center()
                                                .gap_1()
                                                .child(
                                                    AppButton::new(SharedString::from(format!(
                                                        "wfe-edit-{}",
                                                        idx
                                                    )))
                                                    .icon(IconName::Pencil)
                                                    .ghost()
                                                    .xsmall()
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            cx.stop_propagation();
                                                            this.select_step_for_edit(
                                                                Some(idx),
                                                                window,
                                                                cx,
                                                            );
                                                            cx.notify();
                                                        },
                                                    )),
                                                )
                                                .child(
                                                    AppButton::new(SharedString::from(format!(
                                                        "wfe-del-{}",
                                                        idx
                                                    )))
                                                    .icon(IconName::Trash)
                                                    .ghost()
                                                    .xsmall()
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            cx.stop_propagation();
                                                            this.remove_step(idx, window, cx);
                                                        },
                                                    )),
                                                ),
                                        )
                                        .into_any_element()
                                }
                            })
                            .collect();

                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .children(step_items)
                            .child(
                                div()
                                    .id("wfe-bottom-add-step")
                                    .w_full()
                                    .py_2p5()
                                    .rounded(DesignTokens::RADIUS_MD)
                                    .border_1()
                                    .border_dashed()
                                    .border_color(pal.outline_variant)
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(pal.card_hover))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(pal.on_surface_variant)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.add_step(window, cx);
                                    }))
                                    .child(
                                        Icon::new(IconName::Plus)
                                            .xsmall()
                                            .text_color(pal.on_surface_variant),
                                    )
                                    .child("Add Step"),
                            )
                            .into_any_element()
                    } else {
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .when_some(self.yaml_error.clone(), |el, err| {
                                el.child(
                                    div()
                                        .w_full()
                                        .px_3()
                                        .py_2()
                                        .rounded(DesignTokens::RADIUS_MD)
                                        .bg(pal.error_container)
                                        .border_1()
                                        .border_color(pal.error)
                                        .text_xs()
                                        .text_color(pal.on_error_container)
                                        .child(err),
                                )
                            })
                            .child(
                                div()
                                    .w_full()
                                    .h(px(420.0))
                                    .rounded(DesignTokens::RADIUS_MD)
                                    .overflow_hidden()
                                    .font_family(cx.theme().mono_font_family.clone())
                                    .child(Editor::new(&self.yaml_editor_state).h_full()),
                            )
                            .into_any_element()
                    }),
            )
    }
}
