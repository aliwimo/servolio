use crate::app::{AppRoute, AppStore};
use crate::shared::theme::DesignTokens;
use crate::ui::mono_text;
use gpui::{
    App, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};

pub struct SubTabs {
    store: Entity<AppStore>,
}

impl SubTabs {
    pub fn new(store: Entity<AppStore>) -> Self {
        Self { store }
    }

    fn tab_btn(
        id: &'static str,
        label: &'static str,
        icon: IconName,
        active: bool,
        store: Entity<AppStore>,
        target: AppRoute,
        cx: &App,
    ) -> impl IntoElement {
        div()
            .id(id)
            .px_2p5()
            .py_1()
            .rounded(DesignTokens::RADIUS_SM)
            .cursor_pointer()
            .flex()
            .items_center()
            .gap_1p5()
            .bg(if active {
                cx.theme().muted
            } else {
                cx.theme().transparent
            })
            .text_color(if active {
                cx.theme().foreground
            } else {
                cx.theme().muted_foreground
            })
            .hover(|s| {
                s.bg(cx.theme().muted.opacity(0.6))
                    .text_color(cx.theme().foreground)
            })
            .on_click(move |_, _, cx| {
                store.update(cx, |s, cx| {
                    s.navigate(target.clone(), cx);
                });
            })
            .child(Icon::new(icon).xsmall())
            .child(
                div()
                    .text_xs()
                    .font_weight(if active {
                        gpui::FontWeight::SEMIBOLD
                    } else {
                        gpui::FontWeight::MEDIUM
                    })
                    .child(label),
            )
    }
}

impl Render for SubTabs {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.store.read(cx);
        let route = state.route.clone();
        let selected_machine = state.selected_machine().cloned();

        let machine_context = selected_machine.as_ref().map(|m| {
            let target = if m.is_local() {
                m.metrics
                    .as_ref()
                    .map(|mt| format!("{} · {}", mt.os, mt.arch))
                    .unwrap_or_else(|| "local".to_string())
            } else {
                m.display_target()
            };
            (m.name.clone(), target)
        });

        div()
            .w_full()
            .h(DesignTokens::SUBBAR_HEIGHT)
            .bg(cx.theme().background)
            .border_b_1()
            .border_color(cx.theme().border)
            .px(DesignTokens::PAGE_PADDING)
            .flex()
            .items_center()
            .child(
                div()
                    .w_full()
                    .max_w(DesignTokens::PAGE_MAX_WIDTH)
                    .mx_auto()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(Self::tab_btn(
                                "subtab-overview",
                                "Overview",
                                IconName::LayoutDashboard,
                                matches!(route, AppRoute::MachineOverview),
                                self.store.clone(),
                                AppRoute::MachineOverview,
                                cx,
                            ))
                            .child(Self::tab_btn(
                                "subtab-commands",
                                "Commands",
                                IconName::SquareTerminal,
                                matches!(route, AppRoute::Commands),
                                self.store.clone(),
                                AppRoute::Commands,
                                cx,
                            ))
                            .child(Self::tab_btn(
                                "subtab-projects",
                                "Projects",
                                IconName::Frame,
                                matches!(route, AppRoute::Projects | AppRoute::ProjectDetail(_)),
                                self.store.clone(),
                                AppRoute::Projects,
                                cx,
                            )),
                    )
                    .when_some(machine_context, |el, (name, target)| {
                        el.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(
                                    div()
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(cx.theme().foreground)
                                        .child(name),
                                )
                                .child("·")
                                .child(mono_text(target, cx).text_xs()),
                        )
                    }),
            )
    }
}
