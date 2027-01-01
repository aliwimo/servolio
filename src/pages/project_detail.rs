use crate::app::{AppRoute, AppStore};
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

/// Project Detail Page (`servolio_minima_web` & `servolio_minima_web_inline_terminals`).
/// Project identity, stack badge, path, `YAML`, and `+ Add Command` live cleanly in `ContextHeader`,
/// leaving the workspace focused on `Project Commands` inside a unified `grouped_list_card`
/// with per-command expandable inline terminals.
pub struct ProjectDetailPage {
    store: Entity<AppStore>,
    search_input: Entity<InputState>,
}

impl ProjectDetailPage {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter commands..."));
        Self {
            store,
            search_input,
        }
    }
}

impl Render for ProjectDetailPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);
        let query = self.search_input.read(cx).value().trim().to_lowercase();
        let state = self.store.read(cx);

        let app_id = match &state.route {
            AppRoute::ProjectDetail(id) => id.clone(),
            _ => String::new(),
        };

        let Some(app) = state.applications.iter().find(|a| a.id == app_id).cloned() else {
            return div()
                .p(DesignTokens::PAGE_PADDING)
                .child(empty_state(
                    "Project not found",
                    "Select a project from the sidebar or machine overview.",
                    IconName::Folder,
                    cx,
                ))
                .into_any_element();
        };

        let cmds: Vec<_> = state
            .commands_for_project(&app.id)
            .into_iter()
            .filter(|c| {
                query.is_empty()
                    || c.name.to_lowercase().contains(&query)
                    || c.command.to_lowercase().contains(&query)
                    || c.tags.iter().any(|t| t.to_lowercase().contains(&query))
            })
            .cloned()
            .collect();

        div()
            .id("project-detail-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(DesignTokens::PAGE_PADDING)
            .child(
                page_container().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(DesignTokens::GAP_MD)
                        .child(section_header(
                            "Project Commands",
                            Some(cmds.len()),
                            Some(
                                div()
                                    .w(px(256.0))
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
                                "No commands in this project",
                                "Click '+ Add Command' or 'YAML' in the top bar to configure project commands.",
                                IconName::SquareTerminal,
                                cx,
                            ))
                        })
                        .when(!cmds.is_empty(), |el| {
                            el.child(
                                grouped_list_card(cx).children(cmds.into_iter().enumerate().map(
                                    |(idx, cmd)| {
                                        let latest_exec = state
                                            .executions
                                            .iter()
                                            .find(|e| e.command_id.as_deref() == Some(&cmd.id))
                                            .cloned();
                                        command_row(
                                            "pcmd",
                                            idx,
                                            cmd,
                                            latest_exec,
                                            true,
                                            false,
                                            None,
                                            false,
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
