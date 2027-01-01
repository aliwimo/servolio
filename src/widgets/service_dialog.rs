use crate::app::AppStore;
use crate::entities::{CustomService, ServiceManager};
use crate::shared::theme::DesignTokens;
use crate::ui::AppButton;
use crate::ui::AppInput;
use crate::ui::form_field;
use chrono::Utc;
use gpui::{
    App, AppContext, Entity, Focusable, IntoElement, ParentElement, Styled, Window, div,
    prelude::FluentBuilder as _,
};
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Sizable, WindowExt};
use std::cell::Cell;
use std::rc::Rc;

pub fn open_service_dialog(
    store: Entity<AppStore>,
    editing: Option<CustomService>,
    window: &mut Window,
    cx: &mut App,
) {
    let default_machine_id = store.read(cx).selected_machine_id.clone();
    let is_edit = editing.is_some();
    let existing_id = editing.as_ref().map(|s| s.id.clone());
    let existing_created = editing.as_ref().map(|s| s.created_at.clone());
    let existing_machine_id = editing
        .as_ref()
        .map(|s| s.machine_id.clone())
        .unwrap_or(default_machine_id);

    let name_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("API Worker");
        if let Some(ref svc) = editing {
            s.set_value(svc.name.clone(), window, cx);
        }
        s
    });
    let desc_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("Optional description");
        if let Some(ref svc) = editing {
            s.set_value(svc.description.clone(), window, cx);
        }
        s
    });
    let port_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("e.g. 8080 (optional)");
        if let Some(ref svc) = editing {
            if let Some(port) = svc.port {
                s.set_value(port.to_string(), window, cx);
            }
        }
        s
    });
    let unit_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx);
        if let Some(ref svc) = editing {
            s.set_value(svc.unit.clone(), window, cx);
        }
        s
    });
    let start_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("e.g. ./scripts/start-worker.sh");
        if let Some(ref svc) = editing {
            if let Some(ref cmd) = svc.start_command {
                s.set_value(cmd.clone(), window, cx);
            }
        }
        s
    });
    let stop_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("e.g. ./scripts/stop-worker.sh");
        if let Some(ref svc) = editing {
            if let Some(ref cmd) = svc.stop_command {
                s.set_value(cmd.clone(), window, cx);
            }
        }
        s
    });
    let restart_input = cx.new(|cx| {
        let mut s =
            InputState::new(window, cx).placeholder("Optional — defaults to Stop then Start");
        if let Some(ref svc) = editing {
            if let Some(ref cmd) = svc.restart_command {
                s.set_value(cmd.clone(), window, cx);
            }
        }
        s
    });

    let manager_state = cx.new(|_| {
        editing
            .as_ref()
            .map(|s| s.manager)
            .unwrap_or(ServiceManager::Custom)
    });

    let initial_focus = Rc::new(Cell::new(true));

    window.open_dialog(cx, move |dialog, window, cx| {
        if initial_focus.replace(false) {
            name_input.focus_handle(cx).focus(window, cx);
        }

        let current_manager = *manager_state.read(cx);
        let store_save = store.clone();
        let existing_id = existing_id.clone();
        let existing_created = existing_created.clone();
        let existing_machine_id = existing_machine_id.clone();

        let name_in = name_input.clone();
        let desc_in = desc_input.clone();
        let port_in = port_input.clone();
        let unit_in = unit_input.clone();
        let start_in = start_input.clone();
        let stop_in = stop_input.clone();
        let restart_in = restart_input.clone();
        let mgr_state = manager_state.clone();

        let manager_button = |id: &'static str,
                              label: &'static str,
                              tooltip: &'static str,
                              target: ServiceManager| {
            let st = mgr_state.clone();
            let btn = AppButton::new(id)
                .small()
                .label(label)
                .tooltip(tooltip);
            if current_manager == target {
                btn.primary()
            } else {
                btn.outline()
            }
            .on_click(move |_, _, cx| {
                st.update(cx, |m, cx| {
                    *m = target;
                    cx.notify();
                });
            })
            .into_any_element()
        };

        let manager_selector = div()
            .flex()
            .gap_2()
            .child(manager_button(
                "svc-mgr-brew",
                "Homebrew",
                "Managed with brew services",
                ServiceManager::Brew,
            ))
            .child(manager_button(
                "svc-mgr-systemd",
                "systemd",
                "Managed with systemctl",
                ServiceManager::Systemd,
            ))
            .child(manager_button(
                "svc-mgr-custom",
                "Custom Commands",
                "Start, stop, and restart with shell commands",
                ServiceManager::Custom,
            ));

        dialog
            .title(if is_edit { "Edit Service" } else { "Add Service" })
            .w(DesignTokens::DIALOG_WIDTH_SM)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(form_field("Service Name", AppInput::new(&name_input), cx))
                    .child(form_field("Description", AppInput::new(&desc_input), cx))
                    .child(
                        div()
                            .w(DesignTokens::CONTROL_HEIGHT * 4.5)
                            .child(form_field("Port", AppInput::new(&port_input), cx)),
                    )
                    .child(form_field("Managed By", manager_selector, cx))
                    .when(current_manager == ServiceManager::Brew, |el| {
                        el.child(
                            div()
                                .font_family(cx.theme().mono_font_family.clone())
                                .child(form_field(
                                    "Homebrew Formula",
                                    AppInput::new(&unit_input),
                                    cx,
                                )),
                        )
                    })
                    .when(current_manager == ServiceManager::Systemd, |el| {
                        el.child(
                            div()
                                .font_family(cx.theme().mono_font_family.clone())
                                .child(form_field(
                                    "systemd Unit",
                                    AppInput::new(&unit_input),
                                    cx,
                                )),
                        )
                    })
                    .when(current_manager == ServiceManager::Custom, |el| {
                        el.child(
                            div()
                                .font_family(cx.theme().mono_font_family.clone())
                                .child(form_field(
                                    "Process Pattern (pgrep -f)",
                                    AppInput::new(&unit_input),
                                    cx,
                                )),
                        )
                        .child(
                            div()
                                .font_family(cx.theme().mono_font_family.clone())
                                .child(form_field(
                                    "Start Command",
                                    AppInput::new(&start_input),
                                    cx,
                                )),
                        )
                        .child(
                            div()
                                .font_family(cx.theme().mono_font_family.clone())
                                .child(form_field(
                                    "Stop Command",
                                    AppInput::new(&stop_input),
                                    cx,
                                )),
                        )
                        .child(
                            div()
                                .font_family(cx.theme().mono_font_family.clone())
                                .child(form_field(
                                    "Restart Command",
                                    AppInput::new(&restart_input),
                                    cx,
                                )),
                        )
                    }),
            )
            .footer(
                div()
                    .w_full()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        AppButton::new("cancel-service")
                            .label("Cancel")
                            .small()
                            .outline()
                            .tooltip("Discard changes and close")
                            .on_click(|_, window, cx| {
                                window.close_dialog(cx);
                            }),
                    )
                    .child(
                        AppButton::new("save-service")
                            .label("Save Service")
                            .small()
                            .primary()
                            .tooltip("Save service")
                            .on_click(move |_, window, cx| {
                                let name = name_in.read(cx).value().trim().to_string();
                                let description = desc_in.read(cx).value().trim().to_string();
                                let port_raw = port_in.read(cx).value().trim().to_string();
                                let manager = *mgr_state.read(cx);
                                let unit = unit_in.read(cx).value().trim().to_string();
                                let start = start_in.read(cx).value().trim().to_string();
                                let stop = stop_in.read(cx).value().trim().to_string();
                                let restart = restart_in.read(cx).value().trim().to_string();

                                if name.is_empty() {
                                    AppStore::toast_error("Service name is required", window, cx);
                                    return;
                                }

                                let port = if port_raw.is_empty() {
                                    None
                                } else {
                                    match port_raw.parse::<u16>() {
                                        Ok(p) if p > 0 => Some(p),
                                        _ => {
                                            AppStore::toast_error(
                                                "Port must be a number between 1 and 65535",
                                                window,
                                                cx,
                                            );
                                            return;
                                        }
                                    }
                                };

                                let unit = match manager {
                                    ServiceManager::Brew | ServiceManager::Systemd => {
                                        if unit.is_empty() {
                                            AppStore::toast_error(
                                                if manager == ServiceManager::Brew {
                                                    "Homebrew formula is required"
                                                } else {
                                                    "systemd unit is required"
                                                },
                                                window,
                                                cx,
                                            );
                                            return;
                                        }
                                        unit
                                    }
                                    _ => {
                                        if start.is_empty() || stop.is_empty() {
                                            AppStore::toast_error(
                                                "Start and stop commands are required for custom services",
                                                window,
                                                cx,
                                            );
                                            return;
                                        }
                                        if unit.is_empty() {
                                            name.clone()
                                        } else {
                                            unit
                                        }
                                    }
                                };

                                let service = CustomService {
                                    id: existing_id
                                        .clone()
                                        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
                                    machine_id: existing_machine_id.clone(),
                                    name,
                                    description,
                                    port,
                                    manager,
                                    unit,
                                    start_command: if manager == ServiceManager::Custom
                                        && !start.is_empty()
                                    {
                                        Some(start)
                                    } else {
                                        None
                                    },
                                    stop_command: if manager == ServiceManager::Custom
                                        && !stop.is_empty()
                                    {
                                        Some(stop)
                                    } else {
                                        None
                                    },
                                    restart_command: if manager == ServiceManager::Custom
                                        && !restart.is_empty()
                                    {
                                        Some(restart)
                                    } else {
                                        None
                                    },
                                    created_at: existing_created
                                        .clone()
                                        .unwrap_or_else(|| Utc::now().to_rfc3339()),
                                };

                                store_save.update(cx, |s, cx| {
                                    s.save_custom_service(service, window, cx);
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}
