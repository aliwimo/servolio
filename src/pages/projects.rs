use crate::app::AppStore;
use crate::entities::{Application, COLOR_PRESETS, PROJECT_ICONS};
use crate::features::project_ops::inspect_project_path;
use crate::shared::theme::DesignTokens;
use crate::ui::{AppInput, AppButton, empty_state, page_container, project_card, section_header, surface_card};
use crate::widgets::project_dialog::open_discover_dialog;
use chrono::Utc;
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    PathPromptOptions, Render, Styled, Window, div, prelude::FluentBuilder as _,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::Sizable;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::ActiveTheme;

pub struct ProjectsPage {
    store: Entity<AppStore>,
    path_input: Entity<InputState>,
    search_input: Entity<InputState>,
}

impl ProjectsPage {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let path_input = cx.new(|cx| InputState::new(window, cx).placeholder("/path/to/project"));
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Filter projects..."));
        Self {
            store,
            path_input,
            search_input,
        }
    }

    fn add_path(&mut self, raw_path: String, window: &mut Window, cx: &mut Context<Self>) {
        let trimmed = raw_path.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let machine = self.store.read(cx).selected_machine().cloned();
        let Some(m) = machine else {
            return;
        };

        match inspect_project_path(&m, &trimmed) {
            Ok(info) => {
                let count = self.store.read(cx).applications.len();
                let app = Application {
                    id: uuid::Uuid::new_v4().to_string(),
                    machine_id: m.id,
                    name: info.name,
                    path: info.path,
                    project_type: info.project_type,
                    color_index: (count * 3 + 3) % COLOR_PRESETS.len(),
                    icon_index: (count + 10) % PROJECT_ICONS.len(),
                    created_at: Utc::now().to_rfc3339(),
                };
                self.path_input.update(cx, |s, cx| {
                    s.set_value(String::new(), window, cx);
                });
                self.store.update(cx, |s, cx| {
                    s.save_application(app, window, cx);
                });
            }
            Err(e) => AppStore::toast_error(e, window, cx),
        }
    }
}

impl Render for ProjectsPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.search_input.read(cx).value().trim().to_lowercase();
        let state = self.store.read(cx);
        let machine_id = state.selected_machine_id.clone();
        let is_local = state
            .selected_machine()
            .map(|m| m.is_local())
            .unwrap_or(true);

        let apps: Vec<_> = state
            .applications
            .iter()
            .filter(|a| a.machine_id == machine_id)
            .filter(|a| {
                query.is_empty()
                    || a.name.to_lowercase().contains(&query)
                    || a.path.to_lowercase().contains(&query)
            })
            .cloned()
            .collect();

        let store_disc = self.store.clone();

        div()
            .id("projects-page-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(DesignTokens::PAGE_PADDING)
            .child(
                page_container()
                    // Compact Add Project toolbar card
                    .child(
                        surface_card(cx)
                            .flex()
                            .flex_col()
                            .gap_2p5()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(DesignTokens::GAP_MD)
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_0p5()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(cx.theme().foreground)
                                                    .child("Add Project"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child("Select a folder or paste a path — Servolio auto-detects stack and YAML commands."),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .child(
                                                AppButton::new("discover-projects-btn")
                                                    .outline()
                                                    .small()
                                                    .icon(IconName::Search)
                                                    .label("Discover")
                                                    .tooltip("Scan a directory to discover projects")
                                                    .on_click(move |_, window, cx| {
                                                        open_discover_dialog(
                                                            store_disc.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    }),
                                            )
                                            .when(is_local, |el| {
                                                el.child(
                                                    AppButton::new("select-folder-btn")
                                                        .primary()
                                                        .small()
                                                        .icon(IconName::Folder)
                                                        .label("Select Folder")
                                                        .tooltip("Select a local folder to add as a project")
                                                        .on_click(cx.listener(
                                                            |_this, _, window, cx| {
                                                                let receiver = cx.prompt_for_paths(
                                                                    PathPromptOptions {
                                                                        files: false,
                                                                        directories: true,
                                                                        multiple: false,
                                                                        prompt: Some(
                                                                            "Select Project Folder"
                                                                                .into(),
                                                                        ),
                                                                    },
                                                                );
                                                                window
                                                                    .spawn(cx, {
                                                                        let entity =
                                                                            cx.entity().clone();
                                                                        async move |cx| {
                                                                            if let Ok(Ok(Some(
                                                                                paths,
                                                                            ))) = receiver.await
                                                                            {
                                                                                if let Some(p) =
                                                                                    paths
                                                                                        .into_iter()
                                                                                        .next()
                                                                                {
                                                                                    let path_str = p
                                                                                        .to_string_lossy()
                                                                                        .to_string();
                                                                                    let _ = cx.update(
                                                                                        |window,
                                                                                         cx| {
                                                                                            entity.update(
                                                                                                cx,
                                                                                                |page,
                                                                                                 cx| {
                                                                                                    page.add_path(
                                                                                                        path_str,
                                                                                                        window,
                                                                                                        cx,
                                                                                                    );
                                                                                                },
                                                                                            );
                                                                                        },
                                                                                    );
                                                                                }
                                                                            }
                                                                        }
                                                                    })
                                                                    .detach();
                                                            },
                                                        )),
                                                )
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(DesignTokens::GAP_SM)
                                    .on_key_down(cx.listener(
                                        |this, ev: &KeyDownEvent, window, cx| {
                                            if ev.keystroke.key == "enter"
                                                && !ev.keystroke.modifiers.modified()
                                            {
                                                let val =
                                                    this.path_input.read(cx).value().to_string();
                                                this.add_path(val, window, cx);
                                            }
                                        },
                                    ))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .font_family(cx.theme().mono_font_family.clone())
                                            .child(AppInput::new(&self.path_input)),
                                    )
                                    .child(
                                        AppButton::new("add-path-btn")
                                            .outline()
                                            .small()
                                            .icon(IconName::Plus)
                                            .label("Add")
                                            .tooltip("Add project by path")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                let val =
                                                    this.path_input.read(cx).value().to_string();
                                                this.add_path(val, window, cx);
                                            })),
                                    ),
                            ),
                    )
                    // Projects grid
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(DesignTokens::GAP_SM)
                            .child(section_header(
                                "Projects",
                                Some(apps.len()),
                                Some(
                                    div()
                                        .w(DesignTokens::SIDEBAR_WIDTH)
                                        .child(AppInput::new(&self.search_input))
                                        .into_any_element(),
                                ),
                                cx,
                            ))
                            .when(apps.is_empty(), |el| {
                                el.child(empty_state(
                                    "No matching projects",
                                    "Select a folder or paste a project path above to get started.",
                                    IconName::Folder,
                                    cx,
                                ))
                            })
                            .when(!apps.is_empty(), |el| {
                                el.child(
                                    div()
                                        .w_full()
                                        .grid()
                                        .grid_cols(2)
                                        .gap(DesignTokens::GAP_MD)
                                        .children(apps.iter().enumerate().map(|(idx, app)| {
                                            let cmd_count =
                                                state.commands_for_project(&app.id).len();
                                            let is_running = state.is_application_running(&app.id);
                                            project_card(
                                                "project-card",
                                                idx,
                                                app,
                                                cmd_count,
                                                is_running,
                                                self.store.clone(),
                                                cx,
                                            )
                                        })),
                                )
                            }),
                    ),
            )
    }
}
