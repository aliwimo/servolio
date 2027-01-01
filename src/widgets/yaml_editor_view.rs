use crate::app::{AppRoute, AppStore};
use crate::entities::{Application, Machine};
use crate::features::yaml_sync::{parse_yaml_commands, resolve_yaml_path};
use crate::shared::ssh::write_machine_file;
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{empty_state, mono_text, subtle_pill};
use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window,
    div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::{Editor, EditorState, InputEvent};
use gpui_kit::component::theme::ActiveTheme;

const DEFAULT_YAML_TEMPLATE: &str =
    "commands:\n  - name: Build\n    shell: echo \"Building...\"\n    description: Run build\n";

/// Inline YAML editor view embedded inside `ProjectDetailPage` with YAML syntax highlighting.
pub struct YamlEditorView {
    store: Entity<AppStore>,
    loaded_app_id: Option<String>,
    yaml_path: String,
    file_exists: bool,
    editor_state: Entity<EditorState>,
    _editor_sub: Subscription,
    suppress_dirty: bool,
    dirty: bool,
    error_msg: Option<String>,
    last_save_nonce: u64,
    last_reload_nonce: u64,
}

impl YamlEditorView {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let editor_state = cx.new(|cx| EditorState::new(window, cx).language("yaml"));
        let _editor_sub = cx.subscribe(&editor_state, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) && !this.suppress_dirty {
                this.set_dirty(true, cx);
                this.error_msg = None;
                cx.notify();
            }
        });

        let (last_save_nonce, last_reload_nonce) = {
            let s = store.read(cx);
            (s.yaml_save_nonce, s.yaml_reload_nonce)
        };

        Self {
            store,
            loaded_app_id: None,
            yaml_path: String::new(),
            file_exists: false,
            editor_state,
            _editor_sub,
            suppress_dirty: false,
            dirty: false,
            error_msg: None,
            last_save_nonce,
            last_reload_nonce,
        }
    }

    fn set_dirty(&mut self, dirty: bool, cx: &mut Context<Self>) {
        if self.dirty != dirty {
            self.dirty = dirty;
            self.store.update(cx, |s, cx| {
                s.yaml_dirty = dirty;
                cx.notify();
            });
        }
    }

    fn load_for_project(
        &mut self,
        machine: &Machine,
        app: &Application,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.loaded_app_id = Some(app.id.clone());
        let (yaml_path, content_opt) = resolve_yaml_path(machine, app);
        self.yaml_path = yaml_path;
        self.file_exists = content_opt.is_some();
        self.error_msg = None;

        let initial_content = content_opt.unwrap_or_else(|| DEFAULT_YAML_TEMPLATE.to_string());

        self.suppress_dirty = true;
        self.editor_state.update(cx, |ed, cx| {
            ed.set_value(initial_content, window, cx);
        });
        self.suppress_dirty = false;
        self.set_dirty(false, cx);
    }

    fn save(
        &mut self,
        machine: &Machine,
        app: &Application,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let content = self.editor_state.read(cx).value().to_string();
        match parse_yaml_commands(&content, &machine.id, app) {
            Ok(parsed_cmds) => {
                if let Err(e) = write_machine_file(machine, &self.yaml_path, &content) {
                    let msg = format!("Failed to write YAML: {}", e);
                    self.error_msg = Some(msg.clone());
                    AppStore::toast_error(msg, window, cx);
                    cx.notify();
                    return;
                }
                self.file_exists = true;
                self.error_msg = None;
                let app_id = app.id.clone();
                self.store.update(cx, |s, cx| {
                    s.apply_synced_yaml_commands(&app_id, parsed_cmds);
                    cx.notify();
                });
                self.set_dirty(false, cx);
                AppStore::toast_success("YAML saved and synced", window, cx);
                cx.notify();
            }
            Err(e) => {
                self.error_msg = Some(e.clone());
                AppStore::toast_error(e, window, cx);
                cx.notify();
            }
        }
    }
}

impl Render for YamlEditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);

        let (app_opt, machine_opt, save_nonce, reload_nonce) = {
            let s = self.store.read(cx);
            let app_id = match &s.route {
                AppRoute::ProjectDetail(id) => Some(id.clone()),
                _ => None,
            };
            let app = app_id.and_then(|id| s.applications.iter().find(|a| a.id == id).cloned());
            let machine = app
                .as_ref()
                .and_then(|a| s.machines.iter().find(|m| m.id == a.machine_id).cloned());
            (app, machine, s.yaml_save_nonce, s.yaml_reload_nonce)
        };

        let (Some(app), Some(machine)) = (app_opt, machine_opt) else {
            return empty_state(
                "No project selected",
                "Select a project to view and edit its YAML configuration.",
                IconName::FileText,
                cx,
            )
            .into_any_element();
        };

        if self.loaded_app_id.as_deref() != Some(app.id.as_str()) {
            self.load_for_project(&machine, &app, window, cx);
        }

        if reload_nonce != self.last_reload_nonce {
            self.last_reload_nonce = reload_nonce;
            self.load_for_project(&machine, &app, window, cx);
            AppStore::toast_success("YAML reloaded from disk", window, cx);
        }

        if save_nonce != self.last_save_nonce {
            self.last_save_nonce = save_nonce;
            self.save(&machine, &app, window, cx);
        }

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(DesignTokens::GAP_SM)
            // File metadata bar
            .child(
                div()
                    .w_full()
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
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                Icon::new(IconName::FileText)
                                    .xsmall()
                                    .text_color(pal.text_accent),
                            )
                            .child(
                                mono_text(self.yaml_path.clone(), cx)
                                    .text_xs()
                                    .text_color(pal.on_surface),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(!self.file_exists, |d| {
                                d.child(subtle_pill("New file (unsaved)", cx))
                            })
                            .when(self.dirty, |d| d.child(subtle_pill("Modified", cx)))
                            .child(subtle_pill("YAML", cx)),
                    ),
            )
            // Error banner if parse/write fails
            .when_some(self.error_msg.clone(), |el, err| {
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
            // Syntax-highlighted YAML editor
            .child(
                div()
                    .w_full()
                    .h(px(520.0))
                    .rounded(DesignTokens::RADIUS_MD)
                    .overflow_hidden()
                    .font_family(cx.theme().mono_font_family.clone())
                    .child(Editor::new(&self.editor_state).h(px(520.0))),
            )
            .into_any_element()
    }
}
