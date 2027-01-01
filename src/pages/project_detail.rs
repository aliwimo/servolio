use crate::app::{AppRoute, AppStore};
use crate::entities::ProjectDetailTab;
use crate::pages::workflows::WorkflowsPage;
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{
    AppInput, command_row, empty_state, grouped_list_card, numeric_badge, page_container,
    section_header,
};
use crate::widgets::env_manager::EnvManagerView;
use crate::widgets::yaml_editor_view::YamlEditorView;
use gpui::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, Sizable};

/// Project Detail Page with `Commands`, `Workflows`, and `Env` tabs (plus `YAML` via header button).
pub struct ProjectDetailPage {
    store: Entity<AppStore>,
    search_input: Entity<InputState>,
    workflows_page: Entity<WorkflowsPage>,
    env_manager: Entity<EnvManagerView>,
    yaml_editor: Entity<YamlEditorView>,
}

impl ProjectDetailPage {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter commands..."));
        let workflows_page =
            cx.new(|cx| WorkflowsPage::new_for_project(store.clone(), window, cx));
        let env_manager = cx.new(|cx| EnvManagerView::new(store.clone(), window, cx));
        let yaml_editor = cx.new(|cx| YamlEditorView::new(store.clone(), window, cx));
        Self {
            store,
            search_input,
            workflows_page,
            env_manager,
            yaml_editor,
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

        let active_tab = state.project_detail_tab;
        let total_cmds = state.commands_for_project(&app.id).len();
        let env_count = state.env_file_count;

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

        let make_tab = |id: &'static str,
                        label: &'static str,
                        icon: IconName,
                        badge: Option<usize>,
                        tab: ProjectDetailTab,
                        cx: &App| {
            let is_active = active_tab == tab;
            let store_t = self.store.clone();
            div()
                .id(id)
                .pb_2p5()
                .cursor_pointer()
                .flex()
                .items_center()
                .gap_1p5()
                .border_b_2()
                .border_color(if is_active {
                    pal.primary
                } else {
                    gpui::transparent_black()
                })
                .text_sm()
                .font_weight(if is_active {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::MEDIUM
                })
                .text_color(if is_active {
                    pal.on_surface
                } else {
                    pal.on_surface_variant
                })
                .hover(move |s| s.text_color(pal.on_surface))
                .on_click(move |_, _, cx| {
                    store_t.update(cx, |s, cx| {
                        s.project_detail_tab = tab;
                        if tab == ProjectDetailTab::Workflows {
                            s.refresh_workflows(cx);
                        }
                        cx.notify();
                    });
                })
                .child(Icon::new(icon).xsmall().text_color(if is_active {
                    pal.text_accent
                } else {
                    pal.on_surface_variant
                }))
                .child(label)
                .when_some(badge, |d, count| {
                    d.child(numeric_badge(count.to_string(), cx))
                })
        };

        let tab_bar = div()
            .w_full()
            .flex_shrink_0()
            .px(DesignTokens::PAGE_PADDING)
            .pt(DesignTokens::GAP_MD)
            .child(
                div()
                    .w_full()
                    .max_w(DesignTokens::PAGE_MAX_WIDTH)
                    .mx_auto()
                    .border_b_1()
                    .border_color(pal.outline_variant)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_5()
                            .child(make_tab(
                                "proj-tab-commands",
                                "Commands",
                                IconName::SquareTerminal,
                                Some(total_cmds),
                                ProjectDetailTab::Commands,
                                cx,
                            ))
                            .child(make_tab(
                                "proj-tab-workflows",
                                "Workflows",
                                IconName::ListChecks,
                                None,
                                ProjectDetailTab::Workflows,
                                cx,
                            ))
                            .child(make_tab(
                                "proj-tab-env",
                                "Env",
                                IconName::FileText,
                                None,
                                ProjectDetailTab::EnvFiles,
                                cx,
                            )),
                    )
                    .when(active_tab == ProjectDetailTab::EnvFiles, |d| {
                        d.child(
                            div()
                                .pb_2p5()
                                .text_xs()
                                .text_color(pal.on_surface_variant)
                                .child(format!(
                                    "{} environment {} detected",
                                    env_count,
                                    if env_count == 1 { "file" } else { "files" }
                                )),
                        )
                    }),
            );

        if active_tab == ProjectDetailTab::Workflows {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(tab_bar)
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .child(self.workflows_page.clone()),
                )
                .into_any_element();
        }

        div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(tab_bar)
            .child(
                div()
                    .id("project-detail-scroll")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scrollbar()
                    .p(DesignTokens::PAGE_PADDING)
                    .child(
                        page_container().child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(DesignTokens::GAP_MD)
                                // Active tab content
                        .when(active_tab == ProjectDetailTab::Commands, |el| {
                            el.child(section_header(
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
                                el.child(grouped_list_card(cx).children(
                                    cmds.into_iter().enumerate().map(|(idx, cmd)| {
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
                                    }),
                                ))
                            })
                        })
                        .when(active_tab == ProjectDetailTab::EnvFiles, |el| {
                            el.child(self.env_manager.clone())
                        })
                        .when(active_tab == ProjectDetailTab::Yaml, |el| {
                            el.child(self.yaml_editor.clone())
                        }),
                ),
            ),
            )
            .into_any_element()
    }
}
