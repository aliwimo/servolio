use crate::app::{AppRoute, AppStore};
use crate::entities::MachineStatus;
use crate::shared::theme::DesignTokens;
use crate::ui::{AppButton, execution_status_badge, machine_status_badge, mono_text};
use gpui::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Disableable, Icon, Sizable};

/// Compact contextual header at the top of the main content pane.
/// Ensures the user always knows:
/// - Which machine is selected (and its connection status / SSH target)
/// - Which application or working directory is active
/// - Whether an operation is running, completed, or failed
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
        let state = self.store.read(cx);
        let route = state.route.clone();
        let selected_machine = state.selected_machine().cloned();
        let selected_app = state.selected_application().cloned();
        let working_dir = state.active_working_dir();
        let running_count = state.running_executions().len();
        let latest_exec = state.executions.first().cloned();

        let is_machine_route = matches!(
            route,
            AppRoute::MachineOverview
                | AppRoute::Commands
                | AppRoute::Projects
                | AppRoute::ProjectDetail(_)
        );

        let store_machine = self.store.clone();
        let store_section = self.store.clone();
        let store_conn = self.store.clone();
        let store_procs = self.store.clone();
        let store_term = self.store.clone();

        div()
            .w_full()
            .h(DesignTokens::HEADER_HEIGHT)
            .px(DesignTokens::PAGE_PADDING)
            .bg(cx.theme().background)
            .border_b_1()
            .border_color(cx.theme().border)
            .flex()
            .items_center()
            .justify_between()
            .gap(DesignTokens::GAP_MD)
            // Left: Context breadcrumb (Machine / Section / Active Project + Working Dir)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .when(!is_machine_route, |el| {
                        let (icon, title, subtitle) = match route {
                            AppRoute::Overview => (
                                IconName::LayoutDashboard,
                                "Overview",
                                "All machines & active operations",
                            ),
                            AppRoute::Processes => (
                                IconName::Activity,
                                "Processes",
                                "Command executions across all machines",
                            ),
                            AppRoute::Settings => (
                                IconName::Settings,
                                "Settings",
                                "Appearance, SSH defaults, shortcuts & storage",
                            ),
                            _ => (IconName::LayoutDashboard, "Servolio", ""),
                        };
                        el.child(
                            Icon::new(icon)
                                .xsmall()
                                .text_color(cx.theme().muted_foreground),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(cx.theme().foreground)
                                .child(title),
                        )
                        .when(!subtitle.is_empty(), |d| {
                            d.child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("·"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .truncate()
                                    .child(subtitle),
                            )
                        })
                    })
                    .when(is_machine_route, |el| {
                        el.when_some(selected_machine.as_ref(), |el, machine| {
                            let m_icon = if machine.is_local() {
                                IconName::Laptop
                            } else {
                                IconName::Server
                            };
                            let target = if machine.is_local() {
                                "local".to_string()
                            } else {
                                machine.display_target()
                            };

                            let section: Option<(&'static str, AppRoute)> = match &route {
                                AppRoute::MachineOverview => None,
                                AppRoute::Projects | AppRoute::ProjectDetail(_) => {
                                    Some(("Projects", AppRoute::Projects))
                                }
                                AppRoute::Commands => Some(("Commands", AppRoute::Commands)),
                                _ => None,
                            };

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

                            el.child(
                                AppButton::new("ctx-crumb-machine")
                                    .ghost()
                                    .xsmall()
                                    .icon(m_icon)
                                    .label(machine.name.clone())
                                    .tooltip(format!("Target: {}", target))
                                    .on_click(move |_, _, cx| {
                                        store_machine.update(cx, |s, cx| {
                                            s.navigate(AppRoute::MachineOverview, cx);
                                        });
                                    }),
                            )
                            .when_some(section, |d, (sec_label, sec_route)| {
                                let is_leaf = !matches!(route, AppRoute::ProjectDetail(_));
                                d.child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child("/"),
                                )
                                .child(if is_leaf {
                                    div()
                                        .px_1p5()
                                        .text_xs()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(cx.theme().foreground)
                                        .child(sec_label)
                                        .into_any_element()
                                } else {
                                    AppButton::new("ctx-crumb-section")
                                        .ghost()
                                        .xsmall()
                                        .label(sec_label)
                                        .on_click(move |_, _, cx| {
                                            store_section.update(cx, |s, cx| {
                                                s.navigate(sec_route.clone(), cx);
                                            });
                                        })
                                        .into_any_element()
                                })
                            })
                            .when(matches!(route, AppRoute::ProjectDetail(_)), |d| {
                                d.when_some(selected_app.as_ref(), |d, app| {
                                    d.child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child("/"),
                                    )
                                    .child(
                                        div()
                                            .px_1p5()
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(cx.theme().foreground)
                                            .truncate()
                                            .child(app.name.clone()),
                                    )
                                })
                            })
                            .child(
                                div()
                                    .ml_1()
                                    .px_2()
                                    .py(DesignTokens::PILL_PADDING_Y)
                                    .rounded(DesignTokens::RADIUS_SM)
                                    .bg(cx.theme().muted)
                                    .border_1()
                                    .border_color(cx.theme().border)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .min_w_0()
                                    .child(
                                        Icon::new(IconName::FolderOpen)
                                            .xsmall()
                                            .text_color(cx.theme().muted_foreground),
                                    )
                                    .child(
                                        mono_text(
                                            format!("{} : {}", target, display_dir),
                                            cx,
                                        )
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .truncate(),
                                    ),
                            )
                        })
                    }),
            )
            // Right: Operation status + Machine connection status + Quick Terminal toggle
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when(running_count > 0, |el| {
                        let s_p = store_procs.clone();
                        el.child(
                            AppButton::new("ctx-running-ops")
                                .outline()
                                .xsmall()
                                .icon(IconName::Activity)
                                .label(format!("{} Running", running_count))
                                .tooltip("View active processes")
                                .on_click(move |_, _, cx| {
                                    s_p.update(cx, |s, cx| {
                                        s.navigate(AppRoute::Processes, cx);
                                    });
                                }),
                        )
                    })
                    .when(running_count == 0, |el| {
                        el.when_some(latest_exec.as_ref(), |el, exec| {
                            let s_p = store_procs.clone();
                            el.child(
                                div()
                                    .id("ctx-last-exec")
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .on_click(move |_, _, cx| {
                                        s_p.update(cx, |s, cx| {
                                            s.navigate(AppRoute::Processes, cx);
                                        });
                                    })
                                    .child(execution_status_badge(exec.status, cx))
                                    .child(
                                        mono_text(exec.command_name.clone(), cx)
                                            .max_w(DesignTokens::LABEL_COLUMN_WIDTH)
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .truncate(),
                                    ),
                            )
                        })
                    })
                    .when(is_machine_route, |el| {
                        el.when_some(selected_machine.as_ref(), |el, m| {
                            let is_remote = !m.is_local();
                            let is_online = m.status.is_online();
                            let is_connecting = matches!(m.status, MachineStatus::Connecting);
                            let mid_c = m.id.clone();

                            el.child(machine_status_badge(&m.status, cx))
                                .when(is_remote && !is_online, |d| {
                                    d.child(
                                        AppButton::new("ctx-connect-btn")
                                            .primary()
                                            .xsmall()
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
                                    )
                                })
                                .child(
                                    AppButton::new("ctx-terminal-btn")
                                        .ghost()
                                        .xsmall()
                                        .icon_only()
                                        .icon(IconName::SquareTerminal)
                                        .tooltip("Toggle quick terminal")
                                        .on_click(move |_, _, cx| {
                                            store_term.update(cx, |s, cx| {
                                                s.terminal_open = !s.terminal_open;
                                                cx.notify();
                                            });
                                        }),
                                )
                        })
                    }),
            )
    }
}
