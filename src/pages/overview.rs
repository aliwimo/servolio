use crate::app::{AppRoute, AppStore};
use crate::entities::MachineStatus;
use crate::shared::theme::DesignTokens;
use crate::ui::{
    execution_status_badge, machine_status_badge, mono_text, page_container, section_header,
    subtle_pill, surface_card,
};
use crate::widgets::machine_dialog::open_machine_dialog;
use gpui::{
    Context, Entity, Hsla, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px, rgb,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::ActiveTheme;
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
        let state = self.store.read(cx);
        let machines = state.machines.clone();
        let total_machines = machines.len();
        let online_machines = machines.iter().filter(|m| m.status.is_online()).count();
        let running = state
            .executions
            .iter()
            .filter(|e| e.status.is_running())
            .cloned()
            .collect::<Vec<_>>();
        let running_count = running.len();

        let store_add = self.store.clone();

        div()
            .id("global-overview-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(DesignTokens::PAGE_PADDING)
            .child(
                page_container()
                    // Clean page header
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_lg()
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(cx.theme().foreground)
                                            .child("Overview"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(format!(
                                                "{}/{} machines online · {} running",
                                                online_machines, total_machines, running_count
                                            )),
                                    ),
                            )
                            .child(
                                Button::new("overview-add-machine")
                                    .primary()
                                    .small()
                                    .rounded(DesignTokens::RADIUS_SM)
                                    .icon(IconName::Plus)
                                    .label("Add Machine")
                                    .on_click(move |_, window, cx| {
                                        open_machine_dialog(store_add.clone(), None, window, cx);
                                    }),
                            ),
                    )
                    // Running commands section
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(DesignTokens::GAP_SM)
                            .child(section_header("RUNNING COMMANDS", Some(running_count), None, cx))
                            .when(running.is_empty(), |el| {
                                el.child(
                                    surface_card(cx)
                                        .py_4()
                                        .border_dashed()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .gap_2()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(
                                            Icon::new(IconName::SquareTerminal)
                                                .xsmall()
                                                .text_color(cx.theme().muted_foreground),
                                        )
                                        .child("No commands are currently running."),
                                )
                            })
                            .when(!running.is_empty(), |el| {
                                el.child(
                                    surface_card(cx)
                                        .p_0()
                                        .overflow_hidden()
                                        .flex()
                                        .flex_col()
                                        .children(running.into_iter().enumerate().map(|(idx, exec)| {
                                            let eid = exec.id.clone();
                                            let store_stop = self.store.clone();
                                            div()
                                                .px_4()
                                                .py_2p5()
                                                .when(idx > 0, |d| {
                                                    d.border_t_1().border_color(cx.theme().border)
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
                                                        .gap_2()
                                                        .child(execution_status_badge(
                                                            exec.status,
                                                            cx,
                                                        ))
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(
                                                                    gpui::FontWeight::MEDIUM,
                                                                )
                                                                .text_color(cx.theme().foreground)
                                                                .truncate()
                                                                .child(exec.command_name),
                                                        )
                                                        .child(
                                                            mono_text(exec.machine_name, cx)
                                                                .text_xs()
                                                                .text_color(
                                                                    cx.theme().muted_foreground,
                                                                ),
                                                        ),
                                                )
                                                .child(
                                                    Button::new(("ov-stop", idx))
                                                        .danger()
                                                        .rounded(DesignTokens::RADIUS_SM)
                                                        .xsmall()
                                                        .label("Stop")
                                                        .on_click(move |_, _, cx| {
                                                            store_stop.update(cx, |s, cx| {
                                                                s.stop_execution(&eid, cx);
                                                            });
                                                        }),
                                                )
                                        })),
                                )
                            }),
                    )
                    // Machines section
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(DesignTokens::GAP_SM)
                            .child(section_header(
                                "MACHINES",
                                None,
                                Some(
                                    subtle_pill(
                                        format!("{}/{} online", online_machines, total_machines),
                                        cx,
                                    )
                                    .into_any_element(),
                                ),
                                cx,
                            ))
                            .child(
                                surface_card(cx)
                                    .p_0()
                                    .overflow_hidden()
                                    .flex()
                                    .flex_col()
                                    .children(machines.into_iter().enumerate().map(|(idx, m)| {
                                        let mid_row = m.id.clone();
                                        let mid_cmds = m.id.clone();
                                        let mid_projs = m.id.clone();
                                        let mid_conn = m.id.clone();
                                        let is_remote = !m.is_local();
                                        let is_online = m.status.is_online();
                                        let is_connecting =
                                            matches!(m.status, MachineStatus::Connecting);
                                        let subtitle = if m.is_local() {
                                            m.metrics
                                                .as_ref()
                                                .map(|mt| format!("{} · {}", mt.os, mt.arch))
                                                .unwrap_or_else(|| {
                                                    format!(
                                                        "{} · {}",
                                                        std::env::consts::OS,
                                                        std::env::consts::ARCH
                                                    )
                                                })
                                        } else {
                                            m.display_target()
                                        };

                                        let remote_blue: Hsla = rgb(0x3b82f6).into();
                                        let icon_bg = if is_remote {
                                            remote_blue.opacity(0.12)
                                        } else {
                                            cx.theme().muted
                                        };
                                        let icon_fg = if is_remote {
                                            remote_blue
                                        } else {
                                            cx.theme().foreground
                                        };

                                        let store_row = self.store.clone();
                                        let store_cmds = self.store.clone();
                                        let store_projs = self.store.clone();
                                        let store_conn = self.store.clone();

                                        div()
                                            .id(("ov-machine-row", idx))
                                            .px_4()
                                            .py_3()
                                            .when(idx > 0, |el| {
                                                el.border_t_1().border_color(cx.theme().border)
                                            })
                                            .cursor_pointer()
                                            .hover(|s| s.bg(cx.theme().secondary))
                                            .on_click(move |_, _, cx| {
                                                store_row.update(cx, |s, cx| {
                                                    s.select_machine(mid_row.clone(), cx);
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
                                                    .gap_3()
                                                    .child(
                                                        div()
                                                            .flex_shrink_0()
                                                            .size(px(34.0))
                                                            .rounded(DesignTokens::RADIUS_MD)
                                                            .bg(icon_bg)
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .child(
                                                                Icon::new(if m.is_local() {
                                                                    IconName::WindowMaximize
                                                                } else {
                                                                    IconName::HardDrive
                                                                })
                                                                .small()
                                                                .text_color(icon_fg),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .flex_1()
                                                            .min_w_0()
                                                            .flex()
                                                            .flex_col()
                                                            .gap_0p5()
                                                            .child(
                                                                div()
                                                                    .text_sm()
                                                                    .font_weight(
                                                                        gpui::FontWeight::SEMIBOLD,
                                                                    )
                                                                    .text_color(
                                                                        cx.theme().foreground,
                                                                    )
                                                                    .truncate()
                                                                    .child(m.name.clone()),
                                                            )
                                                            .child(
                                                                mono_text(subtitle, cx)
                                                                    .text_xs()
                                                                    .text_color(
                                                                        cx.theme().muted_foreground,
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
                                                    .gap_1p5()
                                                    .child(machine_status_badge(&m.status, cx))
                                                    .child(
                                                        Button::new(("ov-m-cmds", idx))
                                                            .ghost()
                                                            .small()
                                                            .rounded(DesignTokens::RADIUS_SM)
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
                                                        Button::new(("ov-m-projs", idx))
                                                            .ghost()
                                                            .small()
                                                            .rounded(DesignTokens::RADIUS_SM)
                                                            .icon(IconName::Frame)
                                                            .label("Projects")
                                                            .on_click(move |_, _, cx| {
                                                                cx.stop_propagation();
                                                                store_projs.update(cx, |s, cx| {
                                                                    s.select_machine(
                                                                        mid_projs.clone(),
                                                                        cx,
                                                                    );
                                                                    s.navigate(
                                                                        AppRoute::Projects,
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
                                                            Button::new(("ov-m-conn", idx))
                                                                .outline()
                                                                .small()
                                                                .rounded(DesignTokens::RADIUS_SM)
                                                                .label(if is_online {
                                                                    "Disconnect"
                                                                } else if is_connecting {
                                                                    "Connecting..."
                                                                } else {
                                                                    "Connect"
                                                                })
                                                                .on_click(move |_, _, cx| {
                                                                    cx.stop_propagation();
                                                                    store_conn.update(cx, |s, cx| {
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
                                                                    });
                                                                }),
                                                        )
                                                        .child(
                                                            Button::new(("ov-m-more", idx))
                                                                .ghost()
                                                                .small()
                                                                .rounded(DesignTokens::RADIUS_SM)
                                                                .icon(IconName::Ellipsis)
                                                                .dropdown_menu(move |menu, _, _| {
                                                                    let m_e = m_edit.clone();
                                                                    let s_e = store_edit.clone();
                                                                    let s_d = store_del.clone();
                                                                    let mid_d = mid_del.clone();
                                                                    menu.item(
                                                                        PopupMenuItem::new("Edit")
                                                                            .icon(IconName::Settings2)
                                                                            .on_click(
                                                                                move |_, window, cx| {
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
                                                                        PopupMenuItem::new("Delete")
                                                                            .icon(IconName::Delete)
                                                                            .on_click(
                                                                                move |_, window, cx| {
                                                                                    s_d.update(
                                                                                        cx,
                                                                                        |s, cx| {
                                                                                            s.delete_machine(
                                                                                                &mid_d,
                                                                                                window,
                                                                                                cx,
                                                                                            );
                                                                                        },
                                                                                    );
                                                                                },
                                                                            ),
                                                                    )
                                                                }),
                                                        )
                                                    }),
                                            )
                                    })),
                            ),
                    ),
            )
    }
}
