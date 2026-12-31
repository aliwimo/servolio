use crate::app::{AppRoute, AppStore};
use crate::entities::{CommandScope, MachineStatus};
use crate::shared::assets::APP_ICON_PATH;
use crate::shared::theme::DesignTokens;
use crate::ui::{AppButton, subtle_pill};
use crate::widgets::{command_dialog::open_command_dialog, machine_dialog::open_machine_dialog};
use gpui::{
    Context, Entity, Hsla, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, img, prelude::FluentBuilder as _, rgb,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::sidebar::{
    Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenu, SidebarMenuItem, SidebarToggleButton,
};
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};

pub struct AppSidebar {
    store: Entity<AppStore>,
    collapsed: bool,
}

impl AppSidebar {
    pub fn new(store: Entity<AppStore>) -> Self {
        Self {
            store,
            collapsed: false,
        }
    }
}

impl Render for AppSidebar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
        let is_machine_route = matches!(
            route,
            AppRoute::MachineOverview
                | AppRoute::Commands
                | AppRoute::Projects
                | AppRoute::ProjectDetail(_)
        );

        let collapsed = self.collapsed;

        // Header: Brand + Collapse button (+ optional search bar)
        let store_home = self.store.clone();
        let store_palette = self.store.clone();
        let header = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(DesignTokens::GAP_SM)
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .when(collapsed, |el| el.justify_center())
                    .gap(DesignTokens::GAP_SM)
                    .when(!collapsed, |el| {
                        el.child(
                            div()
                                .id("sidebar-brand")
                                .min_w_0()
                                .flex_1()
                                .cursor_pointer()
                                .hover(|s| s.opacity(0.85))
                                .flex()
                                .items_center()
                                .gap_2()
                                .on_click(move |_, _, cx| {
                                    store_home.update(cx, |s, cx| {
                                        s.navigate(AppRoute::Overview, cx);
                                    });
                                })
                                .child(
                                    img(APP_ICON_PATH)
                                        .size(DesignTokens::BRAND_ICON_SIZE)
                                        .rounded(DesignTokens::RADIUS_SM),
                                )
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(cx.theme().sidebar_foreground)
                                        .truncate()
                                        .child("Servolio"),
                                ),
                        )
                    })
                    .child(
                        SidebarToggleButton::new()
                            .collapsed(collapsed)
                            .accessibility_id("sidebar-toggle-btn")
                            .accessibility_label(if collapsed {
                                "Expand sidebar"
                            } else {
                                "Collapse sidebar"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.collapsed = !this.collapsed;
                                cx.notify();
                            })),
                    ),
            )
            .when(!collapsed && show_search, |el| {
                el.child(
                    div()
                        .id("sidebar-search-pill")
                        .w_full()
                        .h(DesignTokens::CONTROL_HEIGHT)
                        .px_2p5()
                        .rounded(DesignTokens::RADIUS_MD)
                        .bg(cx.theme().background)
                        .border_1()
                        .border_color(cx.theme().sidebar_border)
                        .cursor_pointer()
                        .hover(|s| s.border_color(cx.theme().ring))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .on_click(move |_, _, cx| {
                            store_palette.update(cx, |s, cx| {
                                s.command_center_open = true;
                                cx.notify();
                            });
                        })
                        .child(
                            div()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_color(cx.theme().muted_foreground)
                                .child(Icon::new(IconName::Search).xsmall())
                                .child(div().text_xs().truncate().child("Search...")),
                        )
                        .child(Kbd::new(gpui::Keystroke::parse("cmd-k").unwrap())),
                )
            });

        // Primary Workspace Menu: Overview & Processes
        let store_ov = self.store.clone();
        let store_proc = self.store.clone();
        let mut proc_item = SidebarMenuItem::new("Processes")
            .id("nav-processes")
            .icon(Icon::new(IconName::Activity).xsmall())
            .active(is_processes)
            .on_click(move |_, _, cx| {
                store_proc.update(cx, |s, cx| {
                    s.navigate(AppRoute::Processes, cx);
                });
            });
        if running_count > 0 {
            proc_item = proc_item.suffix(move |_, cx| {
                div()
                    .px_1p5()
                    .py(DesignTokens::PILL_PADDING_Y)
                    .rounded(DesignTokens::RADIUS_PILL)
                    .bg(cx.theme().info.opacity(0.15))
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(cx.theme().info)
                    .child(running_count.to_string())
            });
        }

        let primary_menu = SidebarMenu::new()
            .child(
                SidebarMenuItem::new("Overview")
                    .id("nav-overview")
                    .icon(Icon::new(IconName::LayoutDashboard).xsmall())
                    .active(is_overview)
                    .on_click(move |_, _, cx| {
                        store_ov.update(cx, |s, cx| {
                            s.navigate(AppRoute::Overview, cx);
                        });
                    }),
            )
            .child(proc_item);

        // Machines & Servers expandable tree
        let mut machine_items: Vec<SidebarMenuItem> = Vec::with_capacity(machines.len());
        for (m_idx, machine) in machines.iter().enumerate() {
            let mid = machine.id.clone();
            let is_this_selected = is_machine_route && selected_machine_id == mid;
            let is_local = machine.is_local();
            let m_status = machine.status.clone();

            let machine_apps: Vec<_> = applications
                .iter()
                .filter(|a| a.machine_id == mid)
                .cloned()
                .collect();
            let machine_cmds: Vec<_> = state
                .commands_for_machine(&mid)
                .into_iter()
                .cloned()
                .collect();

            // 1. Projects expandable node under machine
            let proj_count = machine_apps.len();
            let is_projects_list_active =
                selected_machine_id == mid && matches!(route, AppRoute::Projects);

            let project_children: Vec<SidebarMenuItem> = if machine_apps.is_empty() {
                let store_open_projs = self.store.clone();
                let mid_open_projs = mid.clone();
                vec![
                    SidebarMenuItem::new("Add project...")
                        .id(format!("m-{}-add-proj", mid))
                        .icon(Icon::new(IconName::Plus).xsmall())
                        .on_click(move |_, _, cx| {
                            store_open_projs.update(cx, |s, cx| {
                                s.select_machine(mid_open_projs.clone(), cx);
                                s.navigate(AppRoute::Projects, cx);
                            });
                        }),
                ]
            } else {
                machine_apps
                    .into_iter()
                    .map(|app| {
                        let aid = app.id.clone();
                        let aid_click = aid.clone();
                        let store_app = self.store.clone();
                        let is_app_active = matches!(&route, AppRoute::ProjectDetail(active_id) if active_id == &aid);
                        let is_app_running = state.is_application_running(&aid);
                        let accent: Hsla = rgb(app.color().hex).into();
                        let icon_name = app.icon();

                    let app_ctx_edit = app.clone();
                    let aid_ctx_del = aid.clone();
                    let store_ctx_open = self.store.clone();
                    let store_ctx_edit = self.store.clone();
                    let store_ctx_del = self.store.clone();
                    let aid_ctx_open = aid.clone();

                    let mut item = SidebarMenuItem::new(app.name.clone())
                        .id(format!("m-{}-proj-{}", mid, aid))
                        .icon(Icon::new(icon_name).xsmall().text_color(accent))
                        .active(is_app_active)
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
                                        crate::widgets::project_dialog::open_project_dialog(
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
                        });

                        if is_app_running {
                            item = item.suffix(|_, cx| {
                                div()
                                    .size(DesignTokens::STATUS_DOT)
                                    .rounded_full()
                                    .bg(cx.theme().success)
                            });
                        }
                        item
                    })
                    .collect()
            };

            let store_projs_node = self.store.clone();
            let mid_projs_node = mid.clone();
            let default_open_projs = selected_machine_id == mid
                && matches!(route, AppRoute::Projects | AppRoute::ProjectDetail(_));

            let projects_node = SidebarMenuItem::new("Projects")
                .id(format!("m-{}-projects", mid))
                .icon(Icon::new(IconName::Folder).xsmall())
                .active(is_projects_list_active)
                .default_open(default_open_projs)
                .click_to_open(true)
                .suffix(move |_, cx| subtle_pill(proj_count.to_string(), cx))
                .on_click(move |_, _, cx| {
                    store_projs_node.update(cx, |s, cx| {
                        s.select_machine(mid_projs_node.clone(), cx);
                        s.navigate(AppRoute::Projects, cx);
                    });
                })
                .children(project_children);

            // 2. Commands expandable node under machine
            let cmd_count = machine_cmds.len();
            let is_commands_active =
                selected_machine_id == mid && matches!(route, AppRoute::Commands);

            let mut command_children: Vec<SidebarMenuItem> = machine_cmds
                .into_iter()
                .map(|cmd| {
                    let cid = cmd.id.clone();
                    let cmd_run = cmd.clone();
                    let cmd_ctx_run = cmd.clone();
                    let store_cmd = self.store.clone();
                    let store_ctx_run = self.store.clone();
                    let store_ctx_open = self.store.clone();
                    let mid_cmd = mid.clone();
                    let mid_ctx = mid.clone();
                    let is_cmd_running = state.executions.iter().any(|e| {
                        e.status.is_running()
                            && e.machine_id == mid
                            && e.command_id.as_deref() == Some(&cid)
                    });

                    let cmd_ctx_edit = cmd.clone();
                    let cid_ctx_del = cid.clone();
                    let store_ctx_edit = self.store.clone();
                    let store_ctx_del = self.store.clone();

                    let mut c_item = SidebarMenuItem::new(cmd.name.clone())
                        .id(format!("m-{}-cmd-{}", mid, cid))
                        .icon(Icon::new(IconName::SquareTerminal).xsmall())
                        .on_click(move |_, window, cx| {
                            store_cmd.update(cx, |s, cx| {
                                if s.selected_machine_id != mid_cmd {
                                    s.select_machine(mid_cmd.clone(), cx);
                                }
                                s.run_command_item(&cmd_run, true, window, cx);
                            });
                        })
                        .context_menu(move |menu, _, _| {
                            let s_run = store_ctx_run.clone();
                            let c_r = cmd_ctx_run.clone();
                            let s_edit = store_ctx_edit.clone();
                            let c_e = cmd_ctx_edit.clone();
                            let s_open = store_ctx_open.clone();
                            let m_o = mid_ctx.clone();
                            let s_del = store_ctx_del.clone();
                            let c_del = cid_ctx_del.clone();
                            menu.item(
                                PopupMenuItem::new("Run command")
                                    .icon(IconName::Play)
                                    .on_click(move |_, window, cx| {
                                        s_run.update(cx, |s, cx| {
                                            s.run_command_item(&c_r, true, window, cx);
                                        });
                                    }),
                            )
                            .item(
                                PopupMenuItem::new("Edit command")
                                    .icon(IconName::Settings2)
                                    .on_click(move |_, window, cx| {
                                        open_command_dialog(
                                            s_edit.clone(),
                                            Some(c_e.clone()),
                                            c_e.scope,
                                            c_e.machine_id.clone(),
                                            c_e.application_id.clone(),
                                            c_e.working_dir.clone(),
                                            window,
                                            cx,
                                        );
                                    }),
                            )
                            .item(
                                PopupMenuItem::new("Manage commands")
                                    .icon(IconName::SquareTerminal)
                                    .on_click(move |_, _, cx| {
                                        s_open.update(cx, |s, cx| {
                                            s.select_machine(m_o.clone(), cx);
                                            s.navigate(AppRoute::Commands, cx);
                                        });
                                    }),
                            )
                            .separator()
                            .item(
                                PopupMenuItem::new("Delete command")
                                    .icon(IconName::Trash)
                                    .on_click(move |_, window, cx| {
                                        AppStore::request_delete_command(
                                            s_del.clone(),
                                            c_del.clone(),
                                            window,
                                            cx,
                                        );
                                    }),
                            )
                        });

                    if is_cmd_running {
                        c_item = c_item.suffix(|_, cx| {
                            div()
                                .size(DesignTokens::STATUS_DOT)
                                .rounded_full()
                                .bg(cx.theme().info)
                        });
                    }
                    c_item
                })
                .collect();

            {
                let store_add_cmd = self.store.clone();
                let mid_add_cmd = mid.clone();
                command_children.push(
                    SidebarMenuItem::new("New command...")
                        .id(format!("m-{}-add-cmd", mid))
                        .icon(Icon::new(IconName::Plus).xsmall())
                        .on_click(move |_, window, cx| {
                            open_command_dialog(
                                store_add_cmd.clone(),
                                None,
                                CommandScope::Machine,
                                Some(mid_add_cmd.clone()),
                                None,
                                None,
                                window,
                                cx,
                            );
                        }),
                );
            }

            let store_cmds_node = self.store.clone();
            let mid_cmds_node = mid.clone();
            let default_open_cmds =
                selected_machine_id == mid && matches!(route, AppRoute::Commands);

            let commands_node = SidebarMenuItem::new("Commands")
                .id(format!("m-{}-commands", mid))
                .icon(Icon::new(IconName::SquareTerminal).xsmall())
                .active(is_commands_active)
                .default_open(default_open_cmds)
                .click_to_open(true)
                .suffix(move |_, cx| subtle_pill(cmd_count.to_string(), cx))
                .on_click(move |_, _, cx| {
                    store_cmds_node.update(cx, |s, cx| {
                        s.select_machine(mid_cmds_node.clone(), cx);
                        s.navigate(AppRoute::Commands, cx);
                    });
                })
                .children(command_children);

            // Machine top-level item
            let store_m_click = self.store.clone();
            let mid_m_click = mid.clone();
            let is_machine_overview_active =
                selected_machine_id == mid && matches!(route, AppRoute::MachineOverview);

            let machine_icon = if is_local {
                IconName::Laptop
            } else {
                IconName::Server
            };

            let status_for_dot = m_status.clone();
            let m_clone_ctx = machine.clone();
            let store_ctx = self.store.clone();

            let machine_item = SidebarMenuItem::new(machine.name.clone())
                .id(format!("machine-{}", mid))
                .icon(Icon::new(machine_icon).xsmall())
                .active(is_machine_overview_active)
                .default_open(m_idx == 0 || is_this_selected)
                .click_to_open(true)
                .suffix(move |_, cx| {
                    let dot_color = match status_for_dot {
                        MachineStatus::Online => cx.theme().success,
                        MachineStatus::Connecting => cx.theme().warning,
                        MachineStatus::Error(_) => cx.theme().danger,
                        MachineStatus::Offline => cx.theme().muted_foreground.opacity(0.5),
                    };
                    div()
                        .size(DesignTokens::STATUS_DOT)
                        .rounded_full()
                        .bg(dot_color)
                })
                .on_click(move |_, _, cx| {
                    store_m_click.update(cx, |s, cx| {
                        s.select_machine(mid_m_click.clone(), cx);
                        s.navigate(AppRoute::MachineOverview, cx);
                    });
                })
                .context_menu(move |mut menu, _, _| {
                    let m_c = m_clone_ctx.clone();
                    let mid_c = m_c.id.clone();
                    let is_online = m_c.status.is_online();
                    let is_rem = !m_c.is_local();

                    let s_ov = store_ctx.clone();
                    let mid_ov = mid_c.clone();
                    menu = menu.item(
                        PopupMenuItem::new("Machine overview")
                            .icon(IconName::LayoutDashboard)
                            .on_click(move |_, _, cx| {
                                s_ov.update(cx, |s, cx| {
                                    s.select_machine(mid_ov.clone(), cx);
                                    s.navigate(AppRoute::MachineOverview, cx);
                                });
                            }),
                    );

                    if is_rem {
                        let s_conn = store_ctx.clone();
                        let mid_conn = mid_c.clone();
                        let s_edit = store_ctx.clone();
                        let m_edit = m_c.clone();
                        let s_del = store_ctx.clone();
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
                .children([projects_node, commands_node]);

            machine_items.push(machine_item);
        }

        let store_add_machine = self.store.clone();
        let machines_group = SidebarGroup::new("MACHINES & SERVERS")
            .suffix(move |_, _| {
                let s_add = store_add_machine.clone();
                AppButton::new("sidebar-add-machine")
                    .ghost()
                    .xsmall()
                    .icon_only()
                    .icon(IconName::Plus)
                    .tooltip("Add remote machine")
                    .on_click(move |_, window, cx| {
                        open_machine_dialog(s_add.clone(), None, window, cx);
                    })
            })
            .child(SidebarMenu::new().children(machine_items));

        let workspace_group = SidebarGroup::new("WORKSPACE").child(primary_menu);

        // Footer: Command Center + Settings
        let store_footer_cmd = self.store.clone();
        let store_footer_settings = self.store.clone();
        let footer = div()
            .w_full()
            .pt_2()
            .border_t_1()
            .border_color(cx.theme().sidebar_border)
            .flex()
            .flex_col()
            .gap_1()
            .when(collapsed, |el| {
                let s_cmd = store_footer_cmd.clone();
                let s_set = store_footer_settings.clone();
                el.items_center()
                    .child(
                        AppButton::new("sidebar-cmd-collapsed")
                            .ghost()
                            .small()
                            .icon_only()
                            .icon(IconName::Search)
                            .tooltip("Command Center")
                            .on_click(move |_, _, cx| {
                                s_cmd.update(cx, |s, cx| {
                                    s.command_center_open = true;
                                    cx.notify();
                                });
                            }),
                    )
                    .child({
                        let btn = AppButton::new("sidebar-settings-collapsed")
                            .small()
                            .icon_only()
                            .icon(IconName::Settings)
                            .tooltip("Settings");
                        if is_settings {
                            btn.primary()
                        } else {
                            btn.ghost()
                        }
                        .on_click(move |_, _, cx| {
                            s_set.update(cx, |s, cx| {
                                s.navigate(AppRoute::Settings, cx);
                            });
                        })
                    })
            })
            .when(!collapsed, |el| {
                let s_cmd = store_footer_cmd.clone();
                let s_set = store_footer_settings.clone();
                el.child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_1()
                        .child({
                            let btn = AppButton::new("sidebar-settings-btn")
                                .small()
                                .icon(IconName::Settings)
                                .label("Settings")
                                .tooltip("Open settings");
                            if is_settings {
                                btn.primary()
                            } else {
                                btn.ghost()
                            }
                            .on_click(move |_, _, cx| {
                                s_set.update(cx, |s, cx| {
                                    s.navigate(AppRoute::Settings, cx);
                                });
                            })
                        })
                        .child(
                            AppButton::new("sidebar-cmd-center-btn")
                                .ghost()
                                .small()
                                .icon_only()
                                .icon(IconName::Command)
                                .tooltip("Command Center (⌘K)")
                                .on_click(move |_, _, cx| {
                                    s_cmd.update(cx, |s, cx| {
                                        s.command_center_open = true;
                                        cx.notify();
                                    });
                                }),
                        ),
                )
            });

        Sidebar::new("servolio-sidebar")
            .w(DesignTokens::NAV_SIDEBAR_WIDTH)
            .collapsible(SidebarCollapsible::Icon)
            .collapsed(collapsed)
            .header(header)
            .child(workspace_group)
            .child(machines_group)
            .footer(footer)
    }
}
