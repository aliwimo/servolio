use crate::app::AppStore;
use crate::entities::{Application, EnvEditorMode, EnvEntry, EnvFileMeta, Machine};
use crate::features::env_ops::{
    format_relative_time, is_secret_key, list_env_files, parse_env_content, read_env_file,
    serialize_env_entries, write_env_file,
};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{AppButton, AppInput, empty_state, grouped_list_card, mono_text};
use crate::widgets::new_env_dialog::open_new_env_dialog;
use gpui::{
    AppContext, ClipboardItem, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::{Editor, EditorState, InputEvent, InputState};
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};
use std::collections::HashSet;
use std::rc::Rc;
use uuid::Uuid;

struct EnvRowWidgets {
    id: String,
    key_input: Entity<InputState>,
    val_input: Entity<InputState>,
    is_secret: bool,
    _key_sub: gpui::Subscription,
    _val_sub: gpui::Subscription,
}

/// Interactive `.env` file manager embedded in `ProjectDetailPage`.
pub struct EnvManagerView {
    store: Entity<AppStore>,
    loaded_app_id: Option<String>,
    files: Vec<EnvFileMeta>,
    selected_path: Option<String>,
    editor_mode: EnvEditorMode,
    reveal_all: bool,
    revealed_rows: HashSet<String>,
    filter_input: Entity<InputState>,
    rows: Vec<EnvRowWidgets>,
    raw_textarea: Entity<EditorState>,
    dirty: bool,
    error_msg: Option<String>,
    last_save_nonce: u64,
    last_new_file_nonce: u64,
}

impl EnvManagerView {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter_input = cx.new(|cx| InputState::new(window, cx).placeholder("Filter keys..."));
        let raw_textarea = cx.new(|cx| EditorState::new(window, cx).language("bash"));
        let (last_save_nonce, last_new_file_nonce) = {
            let s = store.read(cx);
            (s.env_save_nonce, s.env_new_file_nonce)
        };

        Self {
            store,
            loaded_app_id: None,
            files: Vec::new(),
            selected_path: None,
            editor_mode: EnvEditorMode::KeyValue,
            reveal_all: false,
            revealed_rows: HashSet::new(),
            filter_input,
            rows: Vec::new(),
            raw_textarea,
            dirty: false,
            error_msg: None,
            last_save_nonce,
            last_new_file_nonce,
        }
    }

    pub fn reload_project(
        &mut self,
        machine: &Machine,
        app: &Application,
        select_path: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.loaded_app_id = Some(app.id.clone());
        self.error_msg = None;

        match list_env_files(machine, &app.path) {
            Ok(files) => {
                let count = files.len();
                self.files = files;
                self.store.update(cx, |s, _| {
                    s.env_file_count = count;
                });

                let next_path = select_path
                    .filter(|p| self.files.iter().any(|f| &f.full_path == p))
                    .or_else(|| {
                        self.selected_path
                            .as_ref()
                            .filter(|p| self.files.iter().any(|f| &f.full_path == *p))
                            .cloned()
                    })
                    .or_else(|| self.files.first().map(|f| f.full_path.clone()));

                if let Some(path) = next_path {
                    self.load_file(machine, &path, window, cx);
                } else {
                    self.selected_path = None;
                    self.rows.clear();
                    self.raw_textarea
                        .update(cx, |t, cx| t.set_value(String::new(), window, cx));
                    self.set_dirty(false, cx);
                }
            }
            Err(e) => {
                self.files.clear();
                self.selected_path = None;
                self.rows.clear();
                self.error_msg = Some(e);
                self.store.update(cx, |s, _| {
                    s.env_file_count = 0;
                    s.env_dirty = false;
                });
            }
        }
    }

    fn load_file(
        &mut self,
        machine: &Machine,
        path: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_path = Some(path.to_string());
        self.revealed_rows.clear();
        self.error_msg = None;

        match read_env_file(machine, path) {
            Ok(content) => {
                self.raw_textarea
                    .update(cx, |t, cx| t.set_value(content.clone(), window, cx));
                let entries = parse_env_content(&content);
                self.rebuild_rows(entries, window, cx);
                self.set_dirty(false, cx);
            }
            Err(e) => {
                self.rows.clear();
                self.error_msg = Some(e);
                self.set_dirty(false, cx);
            }
        }
    }

    fn rebuild_rows(
        &mut self,
        entries: Vec<EnvEntry>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.rows = entries
            .into_iter()
            .map(|entry| self.make_row_widget(entry, window, cx))
            .collect();
    }

    fn make_row_widget(
        &self,
        entry: EnvEntry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> EnvRowWidgets {
        let masked = entry.is_secret && !self.reveal_all && !self.revealed_rows.contains(&entry.id);
        let key_val = entry.key.clone();
        let val_val = entry.value.clone();

        let key_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("KEY_NAME");
            s.set_value(key_val, window, cx);
            s
        });
        let val_input = cx.new(|cx| {
            let mut s = InputState::new(window, cx)
                .placeholder("value")
                .masked(masked);
            s.set_value(val_val, window, cx);
            s
        });

        let row_id = entry.id.clone();
        let val_for_sub = val_input.clone();
        let _key_sub = cx.subscribe_in(
            &key_input,
            window,
            move |this, key_ent, ev: &InputEvent, window, cx| {
                if matches!(ev, InputEvent::Change) {
                    let new_key = key_ent.read(cx).value().to_string();
                    let secret = is_secret_key(&new_key);
                    if let Some(row) = this.rows.iter_mut().find(|r| r.id == row_id) {
                        if row.is_secret != secret {
                            row.is_secret = secret;
                            let should_mask = secret
                                && !this.reveal_all
                                && !this.revealed_rows.contains(&row.id);
                            val_for_sub.update(cx, |v, cx| {
                                v.set_masked(should_mask, window, cx);
                            });
                        }
                    }
                    this.set_dirty(true, cx);
                }
            },
        );

        let _val_sub = cx.subscribe(&val_input, |this, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                this.set_dirty(true, cx);
            }
        });

        EnvRowWidgets {
            id: entry.id,
            key_input,
            val_input,
            is_secret: entry.is_secret,
            _key_sub,
            _val_sub,
        }
    }

    fn set_dirty(&mut self, dirty: bool, cx: &mut Context<Self>) {
        if self.dirty != dirty {
            self.dirty = dirty;
            self.store.update(cx, |s, cx| {
                s.env_dirty = dirty;
                cx.notify();
            });
        }
    }

    fn collect_entries(&self, cx: &Context<Self>) -> Vec<EnvEntry> {
        self.rows
            .iter()
            .map(|r| {
                let key = r.key_input.read(cx).value().to_string();
                let value = r.val_input.read(cx).value().to_string();
                EnvEntry {
                    id: r.id.clone(),
                    is_secret: is_secret_key(&key),
                    key,
                    value,
                }
            })
            .collect()
    }

    fn switch_mode(&mut self, mode: EnvEditorMode, window: &mut Window, cx: &mut Context<Self>) {
        if self.editor_mode == mode {
            return;
        }
        match mode {
            EnvEditorMode::Raw => {
                let entries = self.collect_entries(cx);
                let text = serialize_env_entries(&entries);
                self.raw_textarea
                    .update(cx, |t, cx| t.set_value(text, window, cx));
            }
            EnvEditorMode::KeyValue => {
                let raw = self.raw_textarea.read(cx).value().to_string();
                let entries = parse_env_content(&raw);
                self.rebuild_rows(entries, window, cx);
            }
        }
        self.editor_mode = mode;
        cx.notify();
    }

    fn toggle_reveal_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reveal_all = !self.reveal_all;
        for row in &self.rows {
            let should_mask =
                row.is_secret && !self.reveal_all && !self.revealed_rows.contains(&row.id);
            row.val_input.update(cx, |v, cx| {
                v.set_masked(should_mask, window, cx);
            });
        }
        cx.notify();
    }

    fn toggle_row_reveal(&mut self, row_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.revealed_rows.contains(row_id) {
            self.revealed_rows.remove(row_id);
        } else {
            self.revealed_rows.insert(row_id.to_string());
        }
        if let Some(row) = self.rows.iter().find(|r| r.id == row_id) {
            let should_mask =
                row.is_secret && !self.reveal_all && !self.revealed_rows.contains(row_id);
            row.val_input.update(cx, |v, cx| {
                v.set_masked(should_mask, window, cx);
            });
        }
        cx.notify();
    }

    fn add_variable(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editor_mode == EnvEditorMode::Raw {
            self.switch_mode(EnvEditorMode::KeyValue, window, cx);
        }
        let entry = EnvEntry {
            id: Uuid::new_v4().to_string(),
            key: String::new(),
            value: String::new(),
            is_secret: false,
        };
        let widget = self.make_row_widget(entry, window, cx);
        self.rows.push(widget);
        self.set_dirty(true, cx);
        cx.notify();
    }

    fn delete_row(&mut self, row_id: &str, cx: &mut Context<Self>) {
        self.rows.retain(|r| r.id != row_id);
        self.revealed_rows.remove(row_id);
        self.set_dirty(true, cx);
        cx.notify();
    }

    fn save_current(
        &mut self,
        machine: &Machine,
        app: &Application,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = self.selected_path.clone() else {
            AppStore::toast_error("No .env file selected.", window, cx);
            return;
        };

        let content = match self.editor_mode {
            EnvEditorMode::KeyValue => {
                let entries = self.collect_entries(cx);
                let text = serialize_env_entries(&entries);
                self.raw_textarea
                    .update(cx, |t, cx| t.set_value(text.clone(), window, cx));
                text
            }
            EnvEditorMode::Raw => {
                let text = self.raw_textarea.read(cx).value().to_string();
                let entries = parse_env_content(&text);
                self.rebuild_rows(entries, window, cx);
                text
            }
        };

        match write_env_file(machine, &path, &content) {
            Ok(()) => {
                self.set_dirty(false, cx);
                let filename = self
                    .files
                    .iter()
                    .find(|f| f.full_path == path)
                    .map(|f| f.filename.clone())
                    .unwrap_or_else(|| ".env".to_string());
                AppStore::toast_success(format!("Saved {}", filename), window, cx);
                self.reload_project(machine, app, Some(path), window, cx);
            }
            Err(e) => {
                AppStore::toast_error(format!("Failed to save .env: {}", e), window, cx);
            }
        }
    }

    fn format_display_path(full_path: &str) -> String {
        if let Some(home) = dirs::home_dir() {
            let home_str = home.to_string_lossy();
            if let Some(rest) = full_path.strip_prefix(home_str.as_ref()) {
                if rest.starts_with('/') || rest.starts_with('\\') {
                    return format!("~{}", rest);
                }
            }
        }
        full_path.to_string()
    }
}

impl Render for EnvManagerView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);
        let (machine_opt, app_opt, save_nonce, new_file_nonce) = {
            let s = self.store.read(cx);
            (
                s.selected_machine().cloned(),
                s.selected_application().cloned(),
                s.env_save_nonce,
                s.env_new_file_nonce,
            )
        };

        let (Some(machine), Some(app)) = (machine_opt, app_opt) else {
            return div().into_any_element();
        };

        // Reload when switching projects
        if self.loaded_app_id.as_deref() != Some(app.id.as_str()) {
            self.reload_project(&machine, &app, None, window, cx);
        }

        // React to top-bar Save Changes click
        if save_nonce != self.last_save_nonce {
            self.last_save_nonce = save_nonce;
            self.save_current(&machine, &app, window, cx);
        }

        // React to top-bar New .env File click
        if new_file_nonce != self.last_new_file_nonce {
            self.last_new_file_nonce = new_file_nonce;
            let this_entity = cx.entity().clone();
            let m_c = machine.clone();
            let a_c = app.clone();
            let on_created: Rc<dyn Fn(String, &mut Window, &mut gpui::App)> =
                Rc::new(move |new_path, win, cx| {
                    this_entity.update(cx, |view, cx| {
                        view.reload_project(&m_c, &a_c, Some(new_path), win, cx);
                    });
                });
            open_new_env_dialog(machine.clone(), app.clone(), on_created, window, cx);
        }

        let query = self.filter_input.read(cx).value().trim().to_lowercase();
        let selected_meta = self
            .selected_path
            .as_ref()
            .and_then(|p| self.files.iter().find(|f| &f.full_path == p))
            .cloned();

        let mono_font = cx.theme().mono_font_family.clone();

        div()
            .flex()
            .flex_col()
            .gap(DesignTokens::GAP_MD)
            // Error banner if any
            .when_some(self.error_msg.clone(), |el, err| {
                el.child(
                    div()
                        .px_3()
                        .py_2()
                        .rounded(DesignTokens::RADIUS_MD)
                        .bg(pal.error_container)
                        .text_color(pal.on_error_container)
                        .text_xs()
                        .child(err),
                )
            })
            // Empty state when no .env files exist
            .when(self.files.is_empty() && self.error_msg.is_none(), |el| {
                el.child(empty_state(
                    "No .env files detected",
                    "Click 'New .env File' in the top bar to create your first environment file for this project.",
                    IconName::FileText,
                    cx,
                ))
            })
            // File selector cards + Toolbar + Editor
            .when(!self.files.is_empty(), |el| {
                let files_clone = self.files.clone();
                let selected_path_clone = self.selected_path.clone();
                let machine_for_cards = machine.clone();

                el
                    // 1. Horizontal file cards
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(DesignTokens::GAP_SM)
                            .children(files_clone.into_iter().enumerate().map(|(idx, f)| {
                                let is_selected = selected_path_clone.as_deref() == Some(f.full_path.as_str());
                                let path_click = f.full_path.clone();
                                let m_click = machine_for_cards.clone();

                                div()
                                    .id(("env-file-card", idx))
                                    .min_w(px(180.0))
                                    .flex_1()
                                    .px_3p5()
                                    .py_2p5()
                                    .rounded(DesignTokens::RADIUS_DEFAULT)
                                    .bg(if is_selected { pal.card } else { pal.surface_low })
                                    .border_1()
                                    .border_color(if is_selected {
                                        pal.primary
                                    } else {
                                        pal.outline_variant
                                    })
                                    .cursor_pointer()
                                    .hover(move |s| {
                                        if is_selected {
                                            s
                                        } else {
                                            s.bg(pal.card)
                                        }
                                    })
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.load_file(&m_click, &path_click, window, cx);
                                        cx.notify();
                                    }))
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .child(
                                                mono_text(f.filename.clone(), cx)
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(pal.on_surface)
                                                    .truncate(),
                                            )
                                            .when(f.is_active, |d| {
                                                d.child(
                                                    div()
                                                        .px_1p5()
                                                        .py(px(1.0))
                                                        .rounded(DesignTokens::RADIUS_PILL)
                                                        .bg(pal.success_container)
                                                        .text_color(pal.on_success_container)
                                                        .text_size(px(10.0))
                                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                                        .child("Active"),
                                                )
                                            })
                                            .when(!f.is_active && f.is_sensitive, |d| {
                                                d.child(
                                                    Icon::new(IconName::ShieldAlert)
                                                        .xsmall()
                                                        .text_color(pal.warning),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(pal.on_surface_variant)
                                            .child(format!(
                                                "{} variables · {}",
                                                f.variable_count,
                                                f.status.label()
                                            )),
                                    )
                            })),
                    )
                    // 2. Toolbar: Filter + Reveal All | Key-Value / Raw + Add Variable
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div().w(px(220.0)).child(
                                            AppInput::new(&self.filter_input)
                                                .prefix(
                                                    Icon::new(IconName::Search)
                                                        .xsmall()
                                                        .text_color(pal.on_surface_variant),
                                                )
                                                .cleanable(true),
                                        ),
                                    )
                                    .child(
                                        AppButton::new("env-reveal-all")
                                            .outline()
                                            .small()
                                            .icon(if self.reveal_all {
                                                IconName::EyeOff
                                            } else {
                                                IconName::Eye
                                            })
                                            .label(if self.reveal_all {
                                                "Hide Secrets"
                                            } else {
                                                "Reveal All"
                                            })
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.toggle_reveal_all(window, cx);
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    // Key-Value | Raw segmented toggle
                                    .child(
                                        div()
                                            .p(px(2.0))
                                            .rounded(DesignTokens::RADIUS_MD)
                                            .bg(pal.surface_container)
                                            .flex()
                                            .items_center()
                                            .gap(px(2.0))
                                            .child(
                                                div()
                                                    .id("env-mode-kv")
                                                    .px_2p5()
                                                    .py(px(3.0))
                                                    .rounded(DesignTokens::RADIUS_SM)
                                                    .cursor_pointer()
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .when(self.editor_mode == EnvEditorMode::KeyValue, |d| {
                                                        d.bg(pal.card).text_color(pal.on_surface)
                                                    })
                                                    .when(self.editor_mode != EnvEditorMode::KeyValue, |d| {
                                                        d.text_color(pal.on_surface_variant)
                                                    })
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.switch_mode(EnvEditorMode::KeyValue, window, cx);
                                                    }))
                                                    .child("Key-Value"),
                                            )
                                            .child(
                                                div()
                                                    .id("env-mode-raw")
                                                    .px_2p5()
                                                    .py(px(3.0))
                                                    .rounded(DesignTokens::RADIUS_SM)
                                                    .cursor_pointer()
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .when(self.editor_mode == EnvEditorMode::Raw, |d| {
                                                        d.bg(pal.card).text_color(pal.on_surface)
                                                    })
                                                    .when(self.editor_mode != EnvEditorMode::Raw, |d| {
                                                        d.text_color(pal.on_surface_variant)
                                                    })
                                                    .on_click(cx.listener(|this, _, window, cx| {
                                                        this.switch_mode(EnvEditorMode::Raw, window, cx);
                                                    }))
                                                    .child("Raw"),
                                            ),
                                    )
                                    .child(
                                        AppButton::new("env-add-var")
                                            .outline()
                                            .small()
                                            .icon(IconName::Plus)
                                            .label("Add Variable")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.add_variable(window, cx);
                                            })),
                                    ),
                            ),
                    )
                    // 3. Editor grouped card
                    .child(
                        grouped_list_card(cx)
                            // File path header bar
                            .child(
                                div()
                                    .px_4()
                                    .py_2p5()
                                    .bg(pal.surface_low)
                                    .border_b_1()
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
                                            .child(
                                                mono_text(
                                                    selected_meta
                                                        .as_ref()
                                                        .map(|m| Self::format_display_path(&m.full_path))
                                                        .unwrap_or_default(),
                                                    cx,
                                                )
                                                .text_xs()
                                                .text_color(pal.on_surface_variant)
                                                .truncate(),
                                            )
                                            .child(
                                                div()
                                                    .px_1p5()
                                                    .py(px(1.0))
                                                    .rounded(DesignTokens::RADIUS_SM)
                                                    .bg(pal.tag_bg)
                                                    .text_size(px(10.0))
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(pal.on_surface_variant)
                                                    .child("UTF-8"),
                                            )
                                            .when(self.dirty, |d| {
                                                d.child(
                                                    div()
                                                        .px_1p5()
                                                        .py(px(1.0))
                                                        .rounded(DesignTokens::RADIUS_SM)
                                                        .bg(pal.warning_container)
                                                        .text_size(px(10.0))
                                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                                        .text_color(pal.on_warning_container)
                                                        .child("Unsaved"),
                                                )
                                            }),
                                    )
                                    .when_some(
                                        selected_meta.as_ref().and_then(|m| m.modified_secs_ago),
                                        |d, secs| {
                                            d.child(
                                                div()
                                                    .text_xs()
                                                    .text_color(pal.on_surface_variant)
                                                    .child(format!(
                                                        "Last edited {}",
                                                        format_relative_time(secs)
                                                    )),
                                            )
                                        },
                                    ),
                            )
                            // Editor body: Key-Value rows or Raw textarea
                            .when(self.editor_mode == EnvEditorMode::Raw, |card| {
                                card.child(
                                    div()
                                        .p_3()
                                        .min_h(px(360.0))
                                        .font_family(mono_font.clone())
                                        .child(Editor::new(&self.raw_textarea).h(px(360.0))),
                                )
                            })
                            .when(self.editor_mode == EnvEditorMode::KeyValue, |card| {
                                let visible_indices: Vec<usize> = self
                                    .rows
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, r)| {
                                        if query.is_empty() {
                                            return true;
                                        }
                                        let k = r.key_input.read(cx).value().to_lowercase();
                                        let v = r.val_input.read(cx).value().to_lowercase();
                                        k.contains(&query) || (!r.is_secret && v.contains(&query))
                                    })
                                    .map(|(i, _)| i)
                                    .collect();

                                if visible_indices.is_empty() {
                                    card.child(
                                        div()
                                            .py_8()
                                            .px_4()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_xs()
                                            .text_color(pal.on_surface_variant)
                                            .child(if self.rows.is_empty() {
                                                "This file has no variables yet. Click '+ Add Variable' to add one."
                                            } else {
                                                "No variables match your filter."
                                            }),
                                    )
                                } else {
                                    card.children(visible_indices.into_iter().enumerate().map(
                                        |(pos, idx)| {
                                            let row = &self.rows[idx];
                                            let row_id_eye = row.id.clone();
                                            let row_id_del = row.id.clone();
                                            let val_for_copy = row.val_input.clone();
                                            let key_for_copy = row.key_input.clone();
                                            let is_revealed = self.reveal_all
                                                || self.revealed_rows.contains(&row.id);

                                            div()
                                                .px_4()
                                                .py_2()
                                                .when(pos > 0, |d| {
                                                    d.border_t_1().border_color(pal.outline_variant)
                                                })
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                // Key input
                                                .child(
                                                    div()
                                                        .w(px(240.0))
                                                        .flex_shrink_0()
                                                        .font_family(mono_font.clone())
                                                        .child(AppInput::new(&row.key_input).sm()),
                                                )
                                                // Value input
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .font_family(mono_font.clone())
                                                        .child(AppInput::new(&row.val_input).sm()),
                                                )
                                                // Per-row reveal toggle (only for secret keys)
                                                .when(row.is_secret, |d| {
                                                    d.child(
                                                        AppButton::new(("env-eye", idx))
                                                            .ghost()
                                                            .xsmall()
                                                            .icon_only()
                                                            .icon(if is_revealed {
                                                                IconName::EyeOff
                                                            } else {
                                                                IconName::Eye
                                                            })
                                                            .tooltip(if is_revealed {
                                                                "Hide value"
                                                            } else {
                                                                "Reveal value"
                                                            })
                                                            .on_click(cx.listener(
                                                                move |this, _, window, cx| {
                                                                    this.toggle_row_reveal(
                                                                        &row_id_eye,
                                                                        window,
                                                                        cx,
                                                                    );
                                                                },
                                                            )),
                                                    )
                                                })
                                                // Copy value button
                                                .child(
                                                    AppButton::new(("env-copy", idx))
                                                        .ghost()
                                                        .xsmall()
                                                        .icon_only()
                                                        .icon(IconName::Copy)
                                                        .tooltip("Copy value")
                                                        .on_click(move |_, window, cx| {
                                                            let k = key_for_copy
                                                                .read(cx)
                                                                .value()
                                                                .to_string();
                                                            let v = val_for_copy
                                                                .read(cx)
                                                                .value()
                                                                .to_string();
                                                            cx.write_to_clipboard(
                                                                ClipboardItem::new_string(v),
                                                            );
                                                            let label = if k.is_empty() {
                                                                "Value copied".to_string()
                                                            } else {
                                                                format!("Copied {}", k)
                                                            };
                                                            AppStore::toast_success(
                                                                label, window, cx,
                                                            );
                                                        }),
                                                )
                                                // Delete row button
                                                .child(
                                                    AppButton::new(("env-del", idx))
                                                        .ghost()
                                                        .xsmall()
                                                        .icon_only()
                                                        .icon(IconName::Trash)
                                                        .tooltip("Remove variable")
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                this.delete_row(&row_id_del, cx);
                                                            },
                                                        )),
                                                )
                                        },
                                    ))
                                }
                            }),
                    )
            })
            .into_any_element()
    }
}
