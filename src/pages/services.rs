use crate::app::AppStore;
use crate::entities::{ServiceAction, ServiceEntry};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{
    AppButton, AppInput, AppToggle, empty_state, grouped_list_card, mono_text, page_container,
    subtle_pill,
};
use crate::widgets::service_dialog::open_service_dialog;
use gpui::{
    AnyElement, App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, SharedString, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Disableable, Icon, Sizable};

/// Services Page (`servolio_services`) discovering common local/remote services
/// (databases, caches, brokers, web servers) with Start/Stop toggles.
pub struct ServicesPage {
    store: Entity<AppStore>,
    search_input: Entity<InputState>,
}

impl ServicesPage {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter service or port..."));
        Self {
            store,
            search_input,
        }
    }

    fn service_icon(id: &str) -> IconName {
        match id {
            "nginx" | "apache" => IconName::Globe,
            "redis" | "memcached" => IconName::Cylinder,
            "rabbitmq" => IconName::Boxes,
            _ => IconName::Database,
        }
    }

    fn status_badge(running: bool, cx: &App) -> impl IntoElement {
        let pal = studio_palette(cx);
        let (dot, fg, bg, label) = if running {
            (
                pal.success,
                pal.on_success_container,
                pal.success_container,
                "Running",
            )
        } else {
            (pal.outline, pal.on_surface_variant, pal.tag_bg, "Stopped")
        };
        div()
            .px_2p5()
            .py(px(3.0))
            .rounded(DesignTokens::RADIUS_PILL)
            .bg(bg)
            .flex()
            .items_center()
            .gap_1p5()
            .text_xs()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(fg)
            .child(div().size(px(6.0)).rounded_full().bg(dot))
            .child(label)
    }

    fn custom_actions(&self, entry: &ServiceEntry) -> AnyElement {
        let Some(custom_id) = entry.custom_id.clone() else {
            return div().into_any_element();
        };
        let store_edit = self.store.clone();
        let store_del = self.store.clone();
        let edit_id = custom_id.clone();
        let del_id = custom_id;
        let key_suffix = entry.key();

        div()
            .flex()
            .items_center()
            .gap_1()
            .child(
                AppButton::new(SharedString::from(format!("svc-edit-{}", key_suffix)))
                    .icon_only_sm()
                    .outline()
                    .icon(IconName::Pencil)
                    .tooltip("Edit service")
                    .on_click(move |_, window, cx| {
                        let editing = store_edit
                            .read(cx)
                            .custom_services
                            .iter()
                            .find(|s| s.id == edit_id)
                            .cloned();
                        open_service_dialog(store_edit.clone(), editing, window, cx);
                    }),
            )
            .child(
                AppButton::new(SharedString::from(format!("svc-delete-{}", entry.key())))
                    .icon_only_sm()
                    .outline()
                    .icon(IconName::Trash)
                    .tooltip("Delete service")
                    .on_click(move |_, window, cx| {
                        let service = store_del
                            .read(cx)
                            .custom_services
                            .iter()
                            .find(|s| s.id == del_id)
                            .cloned();
                        if let Some(service) = service {
                            AppStore::request_delete_custom_service(
                                store_del.clone(),
                                service,
                                window,
                                cx,
                            );
                        }
                    }),
            )
            .into_any_element()
    }

    fn service_row(
        &self,
        entry: &ServiceEntry,
        idx: usize,
        pending: Option<ServiceAction>,
        error: Option<String>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pal = studio_palette(cx);
        let key = entry.key();

        if !entry.installed {
            let custom_actions = self.custom_actions(entry);
            return div()
                .id(SharedString::from(format!("svc-notinstalled-{}", key)))
                .w_full()
                .px_6()
                .py_3()
                .when(idx > 0, |d| {
                    d.border_t_1().border_color(pal.outline_variant)
                })
                .flex()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap_4()
                        .child(
                            div()
                                .size(px(32.0))
                                .rounded(DesignTokens::RADIUS_MD)
                                .bg(pal.surface_low)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    Icon::new(Self::service_icon(&entry.id))
                                        .small()
                                        .text_color(pal.on_surface_variant),
                                ),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .flex_col()
                                .gap_0p5()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_size(px(15.0))
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(pal.on_surface_variant)
                                                .child(entry.name.clone()),
                                        )
                                        .when_some(entry.port, |d, port| {
                                            d.child(
                                                mono_text(format!(":{}", port), cx)
                                                    .text_xs()
                                                    .text_color(pal.on_surface_variant),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(pal.on_surface_variant)
                                        .child(entry.description.clone()),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .px_2()
                                .py(px(2.0))
                                .rounded(DesignTokens::RADIUS_SM)
                                .bg(pal.tag_bg)
                                .text_xs()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(pal.on_surface_variant)
                                .child("Not installed"),
                        )
                        .when(entry.is_custom(), |d| d.child(custom_actions)),
                )
                .into_any_element();
        }

        let entry_toggle = entry.clone();
        let entry_restart = entry.clone();
        let store_toggle = self.store.clone();
        let store_restart = self.store.clone();
        let running = entry.running;
        let can_toggle = entry.can_toggle();
        let can_restart = entry.can_restart();
        let is_pending = pending.is_some();
        let status_label = pending.map(|a| a.progress_label()).unwrap_or("");
        let custom_actions = if entry.is_custom() {
            Some(self.custom_actions(entry))
        } else {
            None
        };

        div()
            .id(SharedString::from(format!("svc-row-{}", key)))
            .w_full()
            .px_6()
            .py_4()
            .when(idx > 0, |d| {
                d.border_t_1().border_color(pal.outline_variant)
            })
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(
                                div()
                                    .size(px(36.0))
                                    .rounded(DesignTokens::RADIUS_MD)
                                    .bg(if running {
                                        pal.success_container
                                    } else {
                                        pal.tag_bg
                                    })
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        Icon::new(Self::service_icon(&entry.id))
                                            .small()
                                            .text_color(if running {
                                                pal.success
                                            } else {
                                                pal.on_surface_variant
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .min_w_0()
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
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(pal.on_surface)
                                                    .child(entry.name.clone()),
                                            )
                                            .when_some(entry.port, |d, port| {
                                                d.child(
                                                    mono_text(format!(":{}", port), cx)
                                                        .text_xs()
                                                        .text_color(pal.text_accent),
                                                )
                                            })
                                            .child(subtle_pill(entry.manager.label(), cx))
                                            .when(!can_toggle, |d| {
                                                d.child(
                                                    div()
                                                        .px_2()
                                                        .py(px(2.0))
                                                        .rounded(DesignTokens::RADIUS_SM)
                                                        .bg(pal.warning_container)
                                                        .text_xs()
                                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                                        .text_color(pal.on_warning_container)
                                                        .child("Unmanaged"),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(pal.on_surface_variant)
                                            .child(entry.description.clone()),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(!status_label.is_empty(), |d| {
                                d.child(
                                    div()
                                        .text_xs()
                                        .text_color(pal.on_surface_variant)
                                        .child(status_label),
                                )
                            })
                            .child(Self::status_badge(running, cx))
                            .when(can_restart, |d| {
                                d.child(
                                    AppButton::new(SharedString::from(format!(
                                        "svc-restart-{}",
                                        key
                                    )))
                                    .icon_only_sm()
                                    .outline()
                                    .icon(IconName::RotateCcw)
                                    .tooltip("Restart service")
                                    .disabled(is_pending)
                                    .on_click(
                                        move |_, _, cx| {
                                            store_restart.update(cx, |s, cx| {
                                                s.restart_service(entry_restart.clone(), cx);
                                            });
                                        },
                                    ),
                                )
                            })
                            .when(can_toggle, |d| {
                                d.child(
                                    AppToggle::new(SharedString::from(format!(
                                        "svc-toggle-{}",
                                        key
                                    )))
                                    .checked(running)
                                    .disabled(is_pending)
                                    .on_click(
                                        move |_, _, cx| {
                                            store_toggle.update(cx, |s, cx| {
                                                s.toggle_service(entry_toggle.clone(), cx);
                                            });
                                        },
                                    ),
                                )
                            })
                            .when(!can_toggle, |d| {
                                d.child(
                                    mono_text(entry.manager.label(), cx)
                                        .text_xs()
                                        .text_color(pal.on_surface_variant),
                                )
                            })
                            .when_some(custom_actions, |d, actions| d.child(actions)),
                    ),
            )
            .when_some(error, |d, err| {
                d.child(
                    div()
                        .pl(px(52.0))
                        .text_xs()
                        .text_color(pal.error)
                        .child(err),
                )
            })
            .into_any_element()
    }
}

impl Render for ServicesPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);
        let query = self.search_input.read(cx).value().trim().to_lowercase();
        let state = self.store.read(cx);
        let selected_machine = state.selected_machine().cloned();
        let selected_machine_id = selected_machine
            .as_ref()
            .map(|m| m.id.clone())
            .unwrap_or_default();
        let machine_online = selected_machine
            .as_ref()
            .map(|m| m.is_local() || m.status.is_online())
            .unwrap_or(false);

        let machine_services: Vec<ServiceEntry> = state
            .services
            .iter()
            .filter(|s| s.machine_id == selected_machine_id)
            .cloned()
            .collect();

        let matches_query = |s: &ServiceEntry| {
            if query.is_empty() {
                return true;
            }
            s.name.to_lowercase().contains(&query)
                || s.id.to_lowercase().contains(&query)
                || s.description.to_lowercase().contains(&query)
                || s.unit.to_lowercase().contains(&query)
                || s.port
                    .map(|p| p.to_string().contains(&query))
                    .unwrap_or(false)
        };

        let installed: Vec<ServiceEntry> = machine_services
            .iter()
            .filter(|s| s.installed && matches_query(s))
            .cloned()
            .collect();
        let not_installed: Vec<ServiceEntry> = machine_services
            .iter()
            .filter(|s| !s.installed && matches_query(s))
            .cloned()
            .collect();
        let running_count = machine_services.iter().filter(|s| s.running).count();
        let installed_count = machine_services.iter().filter(|s| s.installed).count();

        let pending_set = state.service_pending.clone();
        let errors_map = state.service_errors.clone();

        let installed_rows: Vec<AnyElement> = installed
            .iter()
            .enumerate()
            .map(|(idx, entry)| {
                let pending = pending_set.get(&entry.key()).copied();
                let error = errors_map.get(&entry.key()).cloned();
                self.service_row(entry, idx, pending, error, cx)
            })
            .collect();

        let not_installed_rows: Vec<AnyElement> = not_installed
            .iter()
            .enumerate()
            .map(|(idx, entry)| self.service_row(entry, idx, None, None, cx))
            .collect();

        let summary_text = if query.is_empty() {
            let custom_count = machine_services.iter().filter(|s| s.is_custom()).count();
            if custom_count > 0 {
                format!(
                    "{} running · {} installed · {} custom",
                    running_count, installed_count, custom_count
                )
            } else {
                format!("{} running · {} installed", running_count, installed_count)
            }
        } else {
            format!(
                "{} of {} services shown",
                installed.len() + not_installed.len(),
                machine_services.len()
            )
        };

        let section_label = |label: &'static str, count: usize, cx: &App| {
            let pal = studio_palette(cx);
            div()
                .px_1()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(pal.on_surface)
                        .child(label),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(pal.on_surface_variant)
                        .child(count.to_string()),
                )
        };

        div()
            .id("services-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(DesignTokens::PAGE_PADDING)
            .child(
                page_container()
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_4()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(pal.on_surface_variant)
                                    .child(summary_text),
                            )
                            .child(
                                div().w(px(256.0)).child(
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
                    .when(!machine_online, |el| {
                        el.child(empty_state(
                            "Machine is offline",
                            "Connect to this machine to discover and control its services.",
                            IconName::Server,
                            cx,
                        ))
                    })
                    .when(machine_online && machine_services.is_empty(), |el| {
                        el.child(empty_state(
                            "No services discovered yet",
                            "Click 'Add Service' in the top bar to attach a service, or 'Refresh' to scan this machine.",
                            IconName::Database,
                            cx,
                        ))
                    })
                    .when(!installed_rows.is_empty(), |el| {
                        el.child(
                            div()
                                .w_full()
                                .flex()
                                .flex_col()
                                .gap(DesignTokens::GAP_MD)
                                .child(section_label("Installed", installed.len(), cx))
                                .child(grouped_list_card(cx).children(installed_rows)),
                        )
                    })
                    .when(!not_installed_rows.is_empty(), |el| {
                        el.child(
                            div()
                                .w_full()
                                .flex()
                                .flex_col()
                                .gap(DesignTokens::GAP_MD)
                                .child(section_label("Not Detected", not_installed.len(), cx))
                                .child(grouped_list_card(cx).children(not_installed_rows)),
                        )
                    })
                    .when(
                        machine_online
                            && !machine_services.is_empty()
                            && installed.is_empty()
                            && not_installed.is_empty(),
                        |el| {
                            el.child(empty_state(
                                "No matching services",
                                "Try a different service name or port.",
                                IconName::Search,
                                cx,
                            ))
                        },
                    ),
            )
    }
}
