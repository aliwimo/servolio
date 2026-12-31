use crate::app::{AppRoute, AppStore};
use crate::entities::{CommandScope, MachineStatus};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{
    AppButton, execution_status_badge, grouped_list_card, machine_status_badge, mono_text,
    page_container, section_header, subtle_pill,
};
use crate::widgets::machine_dialog::open_machine_dialog;
use gpui::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, Sizable};

pub struct OverviewPage {
    store: Entity<AppStore>,
}

impl OverviewPage {
    pub fn new(store: Entity<AppStore>) -> Self {
        Self { store }
    }
}

impl Render for OverviewPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);
        let state = self.store.read(cx);
        let machines = state.machines.clone();
        let applications = state.applications.clone();
        let total_machines = machines.len();
        let online_machines = machines.iter().filter(|m| m.status.is_online()).count();

        let running = state
            .executions
            .iter()
            .filter(|e| e.status.is_running())
            .cloned()
            .collect::<Vec<_>>();
        let running_count = running.len();

        // Gather quick-run commands (prioritizing project commands, then saved commands)
        let mut quick_cmds: Vec<_> = state
            .commands
            .iter()
            .filter(|c| c.scope == CommandScope::Project)
            .cloned()
            .collect();
        if quick_cmds.is_empty() {
            quick_cmds = state.commands.clone();
        }
        let total_quick_count = quick_cmds.len();
        let first_proj_for_link = quick_cmds
            .first()
            .and_then(|c| c.application_id.as_ref())
            .and_then(|aid| applications.iter().find(|a| &a.id == aid).cloned())
            .or_else(|| applications.first().cloned());

        let store_palette = self.store.clone();
        let store_procs_link = self.store.clone();
        let store_view_all = self.store.clone();

        div()
            .id("global-overview-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(DesignTokens::PAGE_PADDING)
            .child(
                page_container()
                    .gap(DesignTokens::GAP_XL)
                    // 1. Quick Command Palette Bar (`Jump to a command or run across projects... ⌘K`)
                    .child(
                        div()
                            .id("overview-quick-palette-bar")
                            .w_full()
                            .px_4()
                            .py_3()
                            .rounded(DesignTokens::RADIUS_LG)
                            .bg(pal.surface_lowest)
                            .border_1()
                            .border_color(pal.outline_variant)
                            .shadow_xs()
                            .cursor_pointer()
                            .hover(move |s| s.border_color(pal.primary))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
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
                                    .gap_3()
                                    .child(
                                        Icon::new(IconName::Zap)
                                            .small()
                                            .text_color(pal.primary),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .text_color(pal.on_surface_variant)
                                            .truncate()
                                            .child("Jump to a command or run across projects (e.g. npm run dev, lint)..."),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded(DesignTokens::RADIUS_SM)
                                    .bg(pal.surface_container)
                                    .child(
                                        mono_text("⌘K", cx)
                                            .text_xs()
                                            .text_color(pal.on_surface_variant),
                                    ),
                            ),
                    )
                    // 2. Quick-Run Commands (Grouped Surface)
                    .when(!quick_cmds.is_empty(), |el| {
                        let right_link = first_proj_for_link.as_ref().map(|proj| {
                            let pid = proj.id.clone();
                            let pname = proj.name.clone();
                            let st = store_view_all.clone();
                            div()
                                .id("ov-view-all-proj")
                                .cursor_pointer()
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(pal.primary)
                                .hover(|s| s.opacity(0.8))
                                .on_click(move |_, _, cx| {
                                    st.update(cx, |s, cx| {
                                        s.select_application(Some(pid.clone()), true, cx);
                                    });
                                })
                                .child(format!("View all in {} →", pname))
                                .into_any_element()
                        });

                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(DesignTokens::GAP_SM)
                                .child(section_header(
                                    "Quick-Run Commands",
                                    Some(total_quick_count),
                                    right_link,
                                    cx,
                                ))
                                .child(
                                    grouped_list_card(cx).children(
                                        quick_cmds.into_iter().take(4).enumerate().map(
                                            |(idx, cmd)| {
                                                let proj_label = cmd
                                                    .application_id
                                                    .as_ref()
                                                    .and_then(|aid| {
                                                        applications
                                                            .iter()
                                                            .find(|a| &a.id == aid)
                                                            .map(|a| a.name.clone())
                                                    })
                                                    .unwrap_or_else(|| cmd.scope.label().to_string());
                                                let is_cmd_running = state.executions.iter().any(
                                                    |e| {
                                                        e.status.is_running()
                                                            && e.command_id.as_deref()
                                                                == Some(&cmd.id)
                                                    },
                                                );
                                                let cmd_run = cmd.clone();
                                                let store_run = self.store.clone();
                                                let row_icon = if idx == 0 {
                                                    IconName::CirclePlay
                                                } else {
                                                    IconName::CircleCheck
                                                };

                                                div()
                                                    .w_full()
                                                    .px_6()
                                                    .py_4()
                                                    .when(idx > 0, |d| {
                                                        d.border_t_1()
                                                            .border_color(pal.outline_variant)
                                                    })
                                                    .hover(move |s| s.bg(pal.surface_low))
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
                                                                    .flex_shrink_0()
                                                                    .size(px(32.0))
                                                                    .rounded(DesignTokens::RADIUS_MD)
                                                                    .bg(pal.surface_container)
                                                                    .flex()
                                                                    .items_center()
                                                                    .justify_center()
                                                                    .child(
                                                                        Icon::new(row_icon)
                                                                            .small()
                                                                            .text_color(pal.primary),
                                                                    ),
                                                            )
                                                            .child(
                                                                div()
                                                                    .flex_1()
                                                                    .min_w_0()
                                                                    .flex()
                                                                    .flex_col()
                                                                    .gap_1()
                                                                    .child(
                                                                        div()
                                                                            .flex()
                                                                            .items_center()
                                                                            .gap_2()
                                                                            .child(
                                                                                div()
                                                                                    .text_size(px(
                                                                                        15.0,
                                                                                    ))
                                                                                    .font_weight(
                                                                                        gpui::FontWeight::SEMIBOLD,
                                                                                    )
                                                                                    .text_color(
                                                                                        pal.on_surface,
                                                                                    )
                                                                                    .truncate()
                                                                                    .child(
                                                                                        cmd.name
                                                                                            .clone(),
                                                                                    ),
                                                                            )
                                                                            .child(subtle_pill(
                                                                                proj_label, cx,
                                                                            )),
                                                                    )
                                                                    .child(
                                                                        mono_text(
                                                                            cmd.command.clone(),
                                                                            cx,
                                                                        )
                                                                        .text_xs()
                                                                        .text_color(
                                                                            pal.on_surface_variant,
                                                                        )
                                                                        .truncate(),
                                                                    ),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .flex_shrink_0()
                                                            .flex()
                                                            .items_center()
                                                            .gap_2()
                                                            .when(is_cmd_running, |d| {
                                                                d.child(execution_status_badge(
                                                                    crate::entities::ExecutionStatus::Running,
                                                                    cx,
                                                                ))
                                                            })
                                                            .child(
                                                                AppButton::new((
                                                                    "ov-qrun", idx,
                                                                ))
                                                                .primary()
                                                                .sm()
                                                                .icon(IconName::Play)
                                                                .label("Run")
                                                                .on_click(
                                                                    move |_, window, cx| {
                                                                        store_run.update(
                                                                            cx,
                                                                            |s, cx| {
                                                                                s.run_command_item(
                                                                                    &cmd_run,
                                                                                    true,
                                                                                    window,
                                                                                    cx,
                                                                                );
                                                                            },
                                                                        );
                                                                    },
                                                                ),
                                                            ),
                                                    )
                                            },
                                        ),
                                    ),
                                ),
                        )
                    })
                    // 3. Machines section
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(DesignTokens::GAP_SM)
                            .child(section_header(
                                "Machines",
                                None,
                                Some(
                                    div()
                                        .text_xs()
                                        .text_color(pal.on_surface_variant)
                                        .child(format!(
                                            "{}/{} online · {} running",
                                            online_machines, total_machines, running_count
                                        ))
                                        .into_any_element(),
                                ),
                                cx,
                            ))
                            .child(
                                grouped_list_card(cx).children(
                                    machines.into_iter().enumerate().map(|(idx, m)| {
                                        let mid_row = m.id.clone();
                                        let mid_cmds = m.id.clone();
                                        let mid_projs = m.id.clone();
                                        let mid_conn = m.id.clone();
                                        let is_remote = !m.is_local();
                                        let is_online = m.status.is_online();
                                        let is_connecting =
                                            matches!(m.status, MachineStatus::Connecting);
                                        let proj_count = applications
                                            .iter()
                                            .filter(|a| a.machine_id == m.id)
                                            .count();

                                        let subtitle = if m.is_local() {
                                            m.metrics
                                                .as_ref()
                                                .map(|mt| {
                                                    format!(
                                                        "{} · {} · {} cores",
                                                        mt.os.to_lowercase(),
                                                        mt.arch,
                                                        mt.cpu_cores
                                                    )
                                                })
                                                .unwrap_or_else(|| {
                                                    format!(
                                                        "{} · {}",
                                                        std::env::consts::OS,
                                                        std::env::consts::ARCH
                                                    )
                                                })
                                        } else {
                                            m.metrics
                                                .as_ref()
                                                .map(|mt| {
                                                    format!(
                                                        "{} · {} · {} cores",
                                                        m.display_target(),
                                                        mt.arch,
                                                        mt.cpu_cores
                                                    )
                                                })
                                                .unwrap_or_else(|| m.display_target())
                                        };

                                        let store_row = self.store.clone();
                                        let store_cmds = self.store.clone();
                                        let store_projs = self.store.clone();
                                        let store_conn = self.store.clone();

                                        div()
                                            .id(("ov-machine-row", idx))
                                            .px_6()
                                            .py_4()
                                            .when(idx > 0, |el| {
                                                el.border_t_1().border_color(pal.outline_variant)
                                            })
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(pal.surface_low))
                                            .on_click(move |_, _, cx| {
                                                store_row.update(cx, |s, cx| {
                                                    s.select_machine(mid_row.clone(), cx);
                                                    s.navigate(AppRoute::MachineOverview, cx);
                                                });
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
                                                            .flex_shrink_0()
                                                            .size(px(40.0))
                                                            .rounded(DesignTokens::RADIUS_MD)
                                                            .bg(pal.surface_container)
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .child(
                                                                Icon::new(if m.is_local() {
                                                                    IconName::Laptop
                                                                } else {
                                                                    IconName::Server
                                                                })
                                                                .small()
                                                                .text_color(pal.on_surface),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .min_w_0()
                                                            .flex()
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
                                                                            .font_weight(
                                                                                gpui::FontWeight::SEMIBOLD,
                                                                            )
                                                                            .text_color(
                                                                                pal.on_surface,
                                                                            )
                                                                            .truncate()
                                                                            .child(m.name.clone()),
                                                                    )
                                                                    .child(machine_status_badge(
                                                                        &m.status, cx,
                                                                    )),
                                                            )
                                                            .child(
                                                                mono_text(subtitle, cx)
                                                                    .text_xs()
                                                                    .text_color(
                                                                        pal.on_surface_variant,
                                                                    )
                                                                    .truncate(),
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
                                                        AppButton::new(("ov-m-cmds", idx))
                                                            .outline()
                                                            .sm()
                                                            .icon(IconName::SquareTerminal)
                                                            .label("Commands")
                                                            .on_click(move |_, _, cx| {
                                                                cx.stop_propagation();
                                                                store_cmds.update(cx, |s, cx| {
                                                                    s.select_machine(
                                                                        mid_cmds.clone(),
                                                                        cx,
                                                                    );
                                                                    s.navigate(
                                                                        AppRoute::Commands,
                                                                        cx,
                                                                    );
                                                                });
                                                            }),
                                                    )
                                                    .child(
                                                        AppButton::new(("ov-m-projs", idx))
                                                            .outline()
                                                            .sm()
                                                            .icon(IconName::Folder)
                                                            .label(format!(
                                                                "Projects ({})",
                                                                proj_count
                                                            ))
                                                            .on_click(move |_, _, cx| {
                                                                cx.stop_propagation();
                                                                store_projs.update(cx, |s, cx| {
                                                                    s.select_machine(
                                                                        mid_projs.clone(),
                                                                        cx,
                                                                    );
                                                                    s.navigate(
                                                                        AppRoute::MachineOverview,
                                                                        cx,
                                                                    );
                                                                });
                                                            }),
                                                    )
                                                    .when(is_remote, |el| {
                                                        let m_edit = m.clone();
                                                        let mid_del = m.id.clone();
                                                        let store_edit = self.store.clone();
                                                        let store_del = self.store.clone();
                                                        el.child(
                                                            AppButton::new(("ov-m-conn", idx))
                                                                .outline()
                                                                .sm()
                                                                .label(if is_online {
                                                                    "Disconnect"
                                                                } else if is_connecting {
                                                                    "Connecting..."
                                                                } else {
                                                                    "Connect"
                                                                })
                                                                .on_click(move |_, _, cx| {
                                                                    cx.stop_propagation();
                                                                    store_conn.update(
                                                                        cx,
                                                                        |s, cx| {
                                                                            if is_online {
                                                                                s.disconnect_machine(
                                                                                    &mid_conn,
                                                                                    cx,
                                                                                );
                                                                            } else {
                                                                                s.connect_machine(
                                                                                    &mid_conn,
                                                                                    cx,
                                                                                );
                                                                            }
                                                                        },
                                                                    );
                                                                }),
                                                        )
                                                        .child(
                                                            AppButton::new(("ov-m-more", idx))
                                                                .ghost()
                                                                .icon_only_sm()
                                                                .icon(IconName::Ellipsis)
                                                                .into_inner()
                                                                .dropdown_menu(
                                                                    move |menu, _, _| {
                                                                        let m_e = m_edit.clone();
                                                                        let s_e =
                                                                            store_edit.clone();
                                                                        let s_d = store_del.clone();
                                                                        let mid_d = mid_del.clone();
                                                                        menu.item(
                                                                            PopupMenuItem::new(
                                                                                "Edit",
                                                                            )
                                                                            .icon(
                                                                                IconName::Settings2,
                                                                            )
                                                                            .on_click(
                                                                                move |_,
                                                                                      window,
                                                                                      cx| {
                                                                                    open_machine_dialog(
                                                                                        s_e.clone(),
                                                                                        Some(m_e.clone()),
                                                                                        window,
                                                                                        cx,
                                                                                    );
                                                                                },
                                                                            ),
                                                                        )
                                                                        .item(
                                                                            PopupMenuItem::new(
                                                                                "Delete",
                                                                            )
                                                                            .icon(IconName::Trash)
                                                                            .on_click(
                                                                                move |_,
                                                                                      window,
                                                                                      cx| {
                                                                                    AppStore::request_delete_machine(
                                                                                        s_d.clone(),
                                                                                        mid_d.clone(),
                                                                                        window,
                                                                                        cx,
                                                                                    );
                                                                                },
                                                                            ),
                                                                        )
                                                                    },
                                                                ),
                                                        )
                                                    }),
                                            )
                                    }),
                                ),
                            ),
                    )
                    // 4. Running Processes section
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(DesignTokens::GAP_SM)
                            .child(section_header(
                                "Running Processes",
                                None,
                                Some(
                                    div()
                                        .id("ov-open-procs")
                                        .cursor_pointer()
                                        .text_xs()
                                        .text_color(pal.on_surface_variant)
                                        .hover(move |s| s.text_color(pal.on_surface))
                                        .on_click(move |_, _, cx| {
                                            store_procs_link.update(cx, |s, cx| {
                                                s.navigate(AppRoute::Processes, cx);
                                            });
                                        })
                                        .child("Open Processes →")
                                        .into_any_element(),
                                ),
                                cx,
                            ))
                            .when(running.is_empty(), |el| {
                                el.child(
                                    div()
                                        .w_full()
                                        .px_6()
                                        .py_4()
                                        .rounded(DesignTokens::RADIUS_LG)
                                        .bg(pal.surface_low)
                                        .border_1()
                                        .border_color(pal.outline_variant)
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_4()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .text_color(pal.on_surface_variant)
                                                .child(
                                                    Icon::new(IconName::CircleCheck)
                                                        .small()
                                                        .text_color(pal.on_surface_variant),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(13.0))
                                                        .child("No commands are currently running."),
                                                ),
                                        )
                                        .child(
                                            mono_text("0 active", cx)
                                                .text_xs()
                                                .text_color(pal.on_surface_variant),
                                        ),
                                )
                            })
                            .when(!running.is_empty(), |el| {
                                el.child(
                                    grouped_list_card(cx).children(
                                        running.into_iter().enumerate().map(|(idx, exec)| {
                                            let eid = exec.id.clone();
                                            let store_stop = self.store.clone();
                                            div()
                                                .px_6()
                                                .py_3()
                                                .when(idx > 0, |d| {
                                                    d.border_t_1()
                                                        .border_color(pal.outline_variant)
                                                })
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .gap_3()
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .flex()
                                                        .items_center()
                                                        .gap_2p5()
                                                        .child(execution_status_badge(
                                                            exec.status, cx,
                                                        ))
                                                        .child(
                                                            div()
                                                                .text_size(px(14.0))
                                                                .font_weight(
                                                                    gpui::FontWeight::SEMIBOLD,
                                                                )
                                                                .text_color(pal.on_surface)
                                                                .truncate()
                                                                .child(exec.command_name.clone()),
                                                        )
                                                        .child(
                                                            mono_text(
                                                                format!(
                                                                    "{} · {}",
                                                                    exec.machine_name,
                                                                    exec.elapsed_mm_ss()
                                                                ),
                                                                cx,
                                                            )
                                                            .text_xs()
                                                            .text_color(pal.on_surface_variant),
                                                        ),
                                                )
                                                .child(
                                                    AppButton::new(("ov-stop", idx))
                                                        .danger()
                                                        .sm()
                                                        .label("Stop")
                                                        .on_click(move |_, _, cx| {
                                                            store_stop.update(cx, |s, cx| {
                                                                s.stop_execution(&eid, cx);
                                                            });
                                                        }),
                                                )
                                        }),
                                    ),
                                )
                            }),
                    ),
            )
    }
}
