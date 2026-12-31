use crate::app::{AppRoute, AppStore};
use crate::entities::CommandScope;
use crate::shared::theme::DesignTokens;
use crate::ui::{AppInput, AppButton, 
    command_row, empty_state, mono_text, page_container, section_header, stack_badge, surface_card,
};
use crate::widgets::command_dialog::open_command_dialog;
use crate::widgets::project_dialog::open_project_dialog;
use crate::widgets::yaml_editor_dialog::open_yaml_editor_dialog;
use gpui::{
    AppContext, Context, Entity, Hsla, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, Window, div, prelude::FluentBuilder as _, rgb,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};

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
                    "Select a project from the Projects view.",
                    IconName::Folder,
                    cx,
                ))
                .into_any_element();
        };

        let machine = state
            .machines
            .iter()
            .find(|m| m.id == app.machine_id)
            .cloned();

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

        let accent: Hsla = rgb(app.color().hex).into();
        let icon = app.icon();

        let store_back = self.store.clone();
        let store_add = self.store.clone();
        let store_yaml_btn = self.store.clone();
        let store_menu_edit = self.store.clone();
        let store_menu_del = self.store.clone();

        let app_add = app.clone();
        let app_yaml_btn = app.clone();
        let app_menu_edit = app.clone();
        let aid_menu_del = app.id.clone();
        let machine_yaml = machine.clone();

        div()
            .id("project-detail-scroll")
            .size_full()
            .overflow_y_scrollbar()
            .p(DesignTokens::PAGE_PADDING)
            .child(
                page_container()
                    // Project identity & context header card
                    .child(
                        surface_card(cx)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(DesignTokens::GAP_LG)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .items_center()
                                    .gap(DesignTokens::GAP_MD)
                                    .child(
                                        AppButton::new("proj-back")
                                            .ghost()
                                            .small()
                                            .icon(IconName::ArrowLeft)
                                            .tooltip("Back to projects")
                                            .on_click(move |_, _, cx| {
                                                store_back.update(cx, |s, cx| {
                                                    s.navigate(AppRoute::Projects, cx);
                                                });
                                            }),
                                    )
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .size(DesignTokens::AVATAR_SIZE)
                                            .rounded(DesignTokens::RADIUS_MD)
                                            .bg(accent.opacity(0.14))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(Icon::new(icon).small().text_color(accent)),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .gap_0p5()
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(DesignTokens::GAP_SM)
                                                    .child(
                                                        div()
                                                            .text_base()
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(cx.theme().foreground)
                                                            .truncate()
                                                            .child(app.name.clone()),
                                                    )
                                                    .child(stack_badge(app.project_type, cx)),
                                            )
                                            .child(
                                                mono_text(app.display_path(), cx)
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .truncate(),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .when_some(machine_yaml, |el, m| {
                                        el.child(
                                            AppButton::new("proj-yaml-btn")
                                                .outline()
                                                .small()
                                                .icon(IconName::FileText)
                                                .label("YAML")
                                                .tooltip("Edit project YAML commands")
                                                .on_click(move |_, window, cx| {
                                                    open_yaml_editor_dialog(
                                                        store_yaml_btn.clone(),
                                                        m.clone(),
                                                        app_yaml_btn.clone(),
                                                        window,
                                                        cx,
                                                    );
                                                }),
                                        )
                                    })
                                    .child(
                                        AppButton::new("proj-more-menu")
                                            .ghost()
                                            .icon_only()
                                            .icon(IconName::Ellipsis)
                                            .tooltip("More project actions")
                                            .into_inner()
                                            .dropdown_menu(move |menu, _, _| {
                                                let s_edit = store_menu_edit.clone();
                                                let s_del = store_menu_del.clone();
                                                let a_edit = app_menu_edit.clone();
                                                let aid_del = aid_menu_del.clone();

                                                menu.item(
                                                    PopupMenuItem::new("Customize appearance")
                                                        .icon(IconName::Palette)
                                                        .on_click(move |_, window, cx| {
                                                            open_project_dialog(
                                                                s_edit.clone(),
                                                                Some(a_edit.clone()),
                                                                window,
                                                                cx,
                                                            );
                                                        }),
                                                )
                                                .separator()
                                                .item(
                                                    PopupMenuItem::new("Remove project")
                                                        .icon(IconName::Trash)
                                                        .on_click(move |_, window, cx| {
                                                            AppStore::request_delete_application(
                                                                s_del.clone(),
                                                                aid_del.clone(),
                                                                window,
                                                                cx,
                                                            );
                                                        }),
                                                )
                                            }),
                                    ),
                            ),
                    )
                    // Project commands list
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(DesignTokens::GAP_SM)
                            .child(section_header(
                                "PROJECT COMMANDS",
                                Some(cmds.len()),
                                Some(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(DesignTokens::GAP_SM)
                                        .child(
                                            div()
                                                .w(DesignTokens::SIDEBAR_WIDTH)
                                                .child(AppInput::new(&self.search_input)),
                                        )
                                        .child(
                                            AppButton::new("proj-add-cmd")
                                                .primary()
                                                .small()
                                                .icon(IconName::Plus)
                                                .label("Add Command")
                                                .tooltip("Add a new command to this project")
                                                .on_click(move |_, window, cx| {
                                                    open_command_dialog(
                                                        store_add.clone(),
                                                        None,
                                                        CommandScope::Project,
                                                        Some(app_add.machine_id.clone()),
                                                        Some(app_add.id.clone()),
                                                        Some(app_add.path.clone()),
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
                                    "No commands in this project",
                                    "Add a command or edit .servolio/commands.yaml using the YAML button above.",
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
                                    "pcmd",
                                    idx,
                                    cmd,
                                    latest_exec,
                                    true,
                                    false,
                                    self.store.clone(),
                                    cx,
                                )
                            })),
                    ),
            )
            .into_any_element()
    }
}
