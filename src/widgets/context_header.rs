use crate::app::{AppRoute, AppStore};
use crate::entities::{CommandScope, MachineOverviewTab, MachineStatus, ProjectDetailTab};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{AppButton, machine_status_badge, mono_text, stack_badge};
use crate::widgets::{
    command_dialog::open_command_dialog, machine_dialog::open_machine_dialog,
    project_dialog::open_project_dialog, service_dialog::open_service_dialog,
};
use gpui::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Disableable, Icon, Sizable};

/// Route-aware Top Bar (`56px`, `px-32px`, `border-b`) matching Servolio Studio Stitch headers
/// while ensuring the user always knows:
/// - Which machine is selected (and its connection status / SSH target)
/// - Which application or directory is active
/// - Where a command will run & whether operations are running
pub struct ContextHeader {
    store: Entity<AppStore>,
}

impl ContextHeader {
    pub fn new(store: Entity<AppStore>) -> Self {
        Self { store }
    }
}

impl Render for ContextHeader {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);
        let state = self.store.read(cx);
        let route = state.route.clone();
        let machines = state.machines.clone();
        let total_machines = machines.len();
        let online_machines = machines.iter().filter(|m| m.status.is_online()).count();
        let selected_machine = state.selected_machine().cloned();
        let selected_app = state.selected_application().cloned();
        let working_dir = state.active_working_dir();
        let running_count = state.running_executions().len();
        let machine_overview_tab = state.machine_overview_tab;
        let project_detail_tab = state.project_detail_tab;
        let env_dirty = state.env_dirty;
        let yaml_dirty = state.yaml_dirty;
        let ports_scanned_at = state.ports_scanned_at;
        let ports_scanning = state.ports_scanning;
        let services_scanned_at = state.services_scanned_at;
        let services_scanning = state.services_scanning;
        let wf_editor_is_edit = state.workflow_editor_target_id.is_some();
        let wf_editor_path = state.workflow_editor_path_preview.clone();

        let display_dir = selected_app
            .as_ref()
            .map(|a| a.display_path())
            .unwrap_or_else(|| {
                if let Some(home) = dirs::home_dir() {
                    let h = home.to_string_lossy();
                    if working_dir == h.as_ref() {
                        return "~".to_string();
                    }
                    if let Some(rest) = working_dir.strip_prefix(h.as_ref()) {
                        if rest.starts_with('/') {
                            return format!("~{}", rest);
                        }
                    }
                }
                working_dir.clone()
            });

        let target_pill_text = selected_machine
            .as_ref()
            .map(|m| {
                let target = if m.is_local() {
                    "local".to_string()
                } else {
                    m.display_target()
                };
                format!("{} : {}", target, display_dir)
            })
            .unwrap_or_else(|| "local : ~".to_string());

        let store_add_m = self.store.clone();
        let store_run_cmd = self.store.clone();
        let store_conn = self.store.clone();
        let store_back = self.store.clone();
        let store_yaml = self.store.clone();
        let store_add_pcmd = self.store.clone();
        let store_add_mcmd = self.store.clone();
        let store_add_wf = self.store.clone();
        let store_refresh_wf = self.store.clone();
        let store_add_proj = self.store.clone();
        let store_refresh_ports = self.store.clone();
        let store_refresh_services = self.store.clone();
        let store_add_service = self.store.clone();
        let store_clear_hist = self.store.clone();
        let store_save_settings = self.store.clone();
        let store_running_pill = self.store.clone();
        let store_proj_edit = self.store.clone();
        let store_proj_del = self.store.clone();
        let store_env_new = self.store.clone();
        let store_env_save = self.store.clone();
        let store_yaml_reload = self.store.clone();
        let store_yaml_save = self.store.clone();
        let store_wfe_back = self.store.clone();
        let store_wfe_cancel = self.store.clone();
        let store_wfe_save = self.store.clone();

        div()
            .w_full()
            .h(DesignTokens::HEADER_HEIGHT)
            .px(DesignTokens::PAGE_PADDING)
            .bg(pal.surface)
            .border_b_1()
            .border_color(pal.outline_variant)
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_between()
            .gap(DesignTokens::GAP_MD)
            // Left: Route-specific heading & context badge
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .map(|left| match &route {
                        AppRoute::Overview => left
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.on_surface)
                                    .child("Overview"),
                            )
                            .child(div().text_color(pal.outline_variant).child("/"))
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .text_color(pal.on_surface_variant)
                                    .truncate()
                                    .child("All machines & active operations"),
                            ),
                        AppRoute::MachineOverview => {
                            let m_name = selected_machine
                                .as_ref()
                                .map(|m| m.name.clone())
                                .unwrap_or_else(|| "Machine".to_string());
                            left.child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.on_surface)
                                    .truncate()
                                    .child(m_name),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded(DesignTokens::RADIUS_SM)
                                    .bg(pal.tag_bg)
                                    .child(
                                        mono_text(target_pill_text.clone(), cx)
                                            .text_xs()
                                            .text_color(pal.on_surface_variant),
                                    ),
                            )
                        }
                        AppRoute::Projects => left
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.on_surface)
                                    .child("Projects"),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded(DesignTokens::RADIUS_SM)
                                    .bg(pal.tag_bg)
                                    .child(
                                        mono_text(target_pill_text.clone(), cx)
                                            .text_xs()
                                            .text_color(pal.on_surface_variant),
                                    ),
                            ),
                        AppRoute::ProjectDetail(_) => {
                            let app_name = selected_app
                                .as_ref()
                                .map(|a| a.name.clone())
                                .unwrap_or_else(|| "Project".to_string());
                            let app_path = selected_app
                                .as_ref()
                                .map(|a| a.display_path())
                                .unwrap_or_default();
                            left.child(
                                div()
                                    .id("hdr-back-machine")
                                    .p_1()
                                    .rounded(DesignTokens::RADIUS_MD)
                                    .cursor_pointer()
                                    .text_color(pal.on_surface_variant)
                                    .hover(move |s| s.bg(pal.card_hover).text_color(pal.on_surface))
                                    .on_click(move |_, _, cx| {
                                        store_back.update(cx, |s, cx| {
                                            s.navigate(AppRoute::MachineOverview, cx);
                                        });
                                    })
                                    .child(Icon::new(IconName::ArrowLeft).small()),
                            )
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.on_surface)
                                    .truncate()
                                    .child(app_name),
                            )
                            .when_some(selected_app.as_ref(), |d, app| {
                                d.child(stack_badge(app.project_type, cx))
                            })
                            .child(
                                mono_text(app_path, cx)
                                    .text_xs()
                                    .text_color(pal.on_surface_variant)
                                    .truncate(),
                            )
                        }
                        AppRoute::Commands => left
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.on_surface)
                                    .child("Commands"),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded(DesignTokens::RADIUS_SM)
                                    .bg(pal.tag_bg)
                                    .child(
                                        mono_text(target_pill_text.clone(), cx)
                                            .text_xs()
                                            .text_color(pal.on_surface_variant),
                                    ),
                            ),
                        AppRoute::OpenPorts => left
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.on_surface)
                                    .child("Ports"),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded(DesignTokens::RADIUS_SM)
                                    .bg(pal.tag_bg)
                                    .child(
                                        mono_text(target_pill_text.clone(), cx)
                                            .text_xs()
                                            .text_color(pal.on_surface_variant),
                                    ),
                            ),
                        AppRoute::Services => left
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.on_surface)
                                    .child("Services"),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded(DesignTokens::RADIUS_SM)
                                    .bg(pal.tag_bg)
                                    .child(
                                        mono_text(target_pill_text.clone(), cx)
                                            .text_xs()
                                            .text_color(pal.on_surface_variant),
                                    ),
                            ),
                        AppRoute::Workflows => {
                            let m_name = selected_machine
                                .as_ref()
                                .map(|m| m.name.clone())
                                .unwrap_or_else(|| "Local Machine".to_string());
                            left.child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.on_surface)
                                    .child("Workflows"),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded(DesignTokens::RADIUS_SM)
                                    .bg(pal.tag_bg)
                                    .text_xs()
                                    .text_color(pal.on_surface_variant)
                                    .child(m_name),
                            )
                        }
                        AppRoute::WorkflowEditor => left
                            .child(
                                div()
                                    .id("hdr-wfe-back")
                                    .p_1()
                                    .rounded(DesignTokens::RADIUS_MD)
                                    .cursor_pointer()
                                    .text_color(pal.on_surface_variant)
                                    .hover(move |s| {
                                        s.bg(pal.card_hover).text_color(pal.on_surface)
                                    })
                                    .on_click(move |_, _, cx| {
                                        store_wfe_back.update(cx, |s, cx| {
                                            s.close_workflow_editor(cx);
                                        });
                                    })
                                    .child(Icon::new(IconName::ArrowLeft).small()),
                            )
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.on_surface)
                                    .child(if wf_editor_is_edit {
                                        "Edit Workflow"
                                    } else {
                                        "New Workflow"
                                    }),
                            )
                            .when(!wf_editor_path.is_empty(), |d| {
                                d.child(
                                    div()
                                        .px_2()
                                        .py(px(2.0))
                                        .rounded(DesignTokens::RADIUS_SM)
                                        .bg(pal.tag_bg)
                                        .child(
                                            mono_text(wf_editor_path.clone(), cx)
                                                .text_xs()
                                                .text_color(pal.on_surface_variant),
                                        ),
                                )
                            }),
                        AppRoute::Processes => left
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.on_surface)
                                    .child("Running Commands"),
                            )
                            .child(div().text_color(pal.outline_variant).child("/"))
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .text_color(pal.on_surface_variant)
                                    .truncate()
                                    .child("Command executions across all machines"),
                            ),
                        AppRoute::Settings => left
                            .child(
                                div()
                                    .text_size(px(20.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(pal.on_surface)
                                    .child("Settings"),
                            )
                            .child(div().text_color(pal.outline_variant).child("/"))
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .text_color(pal.on_surface_variant)
                                    .truncate()
                                    .child("Appearance, SSH defaults, shortcuts & storage"),
                            ),
                    }),
            )
            // Right: Live status & primary route action
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    // Active running operations indicator across non-Processes routes
                    .when(
                        running_count > 0 && !matches!(route, AppRoute::Processes),
                        |el| {
                            el.child(
                                div()
                                    .id("hdr-running-pill")
                                    .px_2p5()
                                    .py(px(3.0))
                                    .rounded(DesignTokens::RADIUS_PILL)
                                    .bg(pal.success_container)
                                    .text_color(pal.on_success_container)
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .on_click(move |_, _, cx| {
                                        store_running_pill.update(cx, |s, cx| {
                                            s.navigate(AppRoute::Processes, cx);
                                        });
                                    })
                                    .child(div().size(px(6.0)).rounded_full().bg(pal.success))
                                    .child(format!("{} Running", running_count)),
                            )
                        },
                    )
                    .map(|right| match &route {
                        AppRoute::Overview => right
                            .child(
                                div()
                                    .px_2p5()
                                    .py_1()
                                    .rounded(DesignTokens::RADIUS_PILL)
                                    .bg(pal.success_container)
                                    .text_color(pal.on_success_container)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(div().size(px(6.0)).rounded_full().bg(pal.success))
                                    .child(format!(
                                        "{}/{} Online",
                                        online_machines, total_machines
                                    )),
                            )
                            .child(
                                AppButton::new("hdr-add-machine")
                                    .primary()
                                    .icon(IconName::Plus)
                                    .label("Add Machine")
                                    .on_click(move |_, window, cx| {
                                        open_machine_dialog(store_add_m.clone(), None, window, cx);
                                    }),
                            ),
                        AppRoute::MachineOverview => match machine_overview_tab {
                            MachineOverviewTab::Projects => {
                                let mut r = right;
                                if let Some(ref m) = selected_machine {
                                    let is_remote = !m.is_local();
                                    let is_online = m.status.is_online();
                                    let is_connecting =
                                        matches!(m.status, MachineStatus::Connecting);
                                    let mid_c = m.id.clone();

                                    r = r.child(machine_status_badge(&m.status, cx));
                                    if is_remote && !is_online {
                                        r = r.child(
                                            AppButton::new("hdr-connect-btn")
                                                .outline()
                                                .disabled(is_connecting)
                                                .label(if is_connecting {
                                                    "Connecting..."
                                                } else {
                                                    "Connect"
                                                })
                                                .on_click(move |_, _, cx| {
                                                    store_conn.update(cx, |s, cx| {
                                                        s.connect_machine(&mid_c, cx);
                                                    });
                                                }),
                                        );
                                    } else if is_remote && is_online {
                                        let mid_d = m.id.clone();
                                        r = r.child(
                                            AppButton::new("hdr-disconnect-btn")
                                                .outline()
                                                .icon(IconName::Link2Off)
                                                .label("Disconnect")
                                                .tooltip("Closes the SSH session and stops commands running on this machine")
                                                .on_click(move |_, _, cx| {
                                                    store_conn.update(cx, |s, cx| {
                                                        s.disconnect_machine(&mid_d, cx);
                                                    });
                                                }),
                                        );
                                    }
                                }
                                r.child(
                                    AppButton::new("hdr-run-cmd")
                                        .primary()
                                        .icon(IconName::SquareTerminal)
                                        .label("Run Command")
                                        .on_click(move |_, _, cx| {
                                            store_run_cmd.update(cx, |s, cx| {
                                                s.set_machine_overview_tab(
                                                    MachineOverviewTab::Commands,
                                                    cx,
                                                );
                                            });
                                        }),
                                )
                            }
                            MachineOverviewTab::Commands => {
                                let mid_c = selected_machine
                                    .as_ref()
                                    .map(|m| m.id.clone())
                                    .unwrap_or_default();
                                right.child(
                                    AppButton::new("hdr-mo-cmds-add")
                                        .primary()
                                        .icon(IconName::Plus)
                                        .label("Add Command")
                                        .on_click(move |_, window, cx| {
                                            open_command_dialog(
                                                store_add_mcmd.clone(),
                                                None,
                                                CommandScope::Machine,
                                                Some(mid_c.clone()),
                                                None,
                                                None,
                                                window,
                                                cx,
                                            );
                                        }),
                                )
                            }
                            MachineOverviewTab::Workflows => right
                                .child(
                                    AppButton::new("hdr-mo-wf-refresh")
                                        .outline()
                                        .icon(IconName::RefreshCw)
                                        .label("Refresh")
                                        .on_click(move |_, _, cx| {
                                            store_refresh_wf.update(cx, |s, cx| {
                                                s.refresh_workflows(cx);
                                            });
                                        }),
                                )
                                .child(
                                    AppButton::new("hdr-mo-wf-new")
                                        .primary()
                                        .icon(IconName::Plus)
                                        .label("New Workflow")
                                        .on_click(move |_, _, cx| {
                                            store_add_wf.update(cx, |s, cx| {
                                                s.open_workflow_editor(None, false, None, cx);
                                            });
                                        }),
                                ),
                            MachineOverviewTab::Ports => {
                                let scanned_label = if ports_scanning {
                                    "Scanning...".to_string()
                                } else if let Some(ts) = ports_scanned_at {
                                    let secs = chrono::Utc::now()
                                        .signed_duration_since(ts)
                                        .num_seconds()
                                        .max(0);
                                    if secs < 3 {
                                        "Scanned just now".to_string()
                                    } else if secs < 60 {
                                        format!("Scanned {}s ago", secs)
                                    } else {
                                        format!("Scanned {}m ago", secs / 60)
                                    }
                                } else {
                                    "Not scanned".to_string()
                                };
                                right
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(pal.on_surface_variant)
                                            .child(scanned_label),
                                    )
                                    .child(
                                        AppButton::new("hdr-mo-refresh-ports")
                                            .primary()
                                            .disabled(ports_scanning)
                                            .icon(IconName::RefreshCw)
                                            .label("Refresh")
                                            .on_click(move |_, _, cx| {
                                                store_refresh_ports.update(cx, |s, cx| {
                                                    s.refresh_open_ports(cx);
                                                });
                                            }),
                                    )
                            }
                            MachineOverviewTab::Services => {
                                let scanned_label = if services_scanning {
                                    "Scanning...".to_string()
                                } else if let Some(ts) = services_scanned_at {
                                    let secs = chrono::Utc::now()
                                        .signed_duration_since(ts)
                                        .num_seconds()
                                        .max(0);
                                    if secs < 3 {
                                        "Scanned just now".to_string()
                                    } else if secs < 60 {
                                        format!("Scanned {}s ago", secs)
                                    } else {
                                        format!("Scanned {}m ago", secs / 60)
                                    }
                                } else {
                                    "Not scanned".to_string()
                                };
                                right
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(pal.on_surface_variant)
                                            .child(scanned_label),
                                    )
                                    .child(
                                        AppButton::new("hdr-mo-refresh-services")
                                            .outline()
                                            .disabled(services_scanning)
                                            .icon(IconName::RefreshCw)
                                            .label("Refresh")
                                            .on_click(move |_, _, cx| {
                                                store_refresh_services.update(cx, |s, cx| {
                                                    s.refresh_services(cx);
                                                });
                                            }),
                                    )
                                    .child(
                                        AppButton::new("hdr-mo-add-service")
                                            .primary()
                                            .icon(IconName::Plus)
                                            .label("Add Service")
                                            .tooltip(
                                                "Add a custom service to the selected machine",
                                            )
                                            .on_click(move |_, window, cx| {
                                                open_service_dialog(
                                                    store_add_service.clone(),
                                                    None,
                                                    window,
                                                    cx,
                                                );
                                            }),
                                    )
                            }
                        },
                        AppRoute::Projects => right.child(
                            AppButton::new("hdr-add-project")
                                .primary()
                                .icon(IconName::Plus)
                                .label("Add Project")
                                .on_click(move |_, window, cx| {
                                    open_project_dialog(store_add_proj.clone(), None, window, cx);
                                }),
                        ),
                        AppRoute::ProjectDetail(_) => {
                            let mut r = right;
                            if let (Some(app), Some(_m)) =
                                (selected_app.clone(), selected_machine.clone())
                            {
                                let app_c = app.clone();
                                let app_e = app.clone();
                                let aid_d = app.id.clone();
                                if project_detail_tab == ProjectDetailTab::EnvFiles {
                                    r = r
                                        .child(
                                            AppButton::new("hdr-env-new")
                                                .outline()
                                                .icon(IconName::FilePlus)
                                                .label("New .env File")
                                                .on_click(move |_, _, cx| {
                                                    store_env_new.update(cx, |s, cx| {
                                                        s.env_new_file_nonce =
                                                            s.env_new_file_nonce.wrapping_add(1);
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .child(
                                            AppButton::new("hdr-env-save")
                                                .primary()
                                                .icon(IconName::Save)
                                                .label(if env_dirty {
                                                    "Save Changes*"
                                                } else {
                                                    "Save Changes"
                                                })
                                                .on_click(move |_, _, cx| {
                                                    store_env_save.update(cx, |s, cx| {
                                                        s.env_save_nonce =
                                                            s.env_save_nonce.wrapping_add(1);
                                                        cx.notify();
                                                    });
                                                }),
                                        );
                                } else if project_detail_tab == ProjectDetailTab::Workflows {
                                    r = r
                                        .child(
                                            AppButton::new("hdr-proj-wf-refresh")
                                                .outline()
                                                .icon(IconName::RefreshCw)
                                                .label("Refresh")
                                                .on_click(move |_, _, cx| {
                                                    store_refresh_wf.update(cx, |s, cx| {
                                                        s.refresh_workflows(cx);
                                                    });
                                                }),
                                        )
                                        .child(
                                            AppButton::new("hdr-proj-wf-new")
                                                .primary()
                                                .icon(IconName::Plus)
                                                .label("New Workflow")
                                                .on_click(move |_, _, cx| {
                                                    store_add_wf.update(cx, |s, cx| {
                                                        s.open_workflow_editor(
                                                            None, true, None, cx,
                                                        );
                                                    });
                                                }),
                                        );
                                } else if project_detail_tab == ProjectDetailTab::Yaml {
                                    r = r
                                        .child(
                                            AppButton::new("hdr-yaml-reload")
                                                .outline()
                                                .icon(IconName::RefreshCw)
                                                .label("Reload")
                                                .on_click(move |_, _, cx| {
                                                    store_yaml_reload.update(cx, |s, cx| {
                                                        s.yaml_reload_nonce =
                                                            s.yaml_reload_nonce.wrapping_add(1);
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .child(
                                            AppButton::new("hdr-yaml-save")
                                                .primary()
                                                .icon(IconName::Save)
                                                .label(if yaml_dirty {
                                                    "Save YAML*"
                                                } else {
                                                    "Save YAML"
                                                })
                                                .on_click(move |_, _, cx| {
                                                    store_yaml_save.update(cx, |s, cx| {
                                                        s.yaml_save_nonce =
                                                            s.yaml_save_nonce.wrapping_add(1);
                                                        cx.notify();
                                                    });
                                                }),
                                        );
                                } else {
                                    r = r
                                        .child(
                                            AppButton::new("hdr-proj-yaml")
                                                .outline()
                                                .icon(IconName::FileCode)
                                                .label("YAML")
                                                .on_click(move |_, _, cx| {
                                                    store_yaml.update(cx, |s, cx| {
                                                        s.project_detail_tab =
                                                            ProjectDetailTab::Yaml;
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .child(
                                            AppButton::new("hdr-proj-add-cmd")
                                                .primary()
                                                .icon(IconName::Plus)
                                                .label("Add Command")
                                                .on_click(move |_, window, cx| {
                                                    open_command_dialog(
                                                        store_add_pcmd.clone(),
                                                        None,
                                                        CommandScope::Project,
                                                        Some(app_c.machine_id.clone()),
                                                        Some(app_c.id.clone()),
                                                        Some(app_c.path.clone()),
                                                        window,
                                                        cx,
                                                    );
                                                }),
                                        );
                                }
                                r = r.child(
                                    AppButton::new("hdr-proj-more")
                                            .ghost()
                                            .icon_only()
                                            .icon(IconName::Ellipsis)
                                            .into_inner()
                                            .dropdown_menu(move |menu, _, _| {
                                                let s_e = store_proj_edit.clone();
                                                let s_d = store_proj_del.clone();
                                                let a_e = app_e.clone();
                                                let a_d = aid_d.clone();
                                                menu.item(
                                                    PopupMenuItem::new("Customize appearance")
                                                        .icon(IconName::Palette)
                                                        .on_click(move |_, window, cx| {
                                                            open_project_dialog(
                                                                s_e.clone(),
                                                                Some(a_e.clone()),
                                                                window,
                                                                cx,
                                                            );
                                                        }),
                                                )
                                                .separator()
                                                .item(
                                                    PopupMenuItem::new("Remove project")
                                                        .icon(IconName::Trash)
                                                        .on_click(move |_, window, cx| {
                                                            AppStore::request_delete_application(
                                                                s_d.clone(),
                                                                a_d.clone(),
                                                                window,
                                                                cx,
                                                            );
                                                        }),
                                                )
                                            }),
                                    );
                            }
                            r
                        }
                        AppRoute::Commands => {
                            let mid_c = selected_machine
                                .as_ref()
                                .map(|m| m.id.clone())
                                .unwrap_or_default();
                            right.child(
                                AppButton::new("hdr-cmds-add")
                                    .primary()
                                    .icon(IconName::Plus)
                                    .label("Add Command")
                                    .on_click(move |_, window, cx| {
                                        open_command_dialog(
                                            store_add_mcmd.clone(),
                                            None,
                                            CommandScope::Machine,
                                            Some(mid_c.clone()),
                                            None,
                                            None,
                                            window,
                                            cx,
                                        );
                                    }),
                            )
                        }
                        AppRoute::Workflows => right
                            .child(
                                AppButton::new("hdr-wf-refresh")
                                    .outline()
                                    .icon(IconName::RefreshCw)
                                    .label("Refresh")
                                    .on_click(move |_, _, cx| {
                                        store_refresh_wf.update(cx, |s, cx| {
                                            s.refresh_workflows(cx);
                                        });
                                    }),
                            )
                            .child(
                                AppButton::new("hdr-wf-new")
                                    .primary()
                                    .icon(IconName::Plus)
                                    .label("New Workflow")
                                    .on_click(move |_, _, cx| {
                                        store_add_wf.update(cx, |s, cx| {
                                            s.open_workflow_editor(None, false, None, cx);
                                        });
                                    }),
                            ),
                        AppRoute::WorkflowEditor => right
                            .child(
                                AppButton::new("hdr-wfe-cancel")
                                    .outline()
                                    .label("Cancel")
                                    .on_click(move |_, _, cx| {
                                        store_wfe_cancel.update(cx, |s, cx| {
                                            s.close_workflow_editor(cx);
                                        });
                                    }),
                            )
                            .child(
                                AppButton::new("hdr-wfe-save")
                                    .primary()
                                    .icon(IconName::Save)
                                    .label("Save Workflow")
                                    .on_click(move |_, _, cx| {
                                        store_wfe_save.update(cx, |s, cx| {
                                            s.workflow_editor_save_nonce =
                                                s.workflow_editor_save_nonce.wrapping_add(1);
                                            cx.notify();
                                        });
                                    }),
                            ),
                        AppRoute::OpenPorts => {
                            let scanned_label = if ports_scanning {
                                "Scanning...".to_string()
                            } else if let Some(ts) = ports_scanned_at {
                                let secs = chrono::Utc::now()
                                    .signed_duration_since(ts)
                                    .num_seconds()
                                    .max(0);
                                if secs < 3 {
                                    "Scanned just now".to_string()
                                } else if secs < 60 {
                                    format!("Scanned {}s ago", secs)
                                } else {
                                    format!("Scanned {}m ago", secs / 60)
                                }
                            } else {
                                "Not scanned".to_string()
                            };
                            right
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(pal.on_surface_variant)
                                        .child(scanned_label),
                                )
                                .child(
                                    AppButton::new("hdr-refresh-ports")
                                        .primary()
                                        .disabled(ports_scanning)
                                        .icon(IconName::RefreshCw)
                                        .label("Refresh")
                                        .on_click(move |_, _, cx| {
                                            store_refresh_ports.update(cx, |s, cx| {
                                                s.refresh_open_ports(cx);
                                            });
                                        }),
                                )
                        }
                        AppRoute::Services => {
                            let scanned_label = if services_scanning {
                                "Scanning...".to_string()
                            } else if let Some(ts) = services_scanned_at {
                                let secs = chrono::Utc::now()
                                    .signed_duration_since(ts)
                                    .num_seconds()
                                    .max(0);
                                if secs < 3 {
                                    "Scanned just now".to_string()
                                } else if secs < 60 {
                                    format!("Scanned {}s ago", secs)
                                } else {
                                    format!("Scanned {}m ago", secs / 60)
                                }
                            } else {
                                "Not scanned".to_string()
                            };
                            right
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(pal.on_surface_variant)
                                        .child(scanned_label),
                                )
                                .child(
                                    AppButton::new("hdr-refresh-services")
                                        .outline()
                                        .disabled(services_scanning)
                                        .icon(IconName::RefreshCw)
                                        .label("Refresh")
                                        .on_click(move |_, _, cx| {
                                            store_refresh_services.update(cx, |s, cx| {
                                                s.refresh_services(cx);
                                            });
                                        }),
                                )
                                .child(
                                    AppButton::new("hdr-add-service")
                                        .primary()
                                        .icon(IconName::Plus)
                                        .label("Add Service")
                                        .tooltip("Add a custom service to the selected machine")
                                        .on_click(move |_, window, cx| {
                                            open_service_dialog(
                                                store_add_service.clone(),
                                                None,
                                                window,
                                                cx,
                                            );
                                        }),
                                )
                        }
                        AppRoute::Processes => right
                            .child(
                                div()
                                    .px_2p5()
                                    .py_1()
                                    .rounded(DesignTokens::RADIUS_PILL)
                                    .bg(if running_count > 0 {
                                        pal.success_container
                                    } else {
                                        pal.tag_bg
                                    })
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(if running_count > 0 {
                                        pal.on_success_container
                                    } else {
                                        pal.on_surface_variant
                                    })
                                    .child(format!("{} running", running_count)),
                            )
                            .child(
                                AppButton::new("hdr-clear-history")
                                    .outline()
                                    .label("Clear History")
                                    .on_click(move |_, _, cx| {
                                        store_clear_hist.update(cx, |s, cx| {
                                            s.clear_execution_history(cx);
                                        });
                                    }),
                            ),
                        AppRoute::Settings => right.child(
                            AppButton::new("hdr-save-settings")
                                .primary()
                                .label("Save Changes")
                                .on_click(move |_, window, cx| {
                                    store_save_settings.update(cx, |s, cx| {
                                        s.save_settings(window, cx);
                                    });
                                }),
                        ),
                    }),
            )
    }
}
