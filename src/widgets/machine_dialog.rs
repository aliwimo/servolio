use crate::app::AppStore;
use crate::entities::{AuthType, Machine, MachineKind, MachineStatus};
use crate::shared::theme::DesignTokens;
use crate::ui::form_field;
use crate::ui::AppInput;
use crate::ui::AppButton;
use chrono::Utc;
use gpui::{App, AppContext, Entity, Focusable, ParentElement, Styled, Window, div, prelude::FluentBuilder as _};
use gpui_kit::component::{Sizable, WindowExt};
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::component::theme::ActiveTheme;
use std::cell::Cell;
use std::rc::Rc;

pub fn open_machine_dialog(
    store: Entity<AppStore>,
    editing: Option<Machine>,
    window: &mut Window,
    cx: &mut App,
) {
    let default_port = store.read(cx).settings.default_ssh_port;
    let default_key = store.read(cx).settings.default_ssh_key.clone();

    let is_edit = editing.is_some();
    let existing_id = editing.as_ref().map(|m| m.id.clone());
    let existing_created = editing.as_ref().map(|m| m.created_at.clone());

    let name_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("Production API");
        if let Some(ref m) = editing {
            s.set_value(m.name.clone(), window, cx);
        }
        s
    });
    let host_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("192.168.1.50 or server.example.com");
        if let Some(ref m) = editing {
            s.set_value(m.host.clone(), window, cx);
        }
        s
    });
    let port_input = cx.new(|cx| {
        let port_val = editing
            .as_ref()
            .map(|m| m.port.to_string())
            .unwrap_or_else(|| default_port.to_string());
        let mut s = InputState::new(window, cx).placeholder("22");
        s.set_value(port_val, window, cx);
        s
    });
    let user_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("ubuntu");
        if let Some(ref m) = editing {
            s.set_value(m.username.clone(), window, cx);
        }
        s
    });
    let key_input = cx.new(|cx| {
        let val = editing
            .as_ref()
            .and_then(|m| m.identity_file.clone())
            .unwrap_or(default_key);
        let mut s = InputState::new(window, cx).placeholder("~/.ssh/id_ed25519");
        s.set_value(val, window, cx);
        s
    });
    let password_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("SSH Password").masked(true);
        if let Some(ref m) = editing {
            if let Some(ref pw) = m.password {
                s.set_value(pw.clone(), window, cx);
            }
        }
        s
    });

    let auth_state = cx.new(|_| {
        editing
            .as_ref()
            .map(|m| m.auth_type.clone())
            .unwrap_or(AuthType::Key)
    });

    let initial_focus = Rc::new(Cell::new(true));

    window.open_dialog(cx, move |dialog, window, cx| {
        if initial_focus.replace(false) {
            name_input.focus_handle(cx).focus(window, cx);
        }

        let current_auth = auth_state.read(cx).clone();
        let store_save = store.clone();
        let existing_id = existing_id.clone();
        let existing_created = existing_created.clone();

        let name_in = name_input.clone();
        let host_in = host_input.clone();
        let port_in = port_input.clone();
        let user_in = user_input.clone();
        let key_in = key_input.clone();
        let pass_in = password_input.clone();
        let auth_st = auth_state.clone();

        dialog
            .title(if is_edit { "Edit Remote Machine" } else { "Add Remote Machine" })
            .w(DesignTokens::DIALOG_WIDTH_SM)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(form_field("Machine Name", AppInput::new(&name_input), cx))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .font_family(cx.theme().mono_font_family.clone())
                                    .child(form_field("Host / IP", AppInput::new(&host_input), cx)),
                            )
                            .child(
                                div()
                                    .w(DesignTokens::CONTROL_HEIGHT * 3.0)
                                    .font_family(cx.theme().mono_font_family.clone())
                                    .child(form_field("Port", AppInput::new(&port_input), cx)),
                            ),
                    )
                    .child(form_field("Username", AppInput::new(&user_input), cx))
                    .child(form_field(
                        "Authentication",
                        div()
                            .flex()
                            .gap_2()
                            .child({
                                let auth_st = auth_state.clone();
                                let btn = AppButton::new("auth-key")
                                    .small()
                                    .label("SSH Key")
                                    .tooltip("Authenticate using an SSH key");
                                if current_auth == AuthType::Key {
                                    btn.primary()
                                } else {
                                    btn.outline()
                                }
                                .on_click(move |_, _, cx| {
                                    auth_st.update(cx, |a, cx| {
                                        *a = AuthType::Key;
                                        cx.notify();
                                    });
                                })
                            })
                            .child({
                                let auth_st = auth_state.clone();
                                let btn = AppButton::new("auth-pass")
                                    .small()
                                    .label("Password")
                                    .tooltip("Authenticate using a password");
                                if current_auth == AuthType::Password {
                                    btn.primary()
                                } else {
                                    btn.outline()
                                }
                                .on_click(move |_, _, cx| {
                                    auth_st.update(cx, |a, cx| {
                                        *a = AuthType::Password;
                                        cx.notify();
                                    });
                                })
                            }),
                        cx,
                    ))
                    .when(current_auth == AuthType::Key, |el| {
                        el.child(
                            div()
                                .font_family(cx.theme().mono_font_family.clone())
                                .child(form_field("Identity File (~ supported)", AppInput::new(&key_input), cx)),
                        )
                    })
                    .when(current_auth == AuthType::Password, |el| {
                        el.child(form_field("Password (via SSH_ASKPASS)", AppInput::new(&password_input), cx))
                    }),
            )
            .footer(
                div()
                    .w_full()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        AppButton::new("cancel-machine")
                            .label("Cancel")
                            .small()
                            .outline()
                            .tooltip("Discard changes and close")
                            .on_click(|_, window, cx| {
                                window.close_dialog(cx);
                            }),
                    )
                    .child(
                        AppButton::new("save-machine")
                            .label("Save Machine")
                            .small()
                            .primary()
                            .tooltip("Save machine")
                            .on_click(move |_, window, cx| {
                                let name = name_in.read(cx).value().trim().to_string();
                                let host = host_in.read(cx).value().trim().to_string();
                                let username = user_in.read(cx).value().trim().to_string();
                                let port: u16 = port_in.read(cx).value().trim().parse().unwrap_or(22);

                                if name.is_empty() || host.is_empty() || username.is_empty() {
                                    AppStore::toast_error("Name, host, and username are required", window, cx);
                                    return;
                                }

                                let auth_type = auth_st.read(cx).clone();
                                let identity_file = if auth_type == AuthType::Key {
                                    Some(key_in.read(cx).value().trim().to_string())
                                } else {
                                    None
                                };
                                let password = if auth_type == AuthType::Password {
                                    Some(pass_in.read(cx).value().to_string())
                                } else {
                                    None
                                };

                                let machine = Machine {
                                    id: existing_id.clone().unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
                                    name,
                                    kind: MachineKind::Remote,
                                    host,
                                    port,
                                    username,
                                    auth_type,
                                    identity_file,
                                    password,
                                    status: MachineStatus::Offline,
                                    metrics: None,
                                    created_at: existing_created
                                        .clone()
                                        .unwrap_or_else(|| Utc::now().to_rfc3339()),
                                };

                                store_save.update(cx, |s, cx| {
                                    s.save_machine(machine, window, cx);
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}
