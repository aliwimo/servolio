use crate::app::{AppRoute, AppStore};
use crate::entities::{Machine, MachineOverviewTab, MachineStatus};
use crate::pages::{
    commands::CommandsPage, open_ports::OpenPortsPage, services::ServicesPage,
    workflows::WorkflowsPage,
};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{
    AppButton, empty_state, grouped_list_card, mono_text, numeric_badge, page_container,
    project_card, section_header,
};
use crate::widgets::project_dialog::open_project_dialog;
use gpui::{
    App, Context, Entity, HighlightStyle, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, StyledText, Window, div, prelude::FluentBuilder as _, px,
    relative,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Disableable, Icon, Sizable};

pub struct MachineOverviewPage {
    store: Entity<AppStore>,
    commands_page: Entity<CommandsPage>,
    workflows_page: Entity<WorkflowsPage>,
    open_ports_page: Entity<OpenPortsPage>,
    services_page: Entity<ServicesPage>,
}

impl MachineOverviewPage {
    pub fn new(
        store: Entity<AppStore>,
        commands_page: Entity<CommandsPage>,
        workflows_page: Entity<WorkflowsPage>,
        open_ports_page: Entity<OpenPortsPage>,
        services_page: Entity<ServicesPage>,
    ) -> Self {
        Self {
            store,
            commands_page,
            workflows_page,
            open_ports_page,
            services_page,
        }
    }

    fn spec_cell(
        label: &'static str,
        value: String,
        icon: IconName,
        with_left_border: bool,
        cx: &App,
    ) -> impl IntoElement {
        let pal = studio_palette(cx);
        div()
            .flex_1()
            .min_w_0()
            .p_4()
            .when(with_left_border, |d| {
                d.border_l_1().border_color(pal.outline_variant)
            })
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
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(pal.on_surface_variant)
                            .child(label),
                    )
                    .child(Icon::new(icon).small().text_color(pal.on_surface_variant)),
            )
            .child(
                div()
                    .text_size(px(15.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(pal.on_surface)
                    .truncate()
                    .child(value),
            )
    }

    fn usage_bar_cell(
        label: &'static str,
        pct: u32,
        pct_highlight: bool,
        detail: String,
        with_left_border: bool,
        cx: &App,
    ) -> impl IntoElement {
        let pal = studio_palette(cx);
        let clamped = pct.min(100);
        let ratio = clamped as f32 / 100.0;
        let pct_color = if pct_highlight {
            pal.text_accent
        } else {
            pal.on_surface
        };

        div()
            .flex_1()
            .min_w_0()
            .p_4()
            .when(with_left_border, |d| {
                d.border_l_1().border_color(pal.outline_variant)
            })
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(pal.on_surface_variant)
                            .child(label),
                    )
                    .child(
                        mono_text(format!("{}%", clamped), cx)
                            .text_xs()
                            .text_color(pct_color),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .h(px(8.0))
                    .rounded_full()
                    .bg(pal.tag_bg)
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(relative(ratio))
                            .rounded_full()
                            .bg(pal.primary),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(pal.on_surface_variant)
                    .truncate()
                    .child(detail),
            )
    }

    fn format_rate(bytes_per_sec: u64) -> String {
        if bytes_per_sec >= 1024 * 1024 {
            format!("{:.1} MB/s", bytes_per_sec as f64 / (1024.0 * 1024.0))
        } else if bytes_per_sec >= 1024 {
            format!("{:.1} KB/s", bytes_per_sec as f64 / 1024.0)
        } else {
            format!("{} B/s", bytes_per_sec)
        }
    }

    /// Gate shown in place of telemetry, monitoring and projects for a remote machine that
    /// is not connected: everything it reports needs a live SSH session.
    fn disconnected_state(&self, machine: &Machine, cx: &App) -> impl IntoElement {
        let pal = studio_palette(cx);
        let store_connect = self.store.clone();
        let mid_connect = machine.id.clone();
        let is_connecting = matches!(machine.status, MachineStatus::Connecting);
        let prefix = "Connect to ";
        let target = machine.display_target();
        let target_range = prefix.len()..prefix.len() + target.len();

        div()
            .max_w(px(440.0))
            .flex()
            .flex_col()
            .items_center()
            .gap(DesignTokens::GAP_MD)
            .child(
                div()
                    .size(px(56.0))
                    .rounded(DesignTokens::RADIUS_LG)
                    .bg(pal.tag_bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(IconName::Link2Off)
                            .large()
                            .text_color(pal.on_surface_variant),
                    ),
            )
            .child(
                div()
                    .text_size(px(20.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(pal.on_surface)
                    .child("Machine disconnected"),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .line_height(px(22.0))
                    .text_color(pal.on_surface_variant)
                    .text_center()
                    .child(
                        StyledText::new(format!(
                            "Connect to {target} to access its overview, projects, and commands."
                        ))
                        .with_highlights([(
                            target_range.clone(),
                            HighlightStyle {
                                color: Some(pal.on_surface),
                                ..Default::default()
                            },
                        )])
                        .with_font_family_overrides([(
                            target_range,
                            cx.theme().mono_font_family.clone(),
                        )]),
                    ),
            )
            .child(
                div().pt_2().child(
                    AppButton::new("mo-conn-connect")
                        .primary()
                        .icon(IconName::PlugZap)
                        .label(if is_connecting {
                            "Connecting..."
                        } else {
                            "Connect"
                        })
                        .disabled(is_connecting)
                        .on_click(move |_, _, cx| {
                            store_connect.update(cx, |s, cx| {
                                s.connect_machine(&mid_connect, cx);
                            });
                        }),
                ),
            )
    }
}

impl Render for MachineOverviewPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);
        let state = self.store.read(cx);
        let Some(machine) = state.selected_machine().cloned() else {
            return div()
                .p(DesignTokens::PAGE_PADDING)
                .child(empty_state(
                    "No machine selected",
                    "Select a machine from the sidebar.",
                    IconName::HardDrive,
                    cx,
                ))
                .into_any_element();
        };

        if !machine.is_local() && !machine.status.is_online() {
            return div()
                .id("machine-overview-disconnected")
                .size_full()
                .p(DesignTokens::PAGE_PADDING)
                .flex()
                .items_center()
                .justify_center()
                .child(self.disconnected_state(&machine, cx))
                .into_any_element();
        }

        let active_tab = state.machine_overview_tab;
        let apps: Vec<_> = state
            .applications
            .iter()
            .filter(|a| a.machine_id == machine.id)
            .cloned()
            .collect();
        let app_count = apps.len();
        let port_count = state
            .open_ports
            .iter()
            .filter(|p| p.machine_id == machine.id)
            .count();
        let running_services_count = state
            .services
            .iter()
            .filter(|s| s.machine_id == machine.id && s.running)
            .count();

        let hostname = machine
            .metrics
            .as_ref()
            .map(|m| m.hostname.clone())
            .unwrap_or_else(|| machine.host.clone());
        let os_arch = machine
            .metrics
            .as_ref()
            .map(|m| format!("{} · {}", m.os, m.arch))
            .unwrap_or_else(|| "—".to_string());
        let cores_val = machine
            .metrics
            .as_ref()
            .map(|m| format!("{} cores", m.cpu_cores))
            .unwrap_or_else(|| "—".to_string());
        let uptime_val = machine
            .metrics
            .as_ref()
            .map(|m| m.uptime_display.clone())
            .unwrap_or_else(|| "—".to_string());

        // Live telemetry values
        let (
            cpu_pct,
            cpu_detail,
            mem_pct,
            mem_detail,
            disk_pct,
            disk_detail,
            rx_txt,
            tx_txt,
            net_sub,
        ) = if let Some(ref mt) = machine.metrics {
            let mpct = if mt.total_memory_mb > 0 {
                ((mt.used_memory_mb as f64 / mt.total_memory_mb as f64) * 100.0).round() as u32
            } else {
                0
            };
            let used_gb = mt.used_memory_mb as f64 / 1024.0;
            let total_gb = (mt.total_memory_mb as f64 / 1024.0).round() as u64;
            let cached_gb = mt.cached_memory_mb as f64 / 1024.0;
            let m_det = if mt.cached_memory_mb > 0 {
                format!(
                    "{:.1} / {} GB · {:.1} GB cached",
                    used_gb, total_gb, cached_gb
                )
            } else if mt.total_memory_mb > 0 {
                format!("{:.1} / {} GB", used_gb, total_gb)
            } else {
                "—".to_string()
            };

            let dpct = if mt.disk_total_gb > 0 {
                ((mt.disk_used_gb as f64 / mt.disk_total_gb as f64) * 100.0).round() as u32
            } else {
                0
            };
            let d_det = if mt.disk_total_gb > 0 {
                format!(
                    "{} / {} GB · {}",
                    mt.disk_used_gb, mt.disk_total_gb, mt.disk_fs_label
                )
            } else {
                "—".to_string()
            };

            (
                mt.cpu_usage_pct,
                format!("Load {} · {} cores", mt.load_avg, mt.cpu_cores),
                mpct,
                m_det,
                dpct,
                d_det,
                format!("↓ {}", Self::format_rate(mt.net_rx_bytes_per_sec)),
                format!("↑ {}", Self::format_rate(mt.net_tx_bytes_per_sec)),
                format!("{} · {}", mt.net_iface, mt.net_ip),
            )
        } else {
            (
                0,
                "Offline".to_string(),
                0,
                "Offline".to_string(),
                0,
                "Offline".to_string(),
                "↓ 0 B/s".to_string(),
                "↑ 0 B/s".to_string(),
                machine.display_target(),
            )
        };

        let store_ports = self.store.clone();
        let store_services_link = self.store.clone();
        let store_add_proj = self.store.clone();
        let store_all_projs = self.store.clone();

        let make_tab = |id: &'static str,
                        label: &'static str,
                        icon: IconName,
                        badge: Option<usize>,
                        tab: MachineOverviewTab,
                        cx: &App| {
            let is_active = active_tab == tab;
            let store_t = self.store.clone();
            div()
                .id(id)
                .pb_2p5()
                .cursor_pointer()
                .flex()
                .items_center()
                .gap_1p5()
                .border_b_2()
                .border_color(if is_active {
                    pal.primary
                } else {
                    gpui::transparent_black()
                })
                .text_sm()
                .font_weight(if is_active {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::MEDIUM
                })
                .text_color(if is_active {
                    pal.on_surface
                } else {
                    pal.on_surface_variant
                })
                .hover(move |s| s.text_color(pal.on_surface))
                .on_click(move |_, _, cx| {
                    store_t.update(cx, |s, cx| {
                        s.set_machine_overview_tab(tab, cx);
                    });
                })
                .child(Icon::new(icon).xsmall().text_color(if is_active {
                    pal.text_accent
                } else {
                    pal.on_surface_variant
                }))
                .child(label)
                .when_some(badge, |d, count| {
                    d.child(numeric_badge(count.to_string(), cx))
                })
        };

        let tab_bar = div()
            .w_full()
            .flex_shrink_0()
            .px(DesignTokens::PAGE_PADDING)
            .pt(DesignTokens::GAP_MD)
            .child(
                div()
                    .w_full()
                    .max_w(DesignTokens::PAGE_MAX_WIDTH)
                    .mx_auto()
                    .border_b_1()
                    .border_color(pal.outline_variant)
                    .flex()
                    .items_center()
                    .gap_5()
                    .child(make_tab(
                        "mo-tab-projects",
                        "Projects",
                        IconName::Folder,
                        Some(app_count),
                        MachineOverviewTab::Projects,
                        cx,
                    ))
                    .child(make_tab(
                        "mo-tab-commands",
                        "Commands",
                        IconName::Code,
                        None,
                        MachineOverviewTab::Commands,
                        cx,
                    ))
                    .child(make_tab(
                        "mo-tab-workflows",
                        "Workflows",
                        IconName::ListChecks,
                        None,
                        MachineOverviewTab::Workflows,
                        cx,
                    ))
                    .child(make_tab(
                        "mo-tab-ports",
                        "Ports",
                        IconName::Network,
                        None,
                        MachineOverviewTab::Ports,
                        cx,
                    ))
                    .child(make_tab(
                        "mo-tab-services",
                        "Services",
                        IconName::Database,
                        None,
                        MachineOverviewTab::Services,
                        cx,
                    )),
            );

        if active_tab != MachineOverviewTab::Projects {
            let tab_content = match active_tab {
                MachineOverviewTab::Commands => self.commands_page.clone().into_any_element(),
                MachineOverviewTab::Workflows => self.workflows_page.clone().into_any_element(),
                MachineOverviewTab::Ports => self.open_ports_page.clone().into_any_element(),
                MachineOverviewTab::Services => self.services_page.clone().into_any_element(),
                MachineOverviewTab::Projects => unreachable!(),
            };
            return div()
                .size_full()
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(tab_bar)
                .child(div().flex_1().min_h_0().w_full().child(tab_content))
                .into_any_element();
        }

        div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(tab_bar)
            .child(
                div()
                    .id("machine-overview-scroll")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scrollbar()
                    .p(DesignTokens::PAGE_PADDING)
                    .child(
                page_container()
                    .gap(DesignTokens::GAP_XL)
                    // 1. Machine Telemetry Strip (Grouped 4-column card with vertical hairlines)
                    .child(
                        grouped_list_card(cx).child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .child(Self::spec_cell(
                                    "HOSTNAME",
                                    hostname,
                                    IconName::Server,
                                    false,
                                    cx,
                                ))
                                .child(Self::spec_cell(
                                    "OPERATING SYSTEM",
                                    os_arch,
                                    if machine.is_local() {
                                        IconName::Laptop
                                    } else {
                                        IconName::Server
                                    },
                                    true,
                                    cx,
                                ))
                                .child(Self::spec_cell(
                                    "CPU",
                                    cores_val,
                                    IconName::Cpu,
                                    true,
                                    cx,
                                ))
                                .child(Self::spec_cell(
                                    "UPTIME",
                                    uptime_val,
                                    IconName::Clock,
                                    true,
                                    cx,
                                )),
                        ),
                    )
                    // 2. Live System Monitoring Strip (`Live · 2s` + `N open ports →`)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(DesignTokens::GAP_MD)
                            .child(
                                div()
                                    .px_1()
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
                                                    .text_size(px(15.0))
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(pal.on_surface)
                                                    .child("System Monitoring"),
                                            )
                                            .child(
                                                div()
                                                    .px_2p5()
                                                    .py(px(2.0))
                                                    .rounded(DesignTokens::RADIUS_PILL)
                                                    .bg(pal.success_container)
                                                    .text_color(pal.on_success_container)
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .child(
                                                        div()
                                                            .size(px(6.0))
                                                            .rounded_full()
                                                            .bg(pal.success),
                                                    )
                                                    .child("Live · 2s"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_4()
                                            .child(
                                                div()
                                                    .id("mo-services-link")
                                                    .cursor_pointer()
                                                    .text_size(px(13.0))
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .text_color(pal.text_accent)
                                                    .hover(|s| s.opacity(0.8))
                                                    .on_click(move |_, _, cx| {
                                                        store_services_link.update(cx, |s, cx| {
                                                            s.set_machine_overview_tab(
                                                                MachineOverviewTab::Services,
                                                                cx,
                                                            );
                                                        });
                                                    })
                                                    .child(format!(
                                                        "{} service{} running →",
                                                        running_services_count,
                                                        if running_services_count == 1 {
                                                            ""
                                                        } else {
                                                            "s"
                                                        }
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .id("mo-open-ports-link")
                                                    .cursor_pointer()
                                                    .text_size(px(13.0))
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .text_color(pal.text_accent)
                                                    .hover(|s| s.opacity(0.8))
                                                    .on_click(move |_, _, cx| {
                                                        store_ports.update(cx, |s, cx| {
                                                            s.set_machine_overview_tab(
                                                                MachineOverviewTab::Ports,
                                                                cx,
                                                            );
                                                        });
                                                    })
                                                    .child(format!(
                                                        "{} open port{} →",
                                                        port_count,
                                                        if port_count == 1 { "" } else { "s" }
                                                    )),
                                            ),
                                    ),
                            )
                            .child(
                                grouped_list_card(cx).child(
                                    div()
                                        .w_full()
                                        .flex()
                                        .flex_row()
                                        .child(Self::usage_bar_cell(
                                            "CPU USAGE",
                                            cpu_pct,
                                            true,
                                            cpu_detail,
                                            false,
                                            cx,
                                        ))
                                        .child(Self::usage_bar_cell(
                                            "MEMORY (RAM)",
                                            mem_pct,
                                            true,
                                            mem_detail,
                                            true,
                                            cx,
                                        ))
                                        .child(Self::usage_bar_cell(
                                            "DISK STORAGE",
                                            disk_pct,
                                            false,
                                            disk_detail,
                                            true,
                                            cx,
                                        ))
                                        // Network I/O cell
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .p_4()
                                                .border_l_1()
                                                .border_color(pal.outline_variant)
                                                .flex()
                                                .flex_col()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_center()
                                                        .justify_between()
                                                        .gap_2()
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(
                                                                    gpui::FontWeight::SEMIBOLD,
                                                                )
                                                                .text_color(pal.on_surface_variant)
                                                                .child("NETWORK I/O"),
                                                        )
                                                        .child(
                                                            Icon::new(IconName::ArrowUpDown)
                                                                .small()
                                                                .text_color(pal.text_accent),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .flex()
                                                        .items_baseline()
                                                        .gap_1p5()
                                                        .child(
                                                            mono_text(rx_txt, cx)
                                                                .text_xs()
                                                                .font_weight(
                                                                    gpui::FontWeight::MEDIUM,
                                                                )
                                                                .text_color(pal.on_surface),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(pal.on_surface_variant)
                                                                .child("·"),
                                                        )
                                                        .child(
                                                            mono_text(tx_txt, cx)
                                                                .text_xs()
                                                                .font_weight(
                                                                    gpui::FontWeight::MEDIUM,
                                                                )
                                                                .text_color(pal.on_surface),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(pal.on_surface_variant)
                                                        .truncate()
                                                        .child(net_sub),
                                                ),
                                        ),
                                ),
                            ),
                    )
                    // 3. Projects section (2-column grid matching Stitch)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(DesignTokens::GAP_MD)
                            .child(section_header(
                                "Projects",
                                Some(app_count),
                                Some(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .when(app_count > 6, |d| {
                                            d.child(
                                                AppButton::new("mo-view-all-projs")
                                                    .ghost()
                                                    .sm()
                                                    .label("Browse All →")
                                                    .on_click(move |_, _, cx| {
                                                        store_all_projs.update(cx, |s, cx| {
                                                            s.navigate(AppRoute::Projects, cx);
                                                        });
                                                    }),
                                            )
                                        })
                                        .child(
                                            AppButton::new("mo-add-proj-btn")
                                                .outline()
                                                .sm()
                                                .icon(IconName::Plus)
                                                .label("Add Project")
                                                .on_click(move |_, window, cx| {
                                                    open_project_dialog(
                                                        store_add_proj.clone(),
                                                        None,
                                                        window,
                                                        cx,
                                                    );
                                                }),
                                        )
                                        .into_any_element(),
                                ),
                                cx,
                            ))
                            .when(apps.is_empty(), |el| {
                                el.child(empty_state(
                                    "No projects on this machine",
                                    "Click 'Add Project' above to register or discover a project directory.",
                                    IconName::Folder,
                                    cx,
                                ))
                            })
                            .when(!apps.is_empty(), |el| {
                                el.child(
                                    div()
                                        .w_full()
                                        .grid()
                                        .grid_cols(2)
                                        .gap(DesignTokens::GAP_MD)
                                        .children(apps.iter().take(6).enumerate().map(
                                            |(idx, app)| {
                                                let cmd_count =
                                                    state.commands_for_project(&app.id).len();
                                                let is_running =
                                                    state.is_application_running(&app.id);
                                                project_card(
                                                    "mo-recent-app",
                                                    idx,
                                                    app,
                                                    cmd_count,
                                                    is_running,
                                                    self.store.clone(),
                                                    cx,
                                                )
                                            },
                                        )),
                                )
                            }),
                    ),
            ),
            )
            .into_any_element()
    }
}
