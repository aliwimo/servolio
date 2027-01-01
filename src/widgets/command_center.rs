use crate::app::{AppRoute, AppStore};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{AppInput, mono_text, subtle_pill};
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::InputState;
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};

#[derive(Clone)]
enum PaletteTarget {
    Route(AppRoute),
    Machine(String),
    Project(String),
    Command(String),
}

#[derive(Clone)]
struct PaletteItem {
    category: &'static str,
    icon: IconName,
    title: String,
    subtitle: String,
    mono_subtitle: bool,
    target: PaletteTarget,
}

pub struct CommandCenterModal {
    store: Entity<AppStore>,
    search_input: Entity<InputState>,
    selected_index: usize,
    focus_handle: FocusHandle,
}

impl CommandCenterModal {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Search navigation, machines, projects, commands...")
        });
        Self {
            store,
            search_input,
            selected_index: 0,
            focus_handle: cx.focus_handle(),
        }
    }

    pub fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_input.focus_handle(cx).focus(window, cx);
    }

    fn build_items(&self, cx: &App) -> Vec<PaletteItem> {
        let query = self.search_input.read(cx).value().trim().to_lowercase();
        let state = self.store.read(cx);

        let mut items = vec![
            PaletteItem {
                category: "Navigation",
                icon: IconName::LayoutDashboard,
                title: "Overview".to_string(),
                subtitle: "Machine dashboard & running commands".to_string(),
                mono_subtitle: false,
                target: PaletteTarget::Route(AppRoute::Overview),
            },
            PaletteItem {
                category: "Navigation",
                icon: IconName::Frame,
                title: "Projects".to_string(),
                subtitle: "Manage applications & stacks".to_string(),
                mono_subtitle: false,
                target: PaletteTarget::Route(AppRoute::Projects),
            },
            PaletteItem {
                category: "Navigation",
                icon: IconName::SquareTerminal,
                title: "Commands".to_string(),
                subtitle: "Global and machine command registry".to_string(),
                mono_subtitle: false,
                target: PaletteTarget::Route(AppRoute::Commands),
            },
            PaletteItem {
                category: "Navigation",
                icon: IconName::Activity,
                title: "Running Commands".to_string(),
                subtitle: "Active & historical command executions".to_string(),
                mono_subtitle: false,
                target: PaletteTarget::Route(AppRoute::Processes),
            },
            PaletteItem {
                category: "Navigation",
                icon: IconName::Network,
                title: "Ports".to_string(),
                subtitle: "Listening TCP & UDP ports on selected machine".to_string(),
                mono_subtitle: false,
                target: PaletteTarget::Route(AppRoute::OpenPorts),
            },
            PaletteItem {
                category: "Navigation",
                icon: IconName::Database,
                title: "Services".to_string(),
                subtitle: "Discover & toggle common services on selected machine".to_string(),
                mono_subtitle: false,
                target: PaletteTarget::Route(AppRoute::Services),
            },
            PaletteItem {
                category: "Navigation",
                icon: IconName::Settings,
                title: "Settings".to_string(),
                subtitle: "Themes, SSH, shortcuts, storage".to_string(),
                mono_subtitle: false,
                target: PaletteTarget::Route(AppRoute::Settings),
            },
        ];

        for m in &state.machines {
            items.push(PaletteItem {
                category: "Machine",
                icon: if m.is_local() {
                    IconName::WindowMaximize
                } else {
                    IconName::HardDrive
                },
                title: m.name.clone(),
                subtitle: format!("{} · {}", m.display_target(), m.status.label()),
                mono_subtitle: true,
                target: PaletteTarget::Machine(m.id.clone()),
            });
        }

        for a in &state.applications {
            items.push(PaletteItem {
                category: "Project",
                icon: a.icon(),
                title: a.name.clone(),
                subtitle: format!("{} · {}", a.project_type.label(), a.display_path()),
                mono_subtitle: true,
                target: PaletteTarget::Project(a.id.clone()),
            });
        }

        for c in &state.commands {
            items.push(PaletteItem {
                category: "Command",
                icon: IconName::SquareTerminal,
                title: c.name.clone(),
                subtitle: format!("$ {}", c.command),
                mono_subtitle: true,
                target: PaletteTarget::Command(c.id.clone()),
            });
        }

        if query.is_empty() {
            items.truncate(20);
            items
        } else {
            items
                .into_iter()
                .filter(|item| {
                    item.title.to_lowercase().contains(&query)
                        || item.subtitle.to_lowercase().contains(&query)
                        || item.category.to_lowercase().contains(&query)
                })
                .take(20)
                .collect()
        }
    }

    fn activate_item(&mut self, item: &PaletteItem, window: &mut Window, cx: &mut Context<Self>) {
        self.store.update(cx, |store, cx| {
            match &item.target {
                PaletteTarget::Route(r) => store.navigate(r.clone(), cx),
                PaletteTarget::Machine(id) => {
                    store.select_machine(id.clone(), cx);
                }
                PaletteTarget::Project(id) => {
                    store.select_application(Some(id.clone()), true, cx);
                }
                PaletteTarget::Command(id) => {
                    if let Some(cmd) = store.commands.iter().find(|c| &c.id == id).cloned() {
                        store.run_command_item(&cmd, false, window, cx);
                    }
                }
            }
            store.command_center_open = false;
            cx.notify();
        });
    }

    fn on_key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let items = self.build_items(cx);
        match ev.keystroke.key.as_str() {
            "escape" => {
                self.store.update(cx, |s, cx| {
                    s.command_center_open = false;
                    cx.notify();
                });
            }
            "down" => {
                if !items.is_empty() {
                    self.selected_index = (self.selected_index + 1) % items.len();
                    cx.notify();
                }
            }
            "up" => {
                if !items.is_empty() {
                    self.selected_index = if self.selected_index == 0 {
                        items.len() - 1
                    } else {
                        self.selected_index - 1
                    };
                    cx.notify();
                }
            }
            "enter" => {
                if let Some(item) = items.get(self.selected_index).cloned() {
                    self.activate_item(&item, window, cx);
                }
            }
            _ => {}
        }
    }
}

impl Focusable for CommandCenterModal {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for CommandCenterModal {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);
        let items = self.build_items(cx);
        if self.selected_index >= items.len() && !items.is_empty() {
            self.selected_index = items.len() - 1;
        }

        div()
            .id("command-center-backdrop")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .absolute()
            .inset_0()
            .bg(gpui::hsla(0.0, 0.0, 0.0, 0.45))
            .flex()
            .justify_center()
            .items_start()
            .pt(DesignTokens::HEADER_HEIGHT + DesignTokens::GAP_LG + DesignTokens::GAP_SM)
            .on_click(cx.listener(|this, _, _, cx| {
                this.store.update(cx, |s, cx| {
                    s.command_center_open = false;
                    cx.notify();
                });
            }))
            .child(
                div()
                    .id("command-center-panel")
                    .w(DesignTokens::DIALOG_WIDTH_MD)
                    .max_h(px(440.0))
                    .bg(cx.theme().background)
                    .border_1()
                    .border_color(cx.theme().border)
                    .rounded(DesignTokens::RADIUS_LG)
                    .shadow_lg()
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .on_click(|_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(
                        div()
                            .px_3()
                            .py_2p5()
                            .border_b_1()
                            .border_color(cx.theme().border)
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                Icon::new(IconName::Search)
                                    .xsmall()
                                    .text_color(cx.theme().muted_foreground),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .child(AppInput::new(&self.search_input).ghost()),
                            ),
                    )
                    .child(
                        div()
                            .id("command-center-list")
                            .flex_1()
                            .max_h(px(330.0))
                            .overflow_y_scrollbar()
                            .p_1p5()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .when(items.is_empty(), |el| {
                                el.child(
                                    div()
                                        .py_8()
                                        .text_center()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child("No matching items found"),
                                )
                            })
                            .children(items.into_iter().enumerate().map(|(idx, item)| {
                                let is_selected = idx == self.selected_index;
                                let item_click = item.clone();
                                div()
                                    .id(("palette-item", idx))
                                    .px_2p5()
                                    .py_2()
                                    .rounded(DesignTokens::RADIUS_SM)
                                    .cursor_pointer()
                                    .bg(if is_selected {
                                        cx.theme().accent
                                    } else {
                                        cx.theme().transparent
                                    })
                                    .hover(|s| s.bg(cx.theme().accent))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.activate_item(&item_click, window, cx);
                                    }))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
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
                                                        Icon::new(item.icon).xsmall().text_color(
                                                            cx.theme().muted_foreground,
                                                        ),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .font_weight(gpui::FontWeight::MEDIUM)
                                                            .text_color(cx.theme().foreground)
                                                            .truncate()
                                                            .child(item.title),
                                                    )
                                                    .child(if item.mono_subtitle {
                                                        mono_text(item.subtitle, cx)
                                                            .text_xs()
                                                            .text_color(cx.theme().muted_foreground)
                                                            .truncate()
                                                    } else {
                                                        div()
                                                            .text_xs()
                                                            .text_color(cx.theme().muted_foreground)
                                                            .truncate()
                                                            .child(item.subtitle)
                                                    }),
                                            ),
                                    )
                                    .child(subtle_pill(item.category, cx))
                            })),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_2()
                            .border_t_1()
                            .border_color(pal.outline_variant)
                            .bg(pal.surface_low)
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(pal.on_surface_variant)
                            .child("↑↓ navigate · Enter select")
                            .child(Kbd::new(gpui::Keystroke::parse("escape").unwrap())),
                    ),
            )
    }
}
