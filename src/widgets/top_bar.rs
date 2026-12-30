use crate::app::{AppRoute, AppStore};
use crate::shared::assets::APP_ICON_PATH;
use crate::shared::theme::DesignTokens;
use crate::ui::machine_status_badge;
use crate::ui::{AppButton, AppDropdown};
use crate::widgets::running_drawer::open_running_drawer;
use gpui::{
    Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, img, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};

pub struct TopBar {
    store: Entity<AppStore>,
}

impl TopBar {
    pub fn new(store: Entity<AppStore>) -> Self {
        Self { store }
    }
}

impl Render for TopBar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.store.read(cx);
        let route = state.route.clone();
        let selected_machine = state.selected_machine().cloned();
        let selected_app = state.selected_application().cloned();
        let running_count = state.running_executions().len();
        let machines = state.machines.clone();

        let is_global_overview = matches!(route, AppRoute::Overview);
        let is_settings = matches!(route, AppRoute::Settings);
        let is_machine_route = matches!(
            route,
            AppRoute::MachineOverview
                | AppRoute::Commands
                | AppRoute::Projects
                | AppRoute::ProjectDetail(_)
        );

        let machine_label = if is_machine_route {
            selected_machine
                .as_ref()
                .map(|m| m.name.clone())
                .unwrap_or_else(|| "Select Machine".to_string())
        } else {
            "Machines".to_string()
        };

        let store_ov = self.store.clone();
        let store_ov_icon = self.store.clone();
        let store_for_menu = self.store.clone();
        let store_proj_crumb = self.store.clone();
        let store_drawer = self.store.clone();
        let store_palette = self.store.clone();
        let store_settings = self.store.clone();

        div()
            .w_full()
            .h(DesignTokens::TOPBAR_HEIGHT)
            .px_4()
            .bg(cx.theme().background)
            .border_b_1()
            .border_color(cx.theme().border)
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            // Left: Brand + Primary Navigation + Compact Breadcrumb
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .min_w_0()
                    .child(
                        div()
                            .id("topbar-home-icon")
                            .flex_shrink_0()
                            .size(px(28.0))
                            .cursor_pointer()
                            .hover(|s| s.opacity(0.85))
                            .flex()
                            .items_center()
                            .justify_center()
                            .on_click(move |_, _, cx| {
                                store_ov_icon.update(cx, |s, cx| {
                                    s.navigate(AppRoute::Overview, cx);
                                });
                            })
                            .child(img(APP_ICON_PATH).size(px(20.0)).rounded(px(4.0))),
                    )
                    .child(
                        div()
                            .h(px(16.0))
                            .w(px(1.0))
                            .mx_1()
                            .bg(cx.theme().border),
                    )
                    .child({
                        let btn = AppButton::new("topbar-overview-btn")
                            .small()
                            .icon(IconName::LayoutDashboard)
                            .label("Overview")
                            .tooltip("Go to global overview");
                        if is_global_overview {
                            btn.primary()
                        } else {
                            btn.ghost()
                        }
                        .on_click(move |_, _, cx| {
                            store_ov.update(cx, |s, cx| {
                                s.navigate(AppRoute::Overview, cx);
                            });
                        })
                    })
                    .child({
                        let dropdown = AppDropdown::new("machine-switcher-btn")
                            .small()
                            .tooltip("Switch active machine")
                            .icon(
                                IconName::HardDrive,
                            )
                            .label(machine_label);
                        let styled = if is_machine_route {
                            dropdown.outline()
                        } else {
                            dropdown.ghost()
                        };
                        styled.dropdown_menu(move |mut menu, _, _| {
                            for m in &machines {
                                let mid = m.id.clone();
                                let mname = m.name.clone();
                                let mstatus = m.status.clone();
                                let store_sel = store_for_menu.clone();
                                menu = menu.item(
                                    PopupMenuItem::element(move |_, cx| {
                                        let dot_color = match mstatus {
                                            crate::entities::MachineStatus::Online => {
                                                cx.theme().success
                                            }
                                            crate::entities::MachineStatus::Connecting => {
                                                cx.theme().warning
                                            }
                                            crate::entities::MachineStatus::Error(_) => {
                                                cx.theme().danger
                                            }
                                            crate::entities::MachineStatus::Offline => {
                                                cx.theme().muted_foreground
                                            }
                                        };
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_3()
                                            .w_full()
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .child(
                                                        Icon::new(IconName::HardDrive)
                                                            .xsmall()
                                                            .text_color(cx.theme().muted_foreground),
                                                    )
                                                    .child(mname.clone()),
                                            )
                                            .child(
                                                div()
                                                    .size(px(7.0))
                                                    .rounded_full()
                                                    .bg(dot_color),
                                            )
                                    })
                                    .on_click(move |_, _, cx| {
                                        store_sel.update(cx, |s, cx| {
                                            s.select_machine(mid.clone(), cx);
                                        });
                                    }),
                                );
                            }
                            menu
                        })
                    })
                    .when(matches!(route, AppRoute::ProjectDetail(_)), |el| {
                        el.when_some(selected_app.as_ref(), |el, app| {
                            el.child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("/"),
                            )
                            .child(
                                AppButton::new("crumb-projects")
                                    .ghost()
                                    .xsmall()
                                    .label(app.name.clone())
                                    .tooltip("View projects on this machine")
                                    .on_click(move |_, _, cx| {
                                        store_proj_crumb.update(cx, |s, cx| {
                                            s.navigate(AppRoute::Projects, cx);
                                        });
                                    }),
                            )
                        })
                    }),
            )
            // Center: Compact Command Center Search Trigger
            .child(
                div()
                    .id("topbar-search-pill")
                    .flex_1()
                    .max_w(px(320.0))
                    .h(px(30.0))
                    .px_2p5()
                    .rounded(DesignTokens::RADIUS_MD)
                    .bg(cx.theme().secondary)
                    .border_1()
                    .border_color(cx.theme().border)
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
                            .child(
                                div()
                                    .text_xs()
                                    .truncate()
                                    .child("Search commands, projects, machines..."),
                            ),
                    )
                    .child(Kbd::new(gpui::Keystroke::parse("cmd-k").unwrap())),
            )
            // Right: Processes Drawer, Machine Status, Settings
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .when(is_machine_route, |el| {
                        el.when_some(selected_machine.as_ref(), |el, m| {
                            el.child(machine_status_badge(&m.status, cx))
                        })
                    })
                    .child({
                        let store_d = store_drawer.clone();
                        let btn = AppButton::new("running-processes-btn")
                            .small()
                            .icon(IconName::Cpu)
                            .tooltip("View running processes");
                        let styled = if running_count > 0 {
                            btn.primary().label(format!("{} Running", running_count))
                        } else {
                            btn.ghost().icon_only()
                        };
                        styled.on_click(move |_, window, cx| {
                            open_running_drawer(store_d.clone(), window, cx);
                        })
                    })
                    .child({
                        let btn = AppButton::new("topbar-settings-btn")
                            .icon_only()
                            .icon(IconName::Settings)
                            .tooltip("Open settings");
                        if is_settings {
                            btn.primary()
                        } else {
                            btn.ghost()
                        }
                        .on_click(move |_, _, cx| {
                            store_settings.update(cx, |s, cx| {
                                s.navigate(AppRoute::Settings, cx);
                            });
                        })
                    }),
            )
    }
}
