use crate::app::AppStore;
use crate::entities::{CommandItem, CommandScope};
use crate::shared::theme::DesignTokens;
use crate::ui::form_field;
use crate::ui::AppInput;
use crate::ui::AppButton;
use chrono::Utc;
use gpui::{App, AppContext, Entity, Focusable, ParentElement, Styled, Window, div};
use gpui_kit::component::{Sizable, WindowExt};
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::theme::ActiveTheme;
use std::cell::Cell;
use std::rc::Rc;

pub fn open_command_dialog(
    store: Entity<AppStore>,
    editing: Option<CommandItem>,
    default_scope: CommandScope,
    default_machine_id: Option<String>,
    default_app_id: Option<String>,
    default_dir: Option<String>,
    window: &mut Window,
    cx: &mut App,
) {
    let is_edit = editing.is_some();
    let existing_id = editing.as_ref().map(|c| c.id.clone());
    let existing_created = editing.as_ref().map(|c| c.created_at.clone());
    let existing_from_yaml = editing.as_ref().map(|c| c.from_yaml).unwrap_or(false);
    let existing_script = editing.as_ref().and_then(|c| c.script_path.clone());

    let name_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("Build & Test");
        if let Some(ref c) = editing {
            s.set_value(c.name.clone(), window, cx);
        }
        s
    });
    let cmd_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("cargo test --workspace");
        if let Some(ref c) = editing {
            s.set_value(c.command.clone(), window, cx);
        }
        s
    });
    let desc_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("Optional description");
        if let Some(ref c) = editing {
            if let Some(ref d) = c.description {
                s.set_value(d.clone(), window, cx);
            }
        }
        s
    });
    let dir_input = cx.new(|cx| {
        let val = editing
            .as_ref()
            .and_then(|c| c.working_dir.clone())
            .or(default_dir)
            .unwrap_or_default();
        let mut s = InputState::new(window, cx).placeholder("Working directory (optional)");
        s.set_value(val, window, cx);
        s
    });
    let timeout_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("e.g. 60 (optional)");
        if let Some(ref c) = editing {
            if let Some(t) = c.timeout_secs {
                s.set_value(t.to_string(), window, cx);
            }
        }
        s
    });
    let tags_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("deploy, build, test");
        if let Some(ref c) = editing {
            s.set_value(c.tags.join(", "), window, cx);
        }
        s
    });

    let scope_state = cx.new(|_| {
        editing
            .as_ref()
            .map(|c| c.scope)
            .unwrap_or(default_scope)
    });
    let confirm_state = cx.new(|_| {
        editing
            .as_ref()
            .map(|c| c.require_confirmation)
            .unwrap_or(false)
    });

    let initial_focus = Rc::new(Cell::new(true));

    window.open_dialog(cx, move |dialog, window, cx| {
        if initial_focus.replace(false) {
            name_input.focus_handle(cx).focus(window, cx);
        }

        let cur_scope = *scope_state.read(cx);
        let cur_confirm = *confirm_state.read(cx);

        let store_save = store.clone();
        let name_in = name_input.clone();
        let cmd_in = cmd_input.clone();
        let desc_in = desc_input.clone();
        let dir_in = dir_input.clone();
        let timeout_in = timeout_input.clone();
        let tags_in = tags_input.clone();
        let scope_st = scope_state.clone();
        let confirm_st = confirm_state.clone();
        let existing_id = existing_id.clone();
        let existing_created = existing_created.clone();
        let existing_script = existing_script.clone();
        let default_machine_id = default_machine_id.clone();
        let default_app_id = default_app_id.clone();

        dialog
            .title(if is_edit { "Edit Command" } else { "New Command" })
            .w(DesignTokens::DIALOG_WIDTH_SM)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(form_field("Name", AppInput::new(&name_input), cx))
                    .child(
                        div()
                            .font_family(cx.theme().mono_font_family.clone())
                            .child(form_field("Shell Command", AppInput::new(&cmd_input), cx)),
                    )
                    .child(form_field("Description", AppInput::new(&desc_input), cx))
                    .child(form_field(
                        "Scope",
                        div()
                            .flex()
                            .gap_2()
                            .child({
                                let st = scope_state.clone();
                                let b = AppButton::new("scope-global")
                                    .small()
                                    .label("Global")
                                    .tooltip("Available on all machines and projects");
                                if cur_scope == CommandScope::Global { b.primary() } else { b.outline() }
                                    .on_click(move |_, _, cx| {
                                        st.update(cx, |s, cx| { *s = CommandScope::Global; cx.notify(); });
                                    })
                            })
                            .child({
                                let st = scope_state.clone();
                                let b = AppButton::new("scope-machine")
                                    .small()
                                    .label("Machine")
                                    .tooltip("Available on the selected machine");
                                if cur_scope == CommandScope::Machine { b.primary() } else { b.outline() }
                                    .on_click(move |_, _, cx| {
                                        st.update(cx, |s, cx| { *s = CommandScope::Machine; cx.notify(); });
                                    })
                            })
                            .child({
                                let st = scope_state.clone();
                                let b = AppButton::new("scope-project")
                                    .small()
                                    .label("Project")
                                    .tooltip("Available only in the selected project");
                                if cur_scope == CommandScope::Project { b.primary() } else { b.outline() }
                                    .on_click(move |_, _, cx| {
                                        st.update(cx, |s, cx| { *s = CommandScope::Project; cx.notify(); });
                                    })
                            }),
                        cx,
                    ))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .font_family(cx.theme().mono_font_family.clone())
                                    .child(form_field("Working Directory", AppInput::new(&dir_input), cx)),
                            )
                            .child(
                                div()
                                    .w(DesignTokens::CONTROL_HEIGHT * 4.5)
                                    .child(form_field("Timeout (secs)", AppInput::new(&timeout_input), cx)),
                            ),
                    )
                    .child(form_field("Tags (comma-separated)", AppInput::new(&tags_input), cx))
                    .child(
                        Switch::new("cmd-confirm")
                            .checked(cur_confirm)
                            .label("Require confirmation before running")
                            .on_click({
                                let st = confirm_state.clone();
                                move |checked, _, cx| {
                                    st.update(cx, |v, cx| { *v = *checked; cx.notify(); });
                                }
                            }),
                    ),
            )
            .footer(
                div()
                    .w_full()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        AppButton::new("cancel-cmd")
                            .label("Cancel")
                            .small()
                            .outline()
                            .tooltip("Discard changes and close")
                            .on_click(|_, window, cx| {
                                window.close_dialog(cx);
                            }),
                    )
                    .child(
                        AppButton::new("save-cmd")
                            .label("Save Command")
                            .small()
                            .primary()
                            .tooltip("Save command")
                            .on_click(move |_, window, cx| {
                                let name = name_in.read(cx).value().trim().to_string();
                                let command = cmd_in.read(cx).value().trim().to_string();
                                if name.is_empty() || command.is_empty() {
                                    AppStore::toast_error("Name and command are required", window, cx);
                                    return;
                                }

                                let desc = desc_in.read(cx).value().trim().to_string();
                                let dir = dir_in.read(cx).value().trim().to_string();
                                let timeout_secs = timeout_in.read(cx).value().trim().parse::<u64>().ok();
                                let tags: Vec<String> = tags_in
                                    .read(cx)
                                    .value()
                                    .split(',')
                                    .map(|t| t.trim().to_string())
                                    .filter(|t| !t.is_empty())
                                    .collect();
                                let scope = *scope_st.read(cx);
                                let require_confirmation = *confirm_st.read(cx);

                                let machine_id = match scope {
                                    CommandScope::Global => None,
                                    CommandScope::Machine | CommandScope::Project => default_machine_id
                                        .clone()
                                        .or_else(|| Some(store_save.read(cx).selected_machine_id.clone())),
                                };
                                let application_id = match scope {
                                    CommandScope::Project => default_app_id
                                        .clone()
                                        .or_else(|| store_save.read(cx).selected_application_id.clone()),
                                    _ => None,
                                };

                                let item = CommandItem {
                                    id: existing_id.clone().unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
                                    name,
                                    command,
                                    description: if desc.is_empty() { None } else { Some(desc) },
                                    scope,
                                    machine_id,
                                    application_id,
                                    working_dir: if dir.is_empty() { None } else { Some(dir) },
                                    timeout_secs,
                                    require_confirmation,
                                    tags,
                                    from_yaml: existing_from_yaml || scope == CommandScope::Project,
                                    script_path: existing_script.clone(),
                                    created_at: existing_created
                                        .clone()
                                        .unwrap_or_else(|| Utc::now().to_rfc3339()),
                                };

                                store_save.update(cx, |s, cx| {
                                    s.save_command(item, window, cx);
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}
