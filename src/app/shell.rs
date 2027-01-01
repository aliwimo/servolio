use crate::app::shortcuts::{format_keystroke, match_shortcut_action};
use crate::app::{AppRoute, AppStore};
use crate::entities::{ShortcutAction, ThemePreference};
use crate::pages::{
    commands::CommandsPage, machine_overview::MachineOverviewPage, open_ports::OpenPortsPage,
    overview::OverviewPage, processes::ProcessesPage, project_detail::ProjectDetailPage,
    projects::ProjectsPage, services::ServicesPage, settings::SettingsPage,
    workflow_editor::WorkflowEditorPage, workflows::WorkflowsPage,
};
use crate::shared::theme::apply_theme;
use crate::widgets::{
    command_center::CommandCenterModal, context_header::ContextHeader,
    machine_dialog::open_machine_dialog, quick_terminal::QuickTerminal, sidebar::AppSidebar,
};
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Render, Styled, Subscription, Window, div,
    prelude::FluentBuilder as _,
};
use gpui_kit::component::theme::ActiveTheme;

pub struct ServolioShell {
    pub(crate) store: Entity<AppStore>,
    sidebar: Entity<AppSidebar>,
    context_header: Entity<ContextHeader>,
    quick_terminal: Entity<QuickTerminal>,
    command_center: Entity<CommandCenterModal>,

    overview_page: Entity<OverviewPage>,
    machine_overview_page: Entity<MachineOverviewPage>,
    projects_page: Entity<ProjectsPage>,
    project_detail_page: Entity<ProjectDetailPage>,
    commands_page: Entity<CommandsPage>,
    workflows_page: Entity<WorkflowsPage>,
    workflow_editor_page: Entity<WorkflowEditorPage>,
    open_ports_page: Entity<OpenPortsPage>,
    services_page: Entity<ServicesPage>,
    processes_page: Entity<ProcessesPage>,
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

        let sidebar = cx.new(|_| AppSidebar::new(store.clone()));
        let context_header = cx.new(|_| ContextHeader::new(store.clone()));
        let quick_terminal = cx.new(|cx| QuickTerminal::new(store.clone(), window, cx));
        let command_center = cx.new(|cx| CommandCenterModal::new(store.clone(), window, cx));

        let overview_page = cx.new(|_| OverviewPage::new(store.clone()));
        let projects_page = cx.new(|cx| ProjectsPage::new(store.clone(), window, cx));
        let project_detail_page = cx.new(|cx| ProjectDetailPage::new(store.clone(), window, cx));
        let commands_page = cx.new(|cx| CommandsPage::new(store.clone(), window, cx));
        let workflows_page = cx.new(|cx| WorkflowsPage::new(store.clone(), window, cx));
        let workflow_editor_page =
            cx.new(|cx| WorkflowEditorPage::new(store.clone(), window, cx));
        let open_ports_page = cx.new(|cx| OpenPortsPage::new(store.clone(), window, cx));
        let services_page = cx.new(|cx| ServicesPage::new(store.clone(), window, cx));
        let machine_overview_page = cx.new(|_| {
            MachineOverviewPage::new(
                store.clone(),
                commands_page.clone(),
                workflows_page.clone(),
                open_ports_page.clone(),
                services_page.clone(),
            )
        });
        let processes_page = cx.new(|cx| ProcessesPage::new(store.clone(), window, cx));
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

        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        Self {
            store,
            sidebar,
            context_header,
            quick_terminal,
            command_center,
            overview_page,
            machine_overview_page,
            projects_page,
            project_detail_page,
            commands_page,
            workflows_page,
            workflow_editor_page,
            open_ports_page,
            services_page,
            processes_page,
            settings_page,
            was_command_center_open: false,
            focus_handle,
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
                    let show_quick_terminal = !matches!(
                        self.store.read(cx).route,
                        AppRoute::Settings | AppRoute::Overview | AppRoute::Processes
                    );
                    if show_quick_terminal {
                        self.quick_terminal
                            .update(cx, |qt, cx| qt.focus_input(window, cx));
                    }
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

        let show_quick_terminal = !matches!(
            route,
            AppRoute::Settings | AppRoute::Overview | AppRoute::Processes
        );

        div()
            .id("servolio-shell")
            .track_focus(&self.focus_handle)
            .capture_key_down(cx.listener(Self::on_key_down))
            .size_full()
            .relative()
            .bg(cx.theme().secondary)
            .text_color(cx.theme().foreground)
            .font_family(cx.theme().font_family.clone())
            .flex()
            .flex_col()
            .child(gpui_kit::component::TitleBar::new())
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_row()
                    .overflow_hidden()
                    .child(self.sidebar.clone())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .overflow_hidden()
                            .child(self.context_header.clone())
                            .child(
                                div()
                                    .flex_1()
                                    .min_h_0()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .overflow_hidden()
                                    .child(match route {
                                        AppRoute::Overview => {
                                            self.overview_page.clone().into_any_element()
                                        }
                                        AppRoute::MachineOverview => {
                                            self.machine_overview_page.clone().into_any_element()
                                        }
                                        AppRoute::Projects => {
                                            self.projects_page.clone().into_any_element()
                                        }
                                        AppRoute::ProjectDetail(_) => {
                                            self.project_detail_page.clone().into_any_element()
                                        }
                                        AppRoute::Commands => {
                                            self.commands_page.clone().into_any_element()
                                        }
                                        AppRoute::Workflows => {
                                            self.workflows_page.clone().into_any_element()
                                        }
                                        AppRoute::WorkflowEditor => {
                                            self.workflow_editor_page.clone().into_any_element()
                                        }
                                        AppRoute::OpenPorts => {
                                            self.open_ports_page.clone().into_any_element()
                                        }
                                        AppRoute::Services => {
                                            self.services_page.clone().into_any_element()
                                        }
                                        AppRoute::Processes => {
                                            self.processes_page.clone().into_any_element()
                                        }
                                        AppRoute::Settings => {
                                            self.settings_page.clone().into_any_element()
                                        }
                                    }),
                            )
                            .when(show_quick_terminal, |el| {
                                el.child(self.quick_terminal.clone())
                            }),
                    ),
            )
            .when(command_center_open, |el| {
                el.child(self.command_center.clone())
            })
    }
}
