use crate::app::{AppRoute, AppStore};
use crate::entities::{CommandScope, MachineStatus};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::numeric_badge;
use crate::widgets::{
    command_dialog::open_command_dialog, machine_dialog::open_machine_dialog,
    project_dialog::open_project_dialog,
};
use gpui::{
    Context, Entity, Hsla, InteractiveElement, IntoElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px, rgb,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, Sizable};

/// Left Navigation Rail (`224px`) matching the Servolio Studio Stitch redesign:
/// - Brand header (`terminal` badge + `Servolio` + `⌘K` pill)
/// - `WORKSPACE` section (`Overview`, `Processes` + numeric badge)
/// - `MACHINES` section (`+` button, each Machine with status dot and direct indented children:
///   Projects, `Commands` + count, `Open Ports` + count)
/// - Bottom `Settings` link with `⌘,` shortcut
pub struct AppSidebar {
    store: Entity<AppStore>,
}

impl AppSidebar {
    pub fn new(store: Entity<AppStore>) -> Self {
        Self { store }
    }
}

impl Render for AppSidebar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);
        let state = self.store.read(cx);
        let route = state.route.clone();
        let selected_machine_id = state.selected_machine_id.clone();
        let machines = state.machines.clone();
        let applications = state.applications.clone();
        let running_count = state.running_executions().len();
        let show_search = state.settings.show_command_bar;

        let is_overview = matches!(route, AppRoute::Overview);
        let is_processes = matches!(route, AppRoute::Processes);
        let is_settings = matches!(route, AppRoute::Settings);

        let store_brand = self.store.clone();
        let store_search = self.store.clone();
        let store_ov = self.store.clone();
        let store_proc = self.store.clone();
        let store_add_machine = self.store.clone();
        let store_settings = self.store.clone();

        // Build per-machine navigation blocks
        let mut machine_blocks = Vec::with_capacity(machines.len());
        for machine in &machines {
            let mid = machine.id.clone();
            let is_local = machine.is_local();
            let is_machine_active =
                selected_machine_id == mid && matches!(route, AppRoute::MachineOverview);

            let machine_apps: Vec<_> = applications
                .iter()
                .filter(|a| a.machine_id == mid)
                .cloned()
                .collect();

            let dot_color = match machine.status {
                MachineStatus::Online => pal.success,
                MachineStatus::Connecting => pal.warning,
                MachineStatus::Error(_) => pal.error,
                MachineStatus::Offline => pal.outline.opacity(0.55),
            };
            let machine_icon = if is_local {
                IconName::Laptop
            } else {
                IconName::Server
            };

            let is_expanded = state.expanded_machines.contains(&mid);
            let chevron_icon = if is_expanded {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            };
            let store_chev = self.store.clone();
            let mid_chev = mid.clone();

            let store_m_click = self.store.clone();
            let mid_click = mid.clone();
            let m_ctx = machine.clone();
            let store_m_ctx = self.store.clone();

            let machine_row = div()
                .id(SharedString::from(format!("nav-machine-{}", mid)))
                .w_full()
                .px_2()
                .py_2()
                .rounded(DesignTokens::RADIUS_MD)
                .cursor_pointer()
                .when(is_machine_active, |d| {
                    d.bg(pal.card).shadow_xs().text_color(pal.on_surface)
                })
                .when(!is_machine_active, |d| {
                    d.text_color(pal.on_surface_variant)
                        .hover(move |s| s.bg(pal.card_hover).text_color(pal.on_surface))
                })
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .on_click(move |_, _, cx| {
                    store_m_click.update(cx, |s, cx| {
                        s.select_machine(mid_click.clone(), cx);
                        s.navigate(AppRoute::MachineOverview, cx);
                    });
                })
                .context_menu(move |mut menu, _, _| {
                    let m_c = m_ctx.clone();
                    let mid_c = m_c.id.clone();
                    let is_online = m_c.status.is_online();
                    let is_rem = !m_c.is_local();

                    let s_ov = store_m_ctx.clone();
                    let mid_ov = mid_c.clone();
                    let s_proj = store_m_ctx.clone();
                    let mid_pr = mid_c.clone();
                    let s_add_p = store_m_ctx.clone();
                    let mid_add_p = mid_c.clone();

                    menu = menu
                        .item(
                            PopupMenuItem::new("Machine overview")
                                .icon(IconName::LayoutDashboard)
                                .on_click(move |_, _, cx| {
                                    s_ov.update(cx, |s, cx| {
                                        s.select_machine(mid_ov.clone(), cx);
                                        s.navigate(AppRoute::MachineOverview, cx);
                                    });
                                }),
                        )
                        .item(
                            PopupMenuItem::new("Browse projects")
                                .icon(IconName::Folder)
                                .on_click(move |_, _, cx| {
                                    s_proj.update(cx, |s, cx| {
                                        s.select_machine(mid_pr.clone(), cx);
                                        s.navigate(AppRoute::Projects, cx);
                                    });
                                }),
                        )
                        .item(
                            PopupMenuItem::new("Add project...")
                                .icon(IconName::Plus)
                                .on_click(move |_, window, cx| {
                                    s_add_p.update(cx, |s, cx| {
                                        s.select_machine(mid_add_p.clone(), cx);
                                    });
                                    open_project_dialog(s_add_p.clone(), None, window, cx);
                                }),
                        );

                    if is_rem {
                        let s_conn = store_m_ctx.clone();
                        let mid_conn = mid_c.clone();
                        let s_edit = store_m_ctx.clone();
                        let m_edit = m_c.clone();
                        let s_del = store_m_ctx.clone();
                        let mid_del = mid_c.clone();

                        menu = menu
                            .separator()
                            .item(
                                PopupMenuItem::new(if is_online {
                                    "Disconnect"
                                } else {
                                    "Connect"
                                })
                                .icon(IconName::Network)
                                .on_click(move |_, _, cx| {
                                    s_conn.update(cx, |s, cx| {
                                        if is_online {
                                            s.disconnect_machine(&mid_conn, cx);
                                        } else {
                                            s.connect_machine(&mid_conn, cx);
                                        }
                                    });
                                }),
                            )
                            .item(
                                PopupMenuItem::new("Edit machine")
                                    .icon(IconName::Settings2)
                                    .on_click(move |_, window, cx| {
                                        open_machine_dialog(
                                            s_edit.clone(),
                                            Some(m_edit.clone()),
                                            window,
                                            cx,
                                        );
                                    }),
                            )
                            .separator()
                            .item(
                                PopupMenuItem::new("Delete machine")
                                    .icon(IconName::Trash)
                                    .on_click(move |_, window, cx| {
                                        AppStore::request_delete_machine(
                                            s_del.clone(),
                                            mid_del.clone(),
                                            window,
                                            cx,
                                        );
                                    }),
                            );
                    }
                    menu
                })
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id(SharedString::from(format!("nav-chev-{}", mid)))
                                .size(px(14.0))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_color(pal.on_surface_variant)
                                .hover(|s| s.text_color(pal.on_surface))
                                .on_click(move |_, _, cx| {
                                    cx.stop_propagation();
                                    store_chev.update(cx, |s, cx| {
                                        s.toggle_machine_expanded(mid_chev.clone(), cx);
                                    });
                                })
                                .child(
                                    Icon::new(chevron_icon)
                                        .xsmall()
                                        .text_color(pal.on_surface_variant),
                                ),
                        )
                        .child(
                            Icon::new(machine_icon)
                                .small()
                                .text_color(if is_machine_active {
                                    pal.text_accent
                                } else {
                                    pal.on_surface_variant
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .truncate()
                                .child(machine.name.clone()),
                        ),
                )
                .child(div().size(px(8.0)).rounded_full().bg(dot_color));

            // Indented direct children under each machine: Projects, Commands, Open Ports
            let mut sub_rows = Vec::new();
            for app in machine_apps {
                let aid = app.id.clone();
                let aid_click = aid.clone();
                let is_app_active =
                    matches!(&route, AppRoute::ProjectDetail(active_id) if active_id == &aid);
                let is_app_running = state.is_application_running(&aid);
                let accent: Hsla = rgb(app.color().hex).into();
                let icon_name = app.icon();

                let store_app = self.store.clone();
                let store_ctx_open = self.store.clone();
                let store_ctx_edit = self.store.clone();
                let store_ctx_del = self.store.clone();
                let app_ctx_edit = app.clone();
                let aid_ctx_open = aid.clone();
                let aid_ctx_del = aid.clone();

                sub_rows.push(
                    div()
                        .id(SharedString::from(format!("nav-proj-{}-{}", mid, aid)))
                        .w_full()
                        .px_2()
                        .py_1()
                        .rounded(DesignTokens::RADIUS_MD)
                        .cursor_pointer()
                        .when(is_app_active, |d| {
                            d.bg(pal.card).shadow_xs().text_color(pal.on_surface)
                        })
                        .when(!is_app_active, |d| {
                            d.text_color(pal.on_surface_variant)
                                .hover(move |s| s.bg(pal.card_hover).text_color(pal.on_surface))
                        })
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .on_click(move |_, _, cx| {
                            store_app.update(cx, |s, cx| {
                                s.select_application(Some(aid_click.clone()), true, cx);
                            });
                        })
                        .context_menu(move |menu, _, _| {
                            let s_open = store_ctx_open.clone();
                            let a_open = aid_ctx_open.clone();
                            let s_edit = store_ctx_edit.clone();
                            let a_edit = app_ctx_edit.clone();
                            let s_del = store_ctx_del.clone();
                            let a_del = aid_ctx_del.clone();
                            menu.item(
                                PopupMenuItem::new("Open project")
                                    .icon(IconName::FolderOpen)
                                    .on_click(move |_, _, cx| {
                                        s_open.update(cx, |s, cx| {
                                            s.select_application(Some(a_open.clone()), true, cx);
                                        });
                                    }),
                            )
                            .item(
                                PopupMenuItem::new("Customize appearance")
                                    .icon(IconName::Palette)
                                    .on_click(move |_, window, cx| {
                                        open_project_dialog(
                                            s_edit.clone(),
                                            Some(a_edit.clone()),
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
                                            s_del.clone(),
                                            a_del.clone(),
                                            window,
                                            cx,
                                        );
                                    }),
                            )
                        })
                        .child(
                            div()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(Icon::new(icon_name).xsmall().text_color(accent))
                                .child(
                                    div().text_size(px(13.0)).truncate().child(app.name.clone()),
                                ),
                        )
                        .when(is_app_running, |d| {
                            d.child(div().size(px(6.0)).rounded_full().bg(pal.success))
                        })
                        .into_any_element(),
                );
            }

            // Commands row under machine
            let is_commands_active =
                selected_machine_id == mid && matches!(route, AppRoute::Commands);
            let store_cmds = self.store.clone();
            let store_cmds_ctx = self.store.clone();
            let mid_cmds = mid.clone();
            let mid_cmds_ctx = mid.clone();

            sub_rows.push(
                div()
                    .id(SharedString::from(format!("nav-cmds-{}", mid)))
                    .w_full()
                    .px_2()
                    .py_1()
                    .rounded(DesignTokens::RADIUS_MD)
                    .cursor_pointer()
                    .when(is_commands_active, |d| {
                        d.bg(pal.card).shadow_xs().text_color(pal.on_surface)
                    })
                    .when(!is_commands_active, |d| {
                        d.text_color(pal.on_surface_variant)
                            .hover(move |s| s.bg(pal.card_hover).text_color(pal.on_surface))
                    })
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .on_click(move |_, _, cx| {
                        store_cmds.update(cx, |s, cx| {
                            s.select_machine(mid_cmds.clone(), cx);
                            s.navigate(AppRoute::Commands, cx);
                        });
                    })
                    .context_menu(move |menu, _, _| {
                        let s_new = store_cmds_ctx.clone();
                        let m_new = mid_cmds_ctx.clone();
                        menu.item(
                            PopupMenuItem::new("New command...")
                                .icon(IconName::Plus)
                                .on_click(move |_, window, cx| {
                                    open_command_dialog(
                                        s_new.clone(),
                                        None,
                                        CommandScope::Machine,
                                        Some(m_new.clone()),
                                        None,
                                        None,
                                        window,
                                        cx,
                                    );
                                }),
                        )
                    })
                    .child(
                        div()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(Icon::new(IconName::Code).xsmall().text_color(
                                if is_commands_active {
                                    pal.text_accent
                                } else {
                                    pal.on_surface_variant
                                },
                            ))
                            .child(div().text_size(px(13.0)).truncate().child("Commands")),
                    )
                    .into_any_element(),
            );

            // Services row under machine
            let is_services_active =
                selected_machine_id == mid && matches!(route, AppRoute::Services);
            let store_services = self.store.clone();
            let mid_services = mid.clone();

            sub_rows.push(
                div()
                    .id(SharedString::from(format!("nav-services-{}", mid)))
                    .w_full()
                    .px_2()
                    .py_1()
                    .rounded(DesignTokens::RADIUS_MD)
                    .cursor_pointer()
                    .when(is_services_active, |d| {
                        d.bg(pal.card).shadow_xs().text_color(pal.on_surface)
                    })
                    .when(!is_services_active, |d| {
                        d.text_color(pal.on_surface_variant)
                            .hover(move |s| s.bg(pal.card_hover).text_color(pal.on_surface))
                    })
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .on_click(move |_, _, cx| {
                        store_services.update(cx, |s, cx| {
                            s.select_machine(mid_services.clone(), cx);
                            s.navigate(AppRoute::Services, cx);
                        });
                    })
                    .child(
                        div()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(Icon::new(IconName::Database).xsmall().text_color(
                                if is_services_active {
                                    pal.text_accent
                                } else {
                                    pal.on_surface_variant
                                },
                            ))
                            .child(div().text_size(px(13.0)).truncate().child("Services")),
                    )
                    .into_any_element(),
            );

            // Open Ports row under machine
            let is_ports_active =
                selected_machine_id == mid && matches!(route, AppRoute::OpenPorts);
            let store_ports = self.store.clone();
            let mid_ports = mid.clone();

            sub_rows.push(
                div()
                    .id(SharedString::from(format!("nav-ports-{}", mid)))
                    .w_full()
                    .px_2()
                    .py_1()
                    .rounded(DesignTokens::RADIUS_MD)
                    .cursor_pointer()
                    .when(is_ports_active, |d| {
                        d.bg(pal.card).shadow_xs().text_color(pal.on_surface)
                    })
                    .when(!is_ports_active, |d| {
                        d.text_color(pal.on_surface_variant)
                            .hover(move |s| s.bg(pal.card_hover).text_color(pal.on_surface))
                    })
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .on_click(move |_, _, cx| {
                        store_ports.update(cx, |s, cx| {
                            s.select_machine(mid_ports.clone(), cx);
                            s.navigate(AppRoute::OpenPorts, cx);
                        });
                    })
                    .child(
                        div()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(Icon::new(IconName::Network).xsmall().text_color(
                                if is_ports_active {
                                    pal.text_accent
                                } else {
                                    pal.on_surface_variant
                                },
                            ))
                            .child(div().text_size(px(13.0)).truncate().child("Ports")),
                    )
                    .into_any_element(),
            );

            machine_blocks.push(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(machine_row)
                    .when(is_expanded, |d| {
                        d.child(div().pl_4().flex().flex_col().gap_1().children(sub_rows))
                    }),
            );
        }

        div()
            .id("servolio-sidebar")
            .w(DesignTokens::NAV_SIDEBAR_WIDTH)
            .flex_shrink_0()
            .h_full()
            .bg(pal.surface_low)
            .border_r_1()
            .border_color(pal.outline_variant)
            .p_4()
            .flex()
            .flex_col()
            .justify_between()
            .gap_4()
            // Top & scrollable nav groups
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_6()
                    // Brand row: Emerald teal terminal badge + Servolio + ⌘K shortcut pill
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id("sidebar-brand")
                                            .cursor_pointer()
                                            .hover(|s| s.opacity(0.9))
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .on_click(move |_, _, cx| {
                                                store_brand.update(cx, |s, cx| {
                                                    s.navigate(AppRoute::Overview, cx);
                                                });
                                            })
                                            .child(
                                                div()
                                                    .size(DesignTokens::BRAND_ICON_SIZE)
                                                    .rounded(DesignTokens::RADIUS_MD)
                                                    .bg(pal.primary)
                                                    .shadow_xs()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        Icon::new(IconName::SquareTerminal)
                                                            .small()
                                                            .text_color(pal.on_primary),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(15.0))
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(pal.on_surface)
                                                    .child("Servolio"),
                                            ),
                                    ),
                            )
                            .when(show_search, |el| {
                                el.child(
                                    div()
                                        .id("sidebar-search-pill")
                                        .w_full()
                                        .px_2p5()
                                        .py_1p5()
                                        .rounded(DesignTokens::RADIUS_MD)
                                        .bg(pal.card)
                                        .border_1()
                                        .border_color(pal.outline_variant)
                                        .cursor_pointer()
                                        .hover(move |s| s.border_color(pal.primary))
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .on_click(move |_, _, cx| {
                                            store_search.update(cx, |s, cx| {
                                                s.command_center_open = true;
                                                cx.notify();
                                            });
                                        })
                                        .child(
                                            Icon::new(IconName::Search)
                                                .xsmall()
                                                .text_color(pal.on_surface_variant),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(pal.on_surface_variant)
                                                .truncate()
                                                .child("Search commands..."),
                                        ),
                                )
                            }),
                    )
                    // Scrollable WORKSPACE + MACHINES sections
                    .child(
                        div()
                            .id("sidebar-nav-scroll")
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .overflow_y_scrollbar()
                            .flex()
                            .flex_col()
                            .gap_6()
                            // WORKSPACE Nav
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .px_2()
                                            .pb_0p5()
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(pal.on_surface_variant)
                                            .child("WORKSPACE"),
                                    )
                                    .child(
                                        div()
                                            .id("nav-overview")
                                            .w_full()
                                            .px_2()
                                            .py_2()
                                            .rounded(DesignTokens::RADIUS_MD)
                                            .cursor_pointer()
                                            .when(is_overview, |d| {
                                                d.bg(pal.card)
                                                    .shadow_xs()
                                                    .text_color(pal.on_surface)
                                            })
                                            .when(!is_overview, |d| {
                                                d.text_color(pal.on_surface_variant).hover(
                                                    move |s| {
                                                        s.bg(pal.card_hover)
                                                            .text_color(pal.on_surface)
                                                    },
                                                )
                                            })
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .on_click(move |_, _, cx| {
                                                store_ov.update(cx, |s, cx| {
                                                    s.navigate(AppRoute::Overview, cx);
                                                });
                                            })
                                            .child(
                                                Icon::new(IconName::LayoutDashboard)
                                                    .small()
                                                    .text_color(if is_overview {
                                                        pal.text_accent
                                                    } else {
                                                        pal.on_surface_variant
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(13.0))
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .child("Overview"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("nav-processes")
                                            .w_full()
                                            .px_2()
                                            .py_2()
                                            .rounded(DesignTokens::RADIUS_MD)
                                            .cursor_pointer()
                                            .when(is_processes, |d| {
                                                d.bg(pal.card)
                                                    .shadow_xs()
                                                    .text_color(pal.on_surface)
                                            })
                                            .when(!is_processes, |d| {
                                                d.text_color(pal.on_surface_variant).hover(
                                                    move |s| {
                                                        s.bg(pal.card_hover)
                                                            .text_color(pal.on_surface)
                                                    },
                                                )
                                            })
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .on_click(move |_, _, cx| {
                                                store_proc.update(cx, |s, cx| {
                                                    s.navigate(AppRoute::Processes, cx);
                                                });
                                            })
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .child(
                                                        Icon::new(IconName::Activity)
                                                            .small()
                                                            .text_color(if is_processes {
                                                                pal.text_accent
                                                            } else {
                                                                pal.on_surface_variant
                                                            }),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(13.0))
                                                            .font_weight(gpui::FontWeight::MEDIUM)
                                                            .child("Running Commands"),
                                                    ),
                                            )
                                            .child(numeric_badge(running_count.to_string(), cx)),
                                    ),
                            )
                            // MACHINES Nav
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .px_2()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(pal.on_surface_variant)
                                                    .child("MACHINES"),
                                            )
                                            .child(
                                                div()
                                                    .id("sidebar-add-machine")
                                                    .p_0p5()
                                                    .rounded(DesignTokens::RADIUS_SM)
                                                    .cursor_pointer()
                                                    .text_color(pal.on_surface_variant)
                                                    .hover(move |s| {
                                                        s.bg(pal.card_hover)
                                                            .text_color(pal.on_surface)
                                                    })
                                                    .on_click(move |_, window, cx| {
                                                        open_machine_dialog(
                                                            store_add_machine.clone(),
                                                            None,
                                                            window,
                                                            cx,
                                                        );
                                                    })
                                                    .child(Icon::new(IconName::Plus).xsmall()),
                                            ),
                                    )
                                    .children(machine_blocks),
                            ),
                    ),
            )
            // Bottom Settings Link with ⌘,
            .child(
                div()
                    .w_full()
                    .pt_3()
                    .child(
                        div()
                            .id("sidebar-settings-btn")
                            .w_full()
                            .px_2()
                            .py_2()
                            .rounded(DesignTokens::RADIUS_MD)
                            .cursor_pointer()
                            .when(is_settings, |d| {
                                d.bg(pal.card).shadow_xs().text_color(pal.on_surface)
                            })
                            .when(!is_settings, |d| {
                                d.text_color(pal.on_surface_variant)
                                    .hover(move |s| s.bg(pal.card_hover).text_color(pal.on_surface))
                            })
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .on_click(move |_, _, cx| {
                                store_settings.update(cx, |s, cx| {
                                    s.navigate(AppRoute::Settings, cx);
                                });
                            })
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(Icon::new(IconName::Settings).small().text_color(
                                        if is_settings {
                                            pal.text_accent
                                        } else {
                                            pal.on_surface_variant
                                        },
                                    ))
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .child("Settings"),
                                    ),
                            ),
                    ),
            )
    }
}
