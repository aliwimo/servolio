use crate::app::{AppRoute, AppStore};
use crate::entities::ProjectDetailTab;
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{
    AppInput, command_row, empty_state, grouped_list_card, numeric_badge, page_container,
    section_header,
};
use crate::widgets::env_manager::EnvManagerView;
use crate::widgets::yaml_editor_view::YamlEditorView;
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, Sizable};

/// Project Detail Page with `Commands`, `.env Files`, and `YAML` tabs.
pub struct ProjectDetailPage {
    store: Entity<AppStore>,
    search_input: Entity<InputState>,
    env_manager: Entity<EnvManagerView>,
    yaml_editor: Entity<YamlEditorView>,
}

impl ProjectDetailPage {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter commands..."));
        let env_manager = cx.new(|cx| EnvManagerView::new(store.clone(), window, cx));
        let yaml_editor = cx.new(|cx| YamlEditorView::new(store.clone(), window, cx));
        Self {
            store,
            search_input,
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

        let store_tab_cmds = self.store.clone();
        let store_tab_env = self.store.clone();
        let store_tab_yaml = self.store.clone();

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
                        // Tab bar: Commands | .env Files
                        .child(
                            div()
                                .w_full()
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
                                        .child(
                                            div()
                                                .id("proj-tab-commands")
                                                .pb_2p5()
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .gap_1p5()
                                                .border_b_2()
                                                .border_color(
                                                    if active_tab == ProjectDetailTab::Commands {
                                                        pal.primary
                                                    } else {
                                                        gpui::transparent_black()
                                                    },
                                                )
                                                .text_sm()
                                                .font_weight(
                                                    if active_tab == ProjectDetailTab::Commands {
                                                        gpui::FontWeight::SEMIBOLD
                                                    } else {
                                                        gpui::FontWeight::MEDIUM
                                                    },
                                                )
                                                .text_color(
                                                    if active_tab == ProjectDetailTab::Commands {
                                                        pal.on_surface
                                                    } else {
                                                        pal.on_surface_variant
                                                    },
                                                )
                                                .on_click(move |_, _, cx| {
                                                    store_tab_cmds.update(cx, |s, cx| {
                                                        s.project_detail_tab =
                                                            ProjectDetailTab::Commands;
                                                        cx.notify();
                                                    });
                                                })
                                                .child(
                                                    Icon::new(IconName::SquareTerminal)
                                                        .xsmall()
                                                        .text_color(
                                                            if active_tab
                                                                == ProjectDetailTab::Commands
                                                            {
                                                                pal.text_accent
                                                            } else {
                                                                pal.on_surface_variant
                                                            },
                                                        ),
                                                )
                                                .child("Commands")
                                                .child(numeric_badge(total_cmds.to_string(), cx)),
                                        )
                                        .child(
                                            div()
                                                .id("proj-tab-env")
                                                .pb_2p5()
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .gap_1p5()
                                                .border_b_2()
                                                .border_color(
                                                    if active_tab == ProjectDetailTab::EnvFiles {
                                                        pal.primary
                                                    } else {
                                                        gpui::transparent_black()
                                                    },
                                                )
                                                .text_sm()
                                                .font_weight(
                                                    if active_tab == ProjectDetailTab::EnvFiles {
                                                        gpui::FontWeight::SEMIBOLD
                                                    } else {
                                                        gpui::FontWeight::MEDIUM
                                                    },
                                                )
                                                .text_color(
                                                    if active_tab == ProjectDetailTab::EnvFiles {
                                                        pal.on_surface
                                                    } else {
                                                        pal.on_surface_variant
                                                    },
                                                )
                                                .on_click(move |_, _, cx| {
                                                    store_tab_env.update(cx, |s, cx| {
                                                        s.project_detail_tab =
                                                            ProjectDetailTab::EnvFiles;
                                                        cx.notify();
                                                    });
                                                })
                                                .child(
                                                    Icon::new(IconName::FileText)
                                                        .xsmall()
                                                        .text_color(
                                                            if active_tab
                                                                == ProjectDetailTab::EnvFiles
                                                            {
                                                                pal.text_accent
                                                            } else {
                                                                pal.on_surface_variant
                                                            },
                                                        ),
                                                )
                                                .child(".env Files")
                                                .when(env_count > 0, |d| {
                                                    d.child(numeric_badge(env_count.to_string(), cx))
                                                }),
                                        )
                                        .child(
                                            div()
                                                .id("proj-tab-yaml")
                                                .pb_2p5()
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .gap_1p5()
                                                .border_b_2()
                                                .border_color(
                                                    if active_tab == ProjectDetailTab::Yaml {
                                                        pal.primary
                                                    } else {
                                                        gpui::transparent_black()
                                                    },
                                                )
                                                .text_sm()
                                                .font_weight(
                                                    if active_tab == ProjectDetailTab::Yaml {
                                                        gpui::FontWeight::SEMIBOLD
                                                    } else {
                                                        gpui::FontWeight::MEDIUM
                                                    },
                                                )
                                                .text_color(
                                                    if active_tab == ProjectDetailTab::Yaml {
                                                        pal.on_surface
                                                    } else {
                                                        pal.on_surface_variant
                                                    },
                                                )
                                                .on_click(move |_, _, cx| {
                                                    store_tab_yaml.update(cx, |s, cx| {
                                                        s.project_detail_tab =
                                                            ProjectDetailTab::Yaml;
                                                        cx.notify();
                                                    });
                                                })
                                                .child(
                                                    Icon::new(IconName::FileCode)
                                                        .xsmall()
                                                        .text_color(
                                                            if active_tab == ProjectDetailTab::Yaml
                                                            {
                                                                pal.text_accent
                                                            } else {
                                                                pal.on_surface_variant
                                                            },
                                                        ),
                                                )
                                                .child("YAML"),
                                        ),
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
                        )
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
            )
            .into_any_element()
    }
}
