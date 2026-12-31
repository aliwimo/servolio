use crate::app::{AppRoute, AppStore};
use crate::shared::theme::DesignTokens;
use crate::ui::{AppButton, empty_state, page_container, project_card, section_header, surface_card};
use gpui::{
    App, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, Styled, Window,
    div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};

pub struct MachineOverviewPage {
    store: Entity<AppStore>,
}

impl MachineOverviewPage {
    pub fn new(store: Entity<AppStore>) -> Self {
        Self { store }
    }

    fn metric_card(
        label: &'static str,
        value: String,
        sub: Option<String>,
        icon: IconName,
        cx: &App,
    ) -> impl IntoElement {
        surface_card(cx)
            .w_full()
            .min_w_0()
            .h(px(92.0))
            .flex()
            .flex_col()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(cx.theme().muted_foreground)
                            .truncate()
                            .child(label),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .size(DesignTokens::CONTROL_HEIGHT_SM)
                            .rounded(DesignTokens::RADIUS_SM)
                            .bg(cx.theme().muted)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                Icon::new(icon)
                                    .xsmall()
                                    .text_color(cx.theme().muted_foreground),
                            ),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .items_baseline()
                    .gap_1p5()
                    .overflow_hidden()
                    .child(
                        div()
                            .text_base()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(cx.theme().foreground)
                            .truncate()
                            .child(value),
                    )
                    .when_some(sub, |el, s| {
                        el.child(
                            div()
                                .flex_shrink_0()
                                .text_xs()
                                .font_family(cx.theme().mono_font_family.clone())
                                .text_color(cx.theme().muted_foreground)
                                .child(s),
                        )
                    }),
            )
    }
}

impl Render for MachineOverviewPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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

        let apps: Vec<_> = state
            .applications
            .iter()
            .filter(|a| a.machine_id == machine.id)
            .cloned()
            .collect();
        let app_count = apps.len();

        let store_cmds = self.store.clone();
        let store_projs = self.store.clone();
        let store_all_projs = self.store.clone();

        let hostname = machine
            .metrics
            .as_ref()
            .map(|m| m.hostname.clone())
            .unwrap_or_else(|| machine.host.clone());
        let os_val = machine
            .metrics
            .as_ref()
            .map(|m| m.os.clone())
            .unwrap_or_else(|| "—".to_string());
        let os_sub = machine.metrics.as_ref().map(|m| m.arch.clone());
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

        div()
            .id("machine-overview-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(DesignTokens::PAGE_PADDING)
            .child(
                page_container()
                    // 4-column unified metrics grid
                    .child(
                        div()
                            .w_full()
                            .grid()
                            .grid_cols(4)
                            .gap(DesignTokens::GAP_MD)
                            .child(Self::metric_card(
                                "Hostname",
                                hostname,
                                None,
                                IconName::HardDrive,
                                cx,
                            ))
                            .child(Self::metric_card(
                                "Operating System",
                                os_val,
                                os_sub,
                                IconName::WindowMaximize,
                                cx,
                            ))
                            .child(Self::metric_card(
                                "CPU",
                                cores_val,
                                None,
                                IconName::Cpu,
                                cx,
                            ))
                            .child(Self::metric_card(
                                "Uptime",
                                uptime_val,
                                None,
                                IconName::LoaderCircle,
                                cx,
                            )),
                    )
                    // Quick actions bar
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                AppButton::new("mo-run-cmd")
                                    .outline()
                                    .small()
                                    .icon(IconName::SquareTerminal)
                                    .label("Run Command")
                                    .tooltip("Open commands for this machine")
                                    .on_click(move |_, _, cx| {
                                        store_cmds.update(cx, |s, cx| {
                                            s.navigate(AppRoute::Commands, cx);
                                        });
                                    }),
                            )
                            .child(
                                AppButton::new("mo-browse-projs")
                                    .outline()
                                    .small()
                                    .icon(IconName::Frame)
                                    .label(format!("Browse Projects ({})", app_count))
                                    .tooltip("Browse all projects on this machine")
                                    .on_click(move |_, _, cx| {
                                        store_projs.update(cx, |s, cx| {
                                            s.navigate(AppRoute::Projects, cx);
                                        });
                                    }),
                            ),
                    )
                    // Recent projects grid
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(DesignTokens::GAP_SM)
                            .child(section_header(
                                "RECENT PROJECTS",
                                Some(app_count),
                                Some(
                                    AppButton::new("mo-view-all-projs")
                                        .ghost()
                                        .xsmall()
                                        .label("View All →")
                                        .tooltip("View all projects on this machine")
                                        .on_click(move |_, _, cx| {
                                            store_all_projs.update(cx, |s, cx| {
                                                s.navigate(AppRoute::Projects, cx);
                                            });
                                        })
                                        .into_any_element(),
                                ),
                                cx,
                            ))
                            .when(apps.is_empty(), |el| {
                                el.child(empty_state(
                                    "No projects on this machine",
                                    "Open Projects to add or discover applications.",
                                    IconName::Folder,
                                    cx,
                                ))
                            })
                            .when(!apps.is_empty(), |el| {
                                el.child(
                                    div()
                                        .w_full()
                                        .grid()
                                        .grid_cols(3)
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
            )
            .into_any_element()
    }
}
