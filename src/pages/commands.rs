use crate::app::AppStore;
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{
    AppInput, command_row, empty_state, grouped_list_card, page_container, section_header,
};
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    Window, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, Sizable};

/// Machine Commands Page (`servolio_commands`) showing `Saved Commands` and `Built-in Commands`
/// in unified pure-white grouped list cards with per-command inline expandable terminals.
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
        let pal = studio_palette(cx);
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

        div()
            .id("commands-page-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(DesignTokens::PAGE_PADDING)
            .child(
                page_container()
                    .gap(DesignTokens::GAP_XL)
                    // Saved Commands section
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(DesignTokens::GAP_SM)
                            .child(section_header(
                                "Saved Commands",
                                Some(cmds.len()),
                                Some(
                                    div()
                                        .w(px(240.0))
                                        .child(
                                            AppInput::new(&self.search_input)
                                                .prefix(
                                                    Icon::new(IconName::Search)
                                                        .xsmall()
                                                        .text_color(pal.on_surface_variant),
                                                )
                                                .cleanable(true),
                                        )
                                        .into_any_element(),
                                ),
                                cx,
                            ))
                            .when(cmds.is_empty(), |el| {
                                el.child(empty_state(
                                    "No saved commands",
                                    "Click '+ Add Command' in the top bar to save a reusable global or machine command.",
                                    IconName::SquareTerminal,
                                    cx,
                                ))
                            })
                            .when(!cmds.is_empty(), |el| {
                                el.child(
                                    grouped_list_card(cx).children(
                                        cmds.into_iter().enumerate().map(|(idx, cmd)| {
                                            let latest_exec = state
                                                .executions
                                                .iter()
                                                .find(|e| {
                                                    e.command_id.as_deref() == Some(&cmd.id)
                                                })
                                                .cloned();
                                            command_row(
                                                "scmd",
                                                idx,
                                                cmd,
                                                latest_exec,
                                                true,
                                                true,
                                                None,
                                                false,
                                                self.store.clone(),
                                                cx,
                                            )
                                        }),
                                    ),
                                )
                            }),
                    )
                    // Built-in Commands section
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(DesignTokens::GAP_SM)
                            .child(section_header(
                                "Built-in Commands",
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
                            .when(!builtins.is_empty(), |el| {
                                el.child(
                                    grouped_list_card(cx).children(
                                        builtins.into_iter().enumerate().map(|(idx, cmd)| {
                                            let latest_exec = state
                                                .executions
                                                .iter()
                                                .find(|e| {
                                                    e.command_id.as_deref() == Some(&cmd.id)
                                                })
                                                .cloned();
                                            command_row(
                                                "bcmd",
                                                idx,
                                                cmd,
                                                latest_exec,
                                                false,
                                                false,
                                                None,
                                                false,
                                                self.store.clone(),
                                                cx,
                                            )
                                        }),
                                    ),
                                )
                            }),
                    ),
            )
    }
}
