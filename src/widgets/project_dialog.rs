use crate::app::AppStore;
use crate::entities::{Application, COLOR_PRESETS, PROJECT_ICONS, ProjectType};
use crate::features::project_ops::{discover_applications, inspect_project_path};
use crate::shared::theme::DesignTokens;
use crate::ui::form_field;
use crate::ui::AppInput;
use crate::ui::AppButton;
use chrono::Utc;
use gpui::{
    App, AppContext, Entity, Focusable, InteractiveElement, ParentElement, PathPromptOptions,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px, rgb,
};
use gpui_kit::component::WindowExt;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::component::input::InputState;
use gpui_kit::component::theme::ActiveTheme;
use std::cell::Cell;
use std::rc::Rc;

pub fn open_project_dialog(
    store: Entity<AppStore>,
    editing: Option<Application>,
    window: &mut Window,
    cx: &mut App,
) {
    let is_edit = editing.is_some();
    let existing_id = editing.as_ref().map(|a| a.id.clone());
    let existing_created = editing.as_ref().map(|a| a.created_at.clone());
    let machine_id = editing
        .as_ref()
        .map(|a| a.machine_id.clone())
        .unwrap_or_else(|| store.read(cx).selected_machine_id.clone());

    let is_local_machine = store
        .read(cx)
        .machines
        .iter()
        .find(|m| m.id == machine_id)
        .map(|m| m.is_local())
        .unwrap_or(true);

    let name_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("My Application");
        if let Some(ref a) = editing {
            s.set_value(a.name.clone(), window, cx);
        }
        s
    });
    let path_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("~/Projects/my-app");
        if let Some(ref a) = editing {
            s.set_value(a.path.clone(), window, cx);
        }
        s
    });

    let type_state = cx.new(|_| {
        editing
            .as_ref()
            .map(|a| a.project_type)
            .unwrap_or(ProjectType::Generic)
    });
    let color_state = cx.new(|_| editing.as_ref().map(|a| a.color_index).unwrap_or(12));
    let icon_state = cx.new(|_| editing.as_ref().map(|a| a.icon_index).unwrap_or(0));

    let initial_focus = Rc::new(Cell::new(true));

    window.open_dialog(cx, move |dialog, window, cx| {
        if initial_focus.replace(false) {
            path_input.focus_handle(cx).focus(window, cx);
        }

        let cur_type = *type_state.read(cx);
        let cur_color = *color_state.read(cx);
        let cur_icon = *icon_state.read(cx);

        let store_inspect = store.clone();
        let store_save = store.clone();
        let name_in = name_input.clone();
        let path_in = path_input.clone();
        let type_st = type_state.clone();
        let color_st = color_state.clone();
        let icon_st = icon_state.clone();
        let machine_id_inspect = machine_id.clone();
        let machine_id_save = machine_id.clone();
        let existing_id = existing_id.clone();
        let existing_created = existing_created.clone();

        dialog
            .title(if is_edit { "Edit Project" } else { "Add Project" })
            .w(DesignTokens::DIALOG_WIDTH_MD)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(form_field(
                        "Project Directory",
                        div()
                            .flex()
                            .gap_2()
                            .child(div().flex_1().child(AppInput::new(&path_input)))
                            .when(is_local_machine, |el| {
                                let path_in = path_input.clone();
                                let name_in = name_input.clone();
                                let type_st = type_state.clone();
                                let store_pick = store.clone();
                                let mid = machine_id.clone();
                                el.child(
                                    AppButton::new("browse-dir")
                                        .label("Browse")
                                        .outline()
                                        .tooltip("Browse for project directory")
                                        .on_click(move |_, window, cx| {
                                            let receiver = cx.prompt_for_paths(PathPromptOptions {
                                                files: false,
                                                directories: true,
                                                multiple: false,
                                                prompt: Some("Select Project Folder".into()),
                                            });
                                            let path_in = path_in.clone();
                                            let name_in = name_in.clone();
                                            let type_st = type_st.clone();
                                            let store_pick = store_pick.clone();
                                            let mid = mid.clone();
                                            window
                                                .spawn(cx, async move |cx| {
                                                    if let Ok(Ok(Some(paths))) = receiver.await {
                                                        if let Some(p) = paths.into_iter().next() {
                                                            let path_str = p.to_string_lossy().to_string();
                                                            let _ = cx.update(|window, cx| {
                                                                path_in.update(cx, |s, cx| {
                                                                    s.set_value(path_str.clone(), window, cx);
                                                                });
                                                                if let Some(machine) = store_pick
                                                                    .read(cx)
                                                                    .machines
                                                                    .iter()
                                                                    .find(|m| m.id == mid)
                                                                    .cloned()
                                                                {
                                                                    if let Ok(info) = inspect_project_path(&machine, &path_str) {
                                                                        if name_in.read(cx).value().trim().is_empty() {
                                                                            name_in.update(cx, |s, cx| {
                                                                                s.set_value(info.name, window, cx);
                                                                            });
                                                                        }
                                                                        type_st.update(cx, |t, cx| {
                                                                            *t = info.project_type;
                                                                            cx.notify();
                                                                        });
                                                                    }
                                                                }
                                                            });
                                                        }
                                                    }
                                                })
                                                .detach();
                                        }),
                                )
                            })
                            .child({
                                let path_in = path_in.clone();
                                let name_in = name_in.clone();
                                let type_st = type_st.clone();
                                AppButton::new("inspect-path")
                                    .label("Detect")
                                    .outline()
                                    .tooltip("Auto-detect project type and commands")
                                    .on_click(move |_, window, cx| {
                                        let path_val = path_in.read(cx).value().trim().to_string();
                                        let machine = store_inspect
                                            .read(cx)
                                            .machines
                                            .iter()
                                            .find(|m| m.id == machine_id_inspect)
                                            .cloned();
                                        if let Some(m) = machine {
                                            match inspect_project_path(&m, &path_val) {
                                                Ok(info) => {
                                                    if name_in.read(cx).value().trim().is_empty() {
                                                        name_in.update(cx, |s, cx| {
                                                            s.set_value(info.name, window, cx);
                                                        });
                                                    }
                                                    type_st.update(cx, |t, cx| {
                                                        *t = info.project_type;
                                                        cx.notify();
                                                    });
                                                    AppStore::toast_success(
                                                        format!("Detected: {}", info.project_type.label()),
                                                        window,
                                                        cx,
                                                    );
                                                }
                                                Err(e) => AppStore::toast_error(e, window, cx),
                                            }
                                        }
                                    })
                            }),
                        cx,
                    ))
                    .child(form_field("Project Name", AppInput::new(&name_input), cx))
                    .child(form_field(
                        "Stack / Type",
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1p5()
                            .children(ProjectType::all().iter().map(|&pt| {
                                let st = type_state.clone();
                                let btn = AppButton::new(("pt", pt as usize))
                                    .label(pt.label())
                                    .xsmall()
                                    .tooltip(format!("Set project type to {}", pt.label()));
                                if cur_type == pt { btn.primary() } else { btn.outline() }
                                    .on_click(move |_, _, cx| {
                                        st.update(cx, |v, cx| {
                                            *v = pt;
                                            cx.notify();
                                        });
                                    })
                            })),
                        cx,
                    ))
                    .child(form_field(
                        "Color Preset (18)",
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1p5()
                            .children(COLOR_PRESETS.iter().enumerate().map(|(idx, preset)| {
                                let st = color_state.clone();
                                let is_sel = cur_color == idx;
                                div()
                                    .id(("color-preset", idx))
                                    .size(DesignTokens::CONTROL_HEIGHT_SM - px(4.0))
                                    .rounded_full()
                                    .bg(rgb(preset.hex))
                                    .cursor_pointer()
                                    .when(is_sel, |el| {
                                        el.border_2().border_color(cx.theme().foreground)
                                    })
                                    .on_click(move |_, _, cx| {
                                        st.update(cx, |c, cx| {
                                            *c = idx;
                                            cx.notify();
                                        });
                                    })
                            })),
                        cx,
                    ))
                    .child(form_field(
                        "Icon (32)",
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1()
                            .children(PROJECT_ICONS.iter().enumerate().map(|(idx, item)| {
                                let st = icon_state.clone();
                                let is_sel = cur_icon == idx;
                                div()
                                    .id(("icon-preset", idx))
                                    .size(DesignTokens::CONTROL_HEIGHT_SM + px(2.0))
                                    .rounded(DesignTokens::RADIUS_SM)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .bg(if is_sel {
                                        cx.theme().primary
                                    } else {
                                        cx.theme().secondary
                                    })
                                    .text_color(if is_sel {
                                        cx.theme().primary_foreground
                                    } else {
                                        cx.theme().foreground
                                    })
                                    .child(Icon::new(item.icon.clone()).xsmall())
                                    .on_click(move |_, _, cx| {
                                        st.update(cx, |i, cx| {
                                            *i = idx;
                                            cx.notify();
                                        });
                                    })
                            })),
                        cx,
                    )),
            )
            .footer(
                div()
                    .w_full()
                    .flex()
                    .justify_end()
                    .gap_2()
                            .child(
                                AppButton::new("cancel-proj")
                                    .label("Cancel")
                                    .small()
                                    .outline()
                                    .tooltip("Discard changes and close")
                                    .on_click(|_, window, cx| {
                                        window.close_dialog(cx);
                                    }),
                            )
                            .child(
                                AppButton::new("save-proj")
                                    .label("Save Project")
                                    .small()
                                    .primary()
                                    .tooltip("Save project")
                            .on_click(move |_, window, cx| {
                                let path = path_in.read(cx).value().trim().to_string();
                                let mut name = name_in.read(cx).value().trim().to_string();
                                if path.is_empty() {
                                    AppStore::toast_error("Project path is required", window, cx);
                                    return;
                                }
                                if name.is_empty() {
                                    name = std::path::Path::new(&path)
                                        .file_name()
                                        .map(|n| n.to_string_lossy().to_string())
                                        .unwrap_or_else(|| path.clone());
                                }
                                let app = Application {
                                    id: existing_id.clone().unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
                                    machine_id: machine_id_save.clone(),
                                    name,
                                    path,
                                    project_type: *type_st.read(cx),
                                    color_index: *color_st.read(cx),
                                    icon_index: *icon_st.read(cx),
                                    created_at: existing_created
                                        .clone()
                                        .unwrap_or_else(|| Utc::now().to_rfc3339()),
                                };
                                store_save.update(cx, |s, cx| {
                                    s.save_application(app, window, cx);
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}

/// Batch-discover projects in a parent directory and register them.
pub fn open_discover_dialog(
    store: Entity<AppStore>,
    window: &mut Window,
    cx: &mut App,
) {
    let dir_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder("~/Projects or ~/Codespace");
        if let Some(home) = dirs::home_dir() {
            s.set_value(home.to_string_lossy().to_string(), window, cx);
        }
        s
    });

    let initial_focus = Rc::new(Cell::new(true));

    window.open_dialog(cx, move |dialog, window, cx| {
        if initial_focus.replace(false) {
            dir_input.focus_handle(cx).focus(window, cx);
        }

        let store_scan = store.clone();
        let dir_in = dir_input.clone();

        dialog
            .title("Discover Projects in Directory")
            .w(DesignTokens::DIALOG_WIDTH_SM)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(form_field("Parent Directory to Scan", AppInput::new(&dir_input), cx))
                    .child(
                        div()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child("Scans immediate subdirectories for Laravel, Flutter, Rust, Docker, Next.js, and Node projects."),
                    ),
            )
            .footer(
                div()
                    .w_full()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        AppButton::new("cancel-disc")
                            .label("Cancel")
                            .small()
                            .outline()
                            .tooltip("Cancel discovery")
                            .on_click(|_, window, cx| {
                                window.close_dialog(cx);
                            }),
                    )
                    .child(
                        AppButton::new("run-disc")
                            .label("Scan & Import")
                            .small()
                            .primary()
                            .tooltip("Scan directory and import projects")
                            .on_click(move |_, window, cx| {
                                let parent = dir_in.read(cx).value().trim().to_string();
                                let machine = store_scan.read(cx).selected_machine().cloned();
                                let Some(m) = machine else { return; };

                                match discover_applications(&m, &parent) {
                                    Ok(found) => {
                                        let mut added = 0usize;
                                        store_scan.update(cx, |s, cx| {
                                            for (i, item) in found.into_iter().enumerate() {
                                                let already = s.applications.iter().any(|a| {
                                                    a.machine_id == m.id && a.path == item.path
                                                });
                                                if !already {
                                                    let app = Application {
                                                        id: uuid::Uuid::new_v4().to_string(),
                                                        machine_id: m.id.clone(),
                                                        name: item.name,
                                                        path: item.path,
                                                        project_type: item.project_type,
                                                        color_index: (i * 3 + 10) % COLOR_PRESETS.len(),
                                                        icon_index: i % PROJECT_ICONS.len(),
                                                        created_at: Utc::now().to_rfc3339(),
                                                    };
                                                    s.save_application(app, window, cx);
                                                    added += 1;
                                                }
                                            }
                                        });
                                        AppStore::toast_success(
                                            format!("Imported {} new project(s)", added),
                                            window,
                                            cx,
                                        );
                                        window.close_dialog(cx);
                                    }
                                    Err(e) => AppStore::toast_error(e, window, cx),
                                }
                            }),
                    ),
            )
    });
}
