use crate::app::AppStore;
use crate::entities::CommandScope;
use crate::shared::theme::DesignTokens;
use crate::ui::{AppInput, AppButton, command_row, empty_state, page_container, section_header};
use crate::widgets::command_dialog::open_command_dialog;
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    Window, div, prelude::FluentBuilder as _,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::Sizable;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;

pub struct CommandsPage {
    store: Entity<AppStore>,
    search_input: Entity<InputState>,
}

impl CommandsPage {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter commands..."));
        Self {
            store,
            search_input,
        }
    }
}

impl Render for CommandsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.search_input.read(cx).value().trim().to_lowercase();
        let state = self.store.read(cx);
        let machine_id = state.selected_machine_id.clone();

        let matches_query = |c: &crate::entities::CommandItem| {
            query.is_empty()
                || c.name.to_lowercase().contains(&query)
                || c.command.to_lowercase().contains(&query)
                || c.tags.iter().any(|t| t.to_lowercase().contains(&query))
        };

        let cmds: Vec<_> = state
            .commands_for_machine(&machine_id)
            .into_iter()
            .filter(|c| matches_query(c))
            .cloned()
            .collect();

        let builtins: Vec<_> = state
            .built_in_commands()
            .into_iter()
            .filter(|c| matches_query(c))
            .collect();

        let store_add = self.store.clone();
        let mid_add = machine_id.clone();

        div()
            .id("commands-page-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(DesignTokens::PAGE_PADDING)
            .child(
                page_container()
                    // Saved commands section
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(DesignTokens::GAP_SM)
                            .child(section_header(
                                "SAVED COMMANDS",
                                Some(cmds.len()),
                                Some(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .w(DesignTokens::SIDEBAR_WIDTH)
                                                .child(AppInput::new(&self.search_input)),
                                        )
                                        .child(
                                            AppButton::new("add-command-btn")
                                                .primary()
                                                .small()
                                                .icon(IconName::Plus)
                                                .label("Add Command")
                                                .tooltip("Create a new command")
                                                .on_click(move |_, window, cx| {
                                                    open_command_dialog(
                                                        store_add.clone(),
                                                        None,
                                                        CommandScope::Machine,
                                                        Some(mid_add.clone()),
                                                        None,
                                                        None,
                                                        window,
                                                        cx,
                                                    );
                                                }),
                                        )
                                        .into_any_element(),
                                ),
                                cx,
                            ))
                            .when(cmds.is_empty(), |el| {
                                el.child(empty_state(
                                    "No saved commands",
                                    "Click 'Add Command' to save a reusable global or machine command.",
                                    IconName::SquareTerminal,
                                    cx,
                                ))
                            })
                            .children(cmds.into_iter().enumerate().map(|(idx, cmd)| {
                                let latest_exec = state
                                    .executions
                                    .iter()
                                    .find(|e| e.command_id.as_deref() == Some(&cmd.id))
                                    .cloned();
                                command_row(
                                    "scmd",
                                    idx,
                                    cmd,
                                    latest_exec,
                                    true,
                                    true,
                                    self.store.clone(),
                                    cx,
                                )
                            })),
                    )
                    // Built-in commands section
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(DesignTokens::GAP_SM)
                            .child(section_header(
                                "BUILT-IN COMMANDS",
                                Some(builtins.len()),
                                None,
                                cx,
                            ))
                            .when(builtins.is_empty(), |el| {
                                el.child(empty_state(
                                    "No matching built-in commands",
                                    "Try clearing the filter above.",
                                    IconName::Search,
                                    cx,
                                ))
                            })
                            .children(builtins.into_iter().enumerate().map(|(idx, cmd)| {
                                let latest_exec = state
                                    .executions
                                    .iter()
                                    .find(|e| e.command_id.as_deref() == Some(&cmd.id))
                                    .cloned();
                                command_row(
                                    "bcmd",
                                    idx,
                                    cmd,
                                    latest_exec,
                                    false,
                                    false,
                                    self.store.clone(),
                                    cx,
                                )
                            })),
                    ),
            )
    }
}
