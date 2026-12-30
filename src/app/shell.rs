use crate::app::shortcuts::{format_keystroke, match_shortcut_action};
use crate::app::{AppRoute, AppStore};
use crate::entities::{ShortcutAction, ThemePreference};
use crate::pages::{
    commands::CommandsPage, machine_overview::MachineOverviewPage, overview::OverviewPage,
    project_detail::ProjectDetailPage, projects::ProjectsPage, settings::SettingsPage,
};
use crate::shared::theme::apply_theme;
use crate::widgets::{
    command_center::CommandCenterModal, machine_dialog::open_machine_dialog,
    quick_terminal::QuickTerminal, sub_tabs::SubTabs, top_bar::TopBar,
};
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Render, Styled, Subscription, Window, div,
    prelude::FluentBuilder as _,
};
use gpui_kit::component::theme::ActiveTheme;

pub struct ServolioShell {
    pub(crate) store: Entity<AppStore>,
    top_bar: Entity<TopBar>,
    sub_tabs: Entity<SubTabs>,
    quick_terminal: Entity<QuickTerminal>,
    command_center: Entity<CommandCenterModal>,

    overview_page: Entity<OverviewPage>,
    machine_overview_page: Entity<MachineOverviewPage>,
    projects_page: Entity<ProjectsPage>,
    project_detail_page: Entity<ProjectDetailPage>,
    commands_page: Entity<CommandsPage>,
    pub(crate) settings_page: Entity<SettingsPage>,

    was_command_center_open: bool,
    focus_handle: FocusHandle,
    _obs_store: Subscription,
    _obs_appearance: Subscription,
}

impl ServolioShell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let store = cx.new(|cx| {
            let mut s = AppStore::new().expect("Failed to initialize Servolio store");
            s.init_startup(cx);
            s
        });

        let initial_theme = store.read(cx).settings.theme;
        apply_theme(initial_theme, Some(window), cx);

        let top_bar = cx.new(|_| TopBar::new(store.clone()));
        let sub_tabs = cx.new(|_| SubTabs::new(store.clone()));
        let quick_terminal = cx.new(|cx| QuickTerminal::new(store.clone(), window, cx));
        let command_center = cx.new(|cx| CommandCenterModal::new(store.clone(), window, cx));

        let overview_page = cx.new(|_| OverviewPage::new(store.clone()));
        let machine_overview_page = cx.new(|_| MachineOverviewPage::new(store.clone()));
        let projects_page = cx.new(|cx| ProjectsPage::new(store.clone(), window, cx));
        let project_detail_page = cx.new(|cx| ProjectDetailPage::new(store.clone(), window, cx));
        let commands_page = cx.new(|cx| CommandsPage::new(store.clone(), window, cx));
        let settings_page = cx.new(|cx| SettingsPage::new(store.clone(), window, cx));

        let _obs_store = cx.observe(&store, |_, _, cx| {
            cx.notify();
        });

        let store_app = store.clone();
        let _obs_appearance = window.observe_window_appearance(move |window, cx| {
            let pref = store_app.read(cx).settings.theme;
            if pref == ThemePreference::System {
                apply_theme(ThemePreference::System, Some(window), cx);
            }
        });

        Self {
            store,
            top_bar,
            sub_tabs,
            quick_terminal,
            command_center,
            overview_page,
            machine_overview_page,
            projects_page,
            project_detail_page,
            commands_page,
            settings_page,
            was_command_center_open: false,
            focus_handle: cx.focus_handle(),
            _obs_store,
            _obs_appearance,
        }
    }

    fn on_key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(action) = self.store.read(cx).recording_shortcut {
            if ev.keystroke.key == "escape" {
                self.store.update(cx, |s, cx| {
                    s.recording_shortcut = None;
                    cx.notify();
                });
                return;
            }
            if let Some(binding) = format_keystroke(&ev.keystroke) {
                self.store.update(cx, |s, cx| {
                    s.settings.set_shortcut(action, binding);
                    s.recording_shortcut = None;
                    s.save_settings(window, cx);
                });
            }
            return;
        }

        let action = {
            let settings = &self.store.read(cx).settings;
            match_shortcut_action(&ev.keystroke, settings)
        };

        if let Some(act) = action {
            window.prevent_default();
            match act {
                ShortcutAction::CommandCenter => {
                    let will_open = !self.store.read(cx).command_center_open;
                    self.store.update(cx, |s, cx| {
                        s.command_center_open = will_open;
                        cx.notify();
                    });
                }
                ShortcutAction::ToggleTerminal => {
                    self.store.update(cx, |s, cx| {
                        s.terminal_open = !s.terminal_open;
                        cx.notify();
                    });
                }
                ShortcutAction::OpenSettings => {
                    self.store.update(cx, |s, cx| {
                        s.navigate(AppRoute::Settings, cx);
                    });
                }
                ShortcutAction::GoOverview => {
                    self.store.update(cx, |s, cx| {
                        s.navigate(AppRoute::Overview, cx);
                    });
                }
                ShortcutAction::AddMachine => {
                    open_machine_dialog(self.store.clone(), None, window, cx);
                }
            }
        }
    }
}

impl Focusable for ServolioShell {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for ServolioShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.store.read(cx);
        let route = state.route.clone();
        let command_center_open = state.command_center_open;

        if command_center_open && !self.was_command_center_open {
            self.command_center
                .update(cx, |m, cx| m.focus_search(window, cx));
        }
        self.was_command_center_open = command_center_open;

        let is_machine_route = matches!(
            route,
            AppRoute::MachineOverview
                | AppRoute::Commands
                | AppRoute::Projects
                | AppRoute::ProjectDetail(_)
        );

        div()
            .id("servolio-shell")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .size_full()
            .relative()
            .bg(cx.theme().secondary)
            .text_color(cx.theme().foreground)
            .font_family(cx.theme().font_family.clone())
            .flex()
            .flex_col()
            .child(gpui_kit::component::TitleBar::new())
            .child(self.top_bar.clone())
            .when(is_machine_route, |el| el.child(self.sub_tabs.clone()))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .child(match route {
                        AppRoute::Overview => self.overview_page.clone().into_any_element(),
                        AppRoute::MachineOverview => {
                            self.machine_overview_page.clone().into_any_element()
                        }
                        AppRoute::Projects => self.projects_page.clone().into_any_element(),
                        AppRoute::ProjectDetail(_) => {
                            self.project_detail_page.clone().into_any_element()
                        }
                        AppRoute::Commands => self.commands_page.clone().into_any_element(),
                        AppRoute::Settings => self.settings_page.clone().into_any_element(),
                    }),
            )
            .when(is_machine_route, |el| {
                el.child(self.quick_terminal.clone())
            })
            .when(command_center_open, |el| {
                el.child(self.command_center.clone())
            })
    }
}
