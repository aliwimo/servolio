use crate::app::{AppRoute, AppStore};
use crate::entities::{CommandItem, CommandScope, MachineStatus, WorkflowRunStatus};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{AppInput, mono_text};
use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, FontWeight, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Render, StatefulInteractiveElement, Styled,
    Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, Sizable};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PaletteSection {
    Commands,
    Workflows,
    GoTo,
}

impl PaletteSection {
    fn label(self) -> &'static str {
        match self {
            Self::Commands => "Commands",
            Self::Workflows => "Workflows",
            Self::GoTo => "Go to",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StatusDotTone {
    Online,
    Connecting,
    Error,
    Offline,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PaletteTrailing {
    None,
    Shortcut(u8),
    StatusDot(StatusDotTone),
}

#[derive(Clone, Debug)]
enum PaletteTarget {
    Command(String),
    Workflow(String),
    Project(String),
    Machine(String),
    Route(AppRoute),
}

#[derive(Clone, Debug)]
struct PaletteItem {
    section: PaletteSection,
    icon: IconName,
    title: String,
    context: Option<String>,
    search_haystack: String,
    trailing: PaletteTrailing,
    target: PaletteTarget,
}

pub struct CommandCenterModal {
    store: Entity<AppStore>,
    search_input: Entity<InputState>,
    selected_index: usize,
    focus_handle: FocusHandle,
    _search_sub: Subscription,
}

impl CommandCenterModal {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Type a command, workflow, or project...")
        });
        let _search_sub = cx.subscribe(&search_input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.selected_index = 0;
                cx.notify();
            }
        });
        Self {
            store,
            search_input,
            selected_index: 0,
            focus_handle: cx.focus_handle(),
            _search_sub,
        }
    }

    pub fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_index = 0;
        self.search_input.update(cx, |input, cx| {
            input.set_value(String::new(), window, cx);
        });
        self.search_input.focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.store.update(cx, |s, cx| {
            s.command_center_open = false;
            cx.notify();
        });
    }

    fn build_items(&self, cx: &App) -> Vec<PaletteItem> {
        let query = self.search_input.read(cx).value().trim().to_lowercase();
        let state = self.store.read(cx);
        let tokens: Vec<&str> = query.split_whitespace().collect();
        let is_searching = !tokens.is_empty();

        // 1. Commands (quick-run / pinned first, then remaining commands)
        let mut ordered_cmds = state.quick_run_commands();
        for c in &state.commands {
            if !ordered_cmds.iter().any(|existing| existing.id == c.id) {
                ordered_cmds.push(c.clone());
            }
        }

        let pinned_count = state
            .settings
            .pinned_command_ids
            .iter()
            .filter(|id| ordered_cmds.iter().any(|c| &c.id == *id))
            .count();
        let shortcut_slots: usize = if pinned_count > 0 {
            pinned_count.min(9)
        } else {
            ordered_cmds.len().min(2)
        };

        let mut command_items: Vec<PaletteItem> = ordered_cmds
            .into_iter()
            .enumerate()
            .map(|(idx, c)| {
                let ctx = command_context(&c, state);
                let shortcut = if idx < shortcut_slots {
                    PaletteTrailing::Shortcut((idx + 1) as u8)
                } else {
                    PaletteTrailing::None
                };
                let haystack = build_haystack(&[
                    &c.name,
                    ctx.as_deref().unwrap_or(""),
                    &c.command,
                    c.description.as_deref().unwrap_or(""),
                    &c.tags.join(" "),
                    "command commands",
                ]);
                PaletteItem {
                    section: PaletteSection::Commands,
                    icon: command_icon(&c),
                    title: c.name,
                    context: ctx,
                    search_haystack: haystack,
                    trailing: shortcut,
                    target: PaletteTarget::Command(c.id),
                }
            })
            .collect();

        // 2. Workflows
        let mut workflow_items: Vec<PaletteItem> = state
            .workflows
            .iter()
            .map(|wf| {
                let step_count = wf.steps.len();
                let steps_label = if step_count == 1 {
                    "1 step".to_string()
                } else {
                    format!("{} steps", step_count)
                };
                let is_running = state
                    .workflow_runs
                    .get(&wf.id)
                    .map(|r| matches!(r.status, WorkflowRunStatus::Running { .. }))
                    .unwrap_or(false);
                let haystack = build_haystack(&[
                    &wf.name,
                    &steps_label,
                    wf.description.as_deref().unwrap_or(""),
                    wf.application_name.as_deref().unwrap_or(""),
                    "workflow workflows",
                ]);
                PaletteItem {
                    section: PaletteSection::Workflows,
                    icon: IconName::ListChecks,
                    title: wf.name.clone(),
                    context: Some(steps_label),
                    search_haystack: haystack,
                    trailing: if is_running {
                        PaletteTrailing::StatusDot(StatusDotTone::Online)
                    } else {
                        PaletteTrailing::None
                    },
                    target: PaletteTarget::Workflow(wf.id.clone()),
                }
            })
            .collect();

        // 3. Go to (Projects, Machines, Navigation)
        let mut goto_items: Vec<PaletteItem> = Vec::new();

        for app in &state.applications {
            let machine_name = state
                .machines
                .iter()
                .find(|m| m.id == app.machine_id)
                .map(|m| m.name.clone());
            let is_running = state.is_application_running(&app.id);
            let haystack = build_haystack(&[
                &app.name,
                machine_name.as_deref().unwrap_or(""),
                app.project_type.label(),
                &app.display_path(),
                "project projects go to",
            ]);
            goto_items.push(PaletteItem {
                section: PaletteSection::GoTo,
                icon: app.icon(),
                title: app.name.clone(),
                context: machine_name,
                search_haystack: haystack,
                trailing: if is_running {
                    PaletteTrailing::StatusDot(StatusDotTone::Online)
                } else {
                    PaletteTrailing::None
                },
                target: PaletteTarget::Project(app.id.clone()),
            });
        }

        for m in &state.machines {
            let context = if m.is_local() {
                None
            } else {
                Some(m.display_target())
            };
            let dot = match m.status {
                MachineStatus::Online => StatusDotTone::Online,
                MachineStatus::Connecting => StatusDotTone::Connecting,
                MachineStatus::Error(_) => StatusDotTone::Error,
                MachineStatus::Offline => StatusDotTone::Offline,
            };
            let haystack = build_haystack(&[
                &m.name,
                &m.display_target(),
                m.status.label(),
                "machine machines host server go to",
            ]);
            goto_items.push(PaletteItem {
                section: PaletteSection::GoTo,
                icon: if m.is_local() {
                    IconName::Laptop
                } else {
                    IconName::Server
                },
                title: m.name.clone(),
                context,
                search_haystack: haystack,
                trailing: PaletteTrailing::StatusDot(dot),
                target: PaletteTarget::Machine(m.id.clone()),
            });
        }

        let nav_entries: &[(&str, &str, IconName, AppRoute)] = &[
            (
                "Overview",
                "All machines & active operations",
                IconName::LayoutDashboard,
                AppRoute::Overview,
            ),
            (
                "Processes",
                "Running & historical commands",
                IconName::Activity,
                AppRoute::Processes,
            ),
            (
                "Projects",
                "Applications & repositories",
                IconName::Folder,
                AppRoute::Projects,
            ),
            (
                "Commands",
                "Command registry",
                IconName::SquareTerminal,
                AppRoute::Commands,
            ),
            (
                "Ports",
                "Open TCP & UDP ports",
                IconName::Network,
                AppRoute::OpenPorts,
            ),
            (
                "Services",
                "Managed machine services",
                IconName::Database,
                AppRoute::Services,
            ),
            (
                "Settings",
                "Appearance, SSH & shortcuts",
                IconName::Settings,
                AppRoute::Settings,
            ),
        ];

        for (title, desc, icon, route) in nav_entries {
            goto_items.push(PaletteItem {
                section: PaletteSection::GoTo,
                icon: *icon,
                title: (*title).to_string(),
                context: Some((*desc).to_string()),
                search_haystack: build_haystack(&[title, desc, "page navigation go to"]),
                trailing: PaletteTrailing::None,
                target: PaletteTarget::Route(route.clone()),
            });
        }

        if is_searching {
            filter_and_rank(&mut command_items, &tokens, &query, 10);
            filter_and_rank(&mut workflow_items, &tokens, &query, 8);
            filter_and_rank(&mut goto_items, &tokens, &query, 10);
        } else {
            command_items.truncate(5);
            workflow_items.truncate(4);
            goto_items.truncate(12);
        }

        let mut all = Vec::with_capacity(
            command_items.len() + workflow_items.len() + goto_items.len(),
        );
        all.extend(command_items);
        all.extend(workflow_items);
        all.extend(goto_items);
        all
    }

    fn activate_item(&mut self, item: &PaletteItem, window: &mut Window, cx: &mut Context<Self>) {
        self.store.update(cx, |store, cx| {
            match &item.target {
                PaletteTarget::Command(id) => {
                    if let Some(cmd) = store.commands.iter().find(|c| &c.id == id).cloned() {
                        store.run_command_item(&cmd, false, window, cx);
                    }
                }
                PaletteTarget::Workflow(id) => {
                    store.run_workflow(id, window, cx);
                }
                PaletteTarget::Project(id) => {
                    store.select_application(Some(id.clone()), true, cx);
                }
                PaletteTarget::Machine(id) => {
                    store.select_machine(id.clone(), cx);
                }
                PaletteTarget::Route(r) => {
                    store.navigate(r.clone(), cx);
                }
            }
            store.command_center_open = false;
            cx.notify();
        });
    }

    fn on_key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let items = self.build_items(cx);

        // Quick-run command shortcuts: ⌘1..⌘9 (macOS) / Ctrl+1..Ctrl+9 (other)
        let primary_mod = if cfg!(target_os = "macos") {
            ev.keystroke.modifiers.platform && !ev.keystroke.modifiers.control
        } else {
            ev.keystroke.modifiers.control && !ev.keystroke.modifiers.platform
        };
        if primary_mod && !ev.keystroke.modifiers.alt && !ev.keystroke.modifiers.shift {
            if let Ok(digit) = ev.keystroke.key.parse::<u8>() {
                if (1..=9).contains(&digit) {
                    if let Some(item) = items
                        .iter()
                        .find(|i| i.trailing == PaletteTrailing::Shortcut(digit))
                        .cloned()
                    {
                        window.prevent_default();
                        cx.stop_propagation();
                        self.activate_item(&item, window, cx);
                        return;
                    }
                }
            }
        }

        match ev.keystroke.key.as_str() {
            "escape" => {
                window.prevent_default();
                cx.stop_propagation();
                self.close(cx);
            }
            "down" => {
                window.prevent_default();
                cx.stop_propagation();
                if !items.is_empty() {
                    self.selected_index = (self.selected_index + 1) % items.len();
                    cx.notify();
                }
            }
            "up" => {
                window.prevent_default();
                cx.stop_propagation();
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
                window.prevent_default();
                cx.stop_propagation();
                if let Some(item) = items.get(self.selected_index).cloned() {
                    self.activate_item(&item, window, cx);
                }
            }
            _ => {}
        }
    }
}

fn command_icon(cmd: &CommandItem) -> IconName {
    let lower_name = cmd.name.to_lowercase();
    let lower_cmd = cmd.command.to_lowercase();
    if lower_name.contains("lint")
        || lower_name.contains("test")
        || lower_name.contains("check")
        || lower_name.contains("fmt")
        || lower_name.contains("format")
        || lower_cmd.contains("eslint")
        || lower_cmd.contains("clippy")
    {
        IconName::CircleCheck
    } else if lower_name.contains("run")
        || lower_name.contains("dev")
        || lower_name.contains("start")
        || lower_name.contains("serve")
        || lower_name.contains("watch")
    {
        IconName::Play
    } else {
        IconName::SquareTerminal
    }
}

fn command_context(cmd: &CommandItem, store: &AppStore) -> Option<String> {
    if let Some(app_id) = &cmd.application_id {
        if let Some(app) = store.applications.iter().find(|a| &a.id == app_id) {
            return Some(app.name.clone());
        }
    }
    if let Some(machine_id) = &cmd.machine_id {
        if let Some(m) = store.machines.iter().find(|m| &m.id == machine_id) {
            return Some(m.name.clone());
        }
    }
    match cmd.scope {
        CommandScope::Global => Some("Global".to_string()),
        CommandScope::Machine => store.selected_machine().map(|m| m.name.clone()),
        CommandScope::Project => None,
    }
}

fn build_haystack(parts: &[&str]) -> String {
    parts
        .iter()
        .filter(|p| !p.is_empty())
        .map(|p| p.to_lowercase())
        .collect::<Vec<_>>()
        .join(" ")
}

fn filter_and_rank(items: &mut Vec<PaletteItem>, tokens: &[&str], full_query: &str, limit: usize) {
    items.retain(|item| tokens.iter().all(|tok| item.search_haystack.contains(tok)));
    items.sort_by_key(|item| {
        let title_lower = item.title.to_lowercase();
        if title_lower == full_query {
            0u8
        } else if title_lower.starts_with(full_query) {
            1u8
        } else if title_lower.contains(full_query) {
            2u8
        } else {
            3u8
        }
    });
    items.truncate(limit);
}

fn format_quick_shortcut(digit: u8) -> String {
    #[cfg(target_os = "macos")]
    {
        format!("⌘{}", digit)
    }
    #[cfg(not(target_os = "macos"))]
    {
        format!("Ctrl+{}", digit)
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
        if items.is_empty() {
            self.selected_index = 0;
        } else if self.selected_index >= items.len() {
            self.selected_index = items.len() - 1;
        }

        let backdrop_alpha = if pal.is_dark { 0.55 } else { 0.32 };

        // Group flat items by section while preserving global flat indices for keyboard nav
        let mut sections: Vec<(PaletteSection, Vec<(usize, PaletteItem)>)> = Vec::new();
        for (idx, item) in items.into_iter().enumerate() {
            if let Some(last) = sections.last_mut() {
                if last.0 == item.section {
                    last.1.push((idx, item));
                    continue;
                }
            }
            sections.push((item.section, vec![(idx, item)]));
        }

        div()
            .id("command-center-backdrop")
            .occlude()
            .track_focus(&self.focus_handle)
            .capture_key_down(cx.listener(Self::on_key_down))
            .absolute()
            .inset_0()
            .bg(gpui::hsla(0.0, 0.0, 0.0, backdrop_alpha))
            .flex()
            .justify_center()
            .items_start()
            .pt(px(84.0))
            .on_click(cx.listener(|this, _, _, cx| {
                this.close(cx);
            }))
            .child(
                div()
                    .id("command-center-panel")
                    .w(DesignTokens::DIALOG_WIDTH_MD)
                    .max_h(px(480.0))
                    .bg(pal.card)
                    .border_1()
                    .border_color(pal.outline_variant)
                    .rounded(DesignTokens::RADIUS_LG)
                    .shadow_lg()
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .on_click(|_, _, cx| {
                        cx.stop_propagation();
                    })
                    // Search header
                    .child(
                        div()
                            .px_4()
                            .py_3()
                            .border_b_1()
                            .border_color(pal.outline_variant)
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .child(
                                Icon::new(IconName::Search)
                                    .small()
                                    .text_color(pal.outline),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(AppInput::new(&self.search_input).ghost()),
                            )
                            .child(
                                div()
                                    .id("command-center-esc-pill")
                                    .flex_shrink_0()
                                    .px(px(6.0))
                                    .py(px(2.0))
                                    .rounded(DesignTokens::RADIUS_SM)
                                    .bg(pal.surface_low)
                                    .border_1()
                                    .border_color(pal.outline_variant)
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(pal.card_hover))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.close(cx);
                                    }))
                                    .child(
                                        mono_text("ESC", cx)
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(pal.on_surface_variant),
                                    ),
                            ),
                    )
                    // Grouped results list
                    .child(
                        div()
                            .id("command-center-list")
                            .flex_1()
                            .max_h(px(376.0))
                            .overflow_y_scrollbar()
                            .px_2()
                            .py_2()
                            .flex()
                            .flex_col()
                            .when(sections.is_empty(), |el| {
                                el.child(
                                    div()
                                        .py_10()
                                        .text_center()
                                        .text_size(px(13.0))
                                        .text_color(pal.on_surface_variant)
                                        .child("No matching commands, workflows, or destinations"),
                                )
                            })
                            .children(sections.into_iter().enumerate().map(
                                |(sec_idx, (section, section_items))| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .when(sec_idx > 0, |el| el.mt_2p5())
                                        .child(
                                            div()
                                                .px_2p5()
                                                .pb_1()
                                                .pt(if sec_idx == 0 { px(2.0) } else { px(4.0) })
                                                .text_size(px(11.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(pal.on_surface_variant)
                                                .child(section.label()),
                                        )
                                        .children(section_items.into_iter().map(|(idx, item)| {
                                            let is_selected = idx == self.selected_index;
                                            let item_click = item.clone();
                                            let icon_color = if is_selected {
                                                pal.on_surface
                                            } else {
                                                pal.on_surface_variant
                                            };

                                            div()
                                                .id(("palette-item", idx))
                                                .px_2p5()
                                                .py(px(7.0))
                                                .rounded(DesignTokens::RADIUS_MD)
                                                .cursor_pointer()
                                                .bg(if is_selected {
                                                    pal.card_hover
                                                } else {
                                                    gpui::transparent_black()
                                                })
                                                .hover(move |s| s.bg(pal.card_hover))
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .gap_3()
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        this.activate_item(
                                                            &item_click,
                                                            window,
                                                            cx,
                                                        );
                                                    },
                                                ))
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
                                                                .w(px(16.0))
                                                                .flex()
                                                                .items_center()
                                                                .justify_center()
                                                                .child(
                                                                    Icon::new(item.icon)
                                                                        .xsmall()
                                                                        .text_color(icon_color),
                                                                ),
                                                        )
                                                        .child(
                                                            div()
                                                                .flex_shrink_0()
                                                                .text_size(px(13.5))
                                                                .font_weight(if is_selected {
                                                                    FontWeight::MEDIUM
                                                                } else {
                                                                    FontWeight::NORMAL
                                                                })
                                                                .text_color(pal.on_surface)
                                                                .child(item.title),
                                                        )
                                                        .when_some(item.context, |el, ctx_text| {
                                                            el.child(
                                                                div()
                                                                    .min_w_0()
                                                                    .text_size(px(12.5))
                                                                    .text_color(pal.outline)
                                                                    .truncate()
                                                                    .child(ctx_text),
                                                            )
                                                        }),
                                                )
                                                .child(match item.trailing {
                                                    PaletteTrailing::None => {
                                                        div().into_any_element()
                                                    }
                                                    PaletteTrailing::Shortcut(digit) => mono_text(
                                                        format_quick_shortcut(digit),
                                                        cx,
                                                    )
                                                    .flex_shrink_0()
                                                    .text_size(px(12.0))
                                                    .text_color(pal.outline)
                                                    .into_any_element(),
                                                    PaletteTrailing::StatusDot(tone) => {
                                                        let dot_color = match tone {
                                                            StatusDotTone::Online => pal.success,
                                                            StatusDotTone::Connecting => {
                                                                pal.warning
                                                            }
                                                            StatusDotTone::Error => pal.error,
                                                            StatusDotTone::Offline => {
                                                                pal.outline.opacity(0.45)
                                                            }
                                                        };
                                                        div()
                                                            .flex_shrink_0()
                                                            .size(px(7.0))
                                                            .rounded_full()
                                                            .bg(dot_color)
                                                            .into_any_element()
                                                    }
                                                })
                                        }))
                                },
                            )),
                    )
                    // Footer hint bar
                    .child(
                        div()
                            .px_4()
                            .py_2p5()
                            .rounded_b(px(11.0))
                            .border_t_1()
                            .border_color(pal.outline_variant)
                            .bg(pal.surface_low)
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_size(px(11.5))
                            .text_color(pal.on_surface_variant)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_4()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .child(
                                                mono_text("↑↓", cx)
                                                    .text_size(px(11.0))
                                                    .text_color(pal.outline),
                                            )
                                            .child(
                                                div()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(pal.on_surface_variant)
                                                    .child("Navigate"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .child(
                                                mono_text("↵", cx)
                                                    .text_size(px(11.5))
                                                    .text_color(pal.outline),
                                            )
                                            .child(
                                                div()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(pal.on_surface_variant)
                                                    .child("Run / Open"),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .child(
                                        mono_text("ESC", cx)
                                            .text_size(px(11.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(pal.on_surface),
                                    )
                                    .child(
                                        div()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(pal.on_surface_variant)
                                            .child("Close"),
                                    ),
                            ),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_item(section: PaletteSection, title: &str, extra: &str) -> PaletteItem {
        PaletteItem {
            section,
            icon: IconName::Play,
            title: title.to_string(),
            context: Some(extra.to_string()),
            search_haystack: build_haystack(&[title, extra]),
            trailing: PaletteTrailing::None,
            target: PaletteTarget::Route(AppRoute::Overview),
        }
    }

    #[test]
    fn filter_and_rank_prefers_prefix_and_matches_multi_token() {
        let mut items = vec![
            sample_item(PaletteSection::Commands, "Build server", "minima-web"),
            sample_item(PaletteSection::Commands, "Run server", "minima-web"),
            sample_item(PaletteSection::Commands, "Linter", "servolio-rust"),
        ];
        filter_and_rank(&mut items, &["run", "minima"], "run minima", 10);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Run server");

        let mut ranked = vec![
            sample_item(PaletteSection::Commands, "Cargo run", "servolio-rust"),
            sample_item(PaletteSection::Commands, "Run server", "minima-web"),
        ];
        filter_and_rank(&mut ranked, &["run"], "run", 10);
        assert_eq!(ranked[0].title, "Run server");
        assert_eq!(ranked[1].title, "Cargo run");
    }
}
