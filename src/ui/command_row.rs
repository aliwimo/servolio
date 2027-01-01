use crate::app::AppStore;
use crate::entities::{CommandItem, Execution, ExecutionStatus};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{AppButton, execution_status_badge, mono_text, scope_badge, subtle_pill};
use crate::widgets::command_dialog::open_command_dialog;
use gpui::{
    App, ClipboardItem, Entity, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::ActiveTheme;
use gpui_kit::component::{Icon, Sizable};

/// Global command row element inside a unified `grouped_list_card`
/// (`CommandsPage`, `ProjectDetailPage`, and Overview Quick-Run).
/// Includes the inline expandable per-command Terminal drawer when an execution exists.
#[allow(clippy::too_many_arguments)]
pub fn command_row(
    id_prefix: &'static str,
    idx: usize,
    cmd: CommandItem,
    latest_exec: Option<Execution>,
    editable: bool,
    show_scope: bool,
    context_label: Option<String>,
    open_in_terminal: bool,
    store: Entity<AppStore>,
    cx: &App,
) -> impl IntoElement {
    let pal = studio_palette(cx);
    let is_running = latest_exec
        .as_ref()
        .map(|e| e.status.is_running())
        .unwrap_or(false);
    let has_exec = latest_exec.is_some();
    let is_pinned = store.read(cx).is_command_pinned(&cmd.id);
    let is_term_expanded = has_exec && store.read(cx).is_inline_terminal_expanded(&cmd.id);

    let cmd_run = cmd.clone();
    let cmd_edit = cmd.clone();
    let cmd_copy = cmd.command.clone();
    let cmd_id_del = cmd.id.clone();
    let cmd_id_pin = cmd.id.clone();
    let cmd_id_toggle = cmd.id.clone();
    let cmd_id_hide = cmd.id.clone();

    let store_run = store.clone();
    let store_stop = store.clone();
    let store_edit = store.clone();
    let store_pin = store.clone();
    let store_del = store.clone();
    let store_toggle = store.clone();
    let store_hide = store.clone();
    let store_clear = store;

    div()
        .w_full()
        .when(idx > 0, |d| d.border_t_1().border_color(pal.outline_variant))
        .flex()
        .flex_col()
        // Main row
        .child(
            div()
                .id(SharedString::from(format!("{}-row-{}", id_prefix, idx)))
                .w_full()
                .px_6()
                .py_4()
                .when(!is_term_expanded, |d| {
                    d.hover(move |s| s.bg(pal.card_hover))
                })
                .flex()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .items_center()
                                .flex_wrap()
                                .gap_2()
                                .child(
                                    div()
                                        .text_size(px(15.0))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(pal.on_surface)
                                        .child(cmd.name.clone()),
                                )
                                .when(show_scope, |el| el.child(scope_badge(cmd.scope, cx)))
                                .when_some(context_label, |el, label| {
                                    el.child(subtle_pill(label, cx))
                                })
                                .children(cmd.tags.iter().take(3).map(|t| subtle_pill(t.clone(), cx)))
                                .when_some(cmd.description.clone(), |el, desc| {
                                    el.child(
                                        div()
                                            .min_w_0()
                                            .text_xs()
                                            .text_color(pal.on_surface_variant)
                                            .truncate()
                                            .child(desc),
                                    )
                                })
                                .when_some(latest_exec.as_ref(), |el, ex| {
                                    if ex.status.is_running() {
                                        let pid_str = ex
                                            .pid
                                            .map(|p| format!("PID {} · ", p))
                                            .unwrap_or_default();
                                        el.child(execution_status_badge(
                                            ExecutionStatus::Running,
                                            cx,
                                        ))
                                        .child(
                                            mono_text(
                                                format!("{}{}", pid_str, ex.elapsed_mm_ss()),
                                                cx,
                                            )
                                            .text_xs()
                                            .text_color(pal.on_surface_variant),
                                        )
                                    } else {
                                        let code = ex.exit_code.unwrap_or(0);
                                        let pill_bg = if code == 0 {
                                            pal.tag_bg
                                        } else {
                                            pal.error_container
                                        };
                                        let pill_fg = if code == 0 {
                                            pal.on_surface_variant
                                        } else {
                                            pal.on_error_container
                                        };
                                        el.child(
                                            div()
                                                .px_2p5()
                                                .py(px(2.0))
                                                .rounded(DesignTokens::RADIUS_PILL)
                                                .bg(pill_bg)
                                                .text_xs()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(pill_fg)
                                                .child(format!(
                                                    "Exit {} · {}",
                                                    code,
                                                    ex.finished_ago_label()
                                                )),
                                        )
                                    }
                                }),
                        )
                        .child(
                            mono_text(cmd.command.clone(), cx)
                                .text_xs()
                                .text_color(pal.on_surface_variant)
                                .truncate(),
                        ),
                )
                // Action footer
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        // Inline Terminal toggle button when command has run
                        .when(has_exec, |el| {
                            let toggle_bg = if is_term_expanded {
                                pal.tag_bg
                            } else {
                                pal.card
                            };
                            let toggle_hover_bg = if is_term_expanded {
                                pal.surface_highest
                            } else {
                                pal.card_hover
                            };
                            let toggle_fg = if is_term_expanded {
                                pal.on_surface
                            } else {
                                pal.on_surface_variant
                            };
                            let chevron = if is_term_expanded {
                                IconName::ChevronUp
                            } else {
                                IconName::ChevronDown
                            };
                            let term_icon_color = if is_term_expanded {
                                pal.text_accent
                            } else {
                                pal.on_surface_variant
                            };
                            el.child(
                                div()
                                    .id(SharedString::from(format!(
                                        "{}-term-toggle-{}",
                                        id_prefix, idx
                                    )))
                                    .px_2p5()
                                    .py(px(5.0))
                                    .rounded(DesignTokens::RADIUS_MD)
                                    .bg(toggle_bg)
                                    .border_1()
                                    .border_color(pal.outline_variant)
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(toggle_hover_bg).text_color(pal.on_surface))
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .on_click(move |_, _, cx| {
                                        store_toggle.update(cx, |s, cx| {
                                            s.toggle_inline_terminal(&cmd_id_toggle, cx);
                                        });
                                    })
                                    .child(
                                        Icon::new(IconName::SquareTerminal)
                                            .xsmall()
                                            .text_color(term_icon_color),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .text_color(toggle_fg)
                                            .child("Terminal"),
                                    )
                                    .child(
                                        Icon::new(chevron)
                                            .xsmall()
                                            .text_color(pal.on_surface_variant),
                                    ),
                            )
                        })
                        // Primary Run button (emerald teal) or Stop button (error container)
                        .when(!is_running, |el| {
                            el.child(
                                AppButton::new(SharedString::from(format!(
                                    "{}-run-{}",
                                    id_prefix, idx
                                )))
                                .primary()
                                .sm()
                                .icon(IconName::Play)
                                .label("Run")
                                .tooltip("Run command")
                                .on_click(move |_, window, cx| {
                                    let cmd = cmd_run.clone();
                                    store_run.update(cx, |s, cx| {
                                        s.run_command_item(
                                            &cmd,
                                            open_in_terminal,
                                            window,
                                            cx,
                                        );
                                    });
                                }),
                            )
                        })
                        .when(is_running, |el| {
                            let ex_id_stop = latest_exec.as_ref().unwrap().id.clone();
                            el.child(
                                div()
                                    .id(SharedString::from(format!("{}-stop-{}", id_prefix, idx)))
                                    .px_3()
                                    .py(px(5.0))
                                    .rounded(DesignTokens::RADIUS_MD)
                                    .bg(pal.error_container)
                                    .text_color(pal.on_error_container)
                                    .cursor_pointer()
                                    .hover(move |s| {
                                        s.bg(pal.error).text_color(pal.on_error)
                                    })
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .on_click(move |_, _, cx| {
                                        store_stop.update(cx, |s, cx| {
                                            s.stop_execution(&ex_id_stop, cx);
                                        });
                                    })
                                    .child(Icon::new(IconName::Square).xsmall())
                                    .child("Stop"),
                            )
                        })
                        .child(
                            AppButton::new(SharedString::from(format!(
                                "{}-copy-{}",
                                id_prefix, idx
                            )))
                            .ghost()
                            .icon_only_sm()
                            .icon(IconName::Copy)
                            .tooltip("Copy command")
                            .on_click(move |_, window, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(cmd_copy.clone()));
                                AppStore::toast_success("Command copied", window, cx);
                            }),
                        )
                        .when(editable, |el| {
                            el.child(
                                AppButton::new(SharedString::from(format!(
                                    "{}-more-{}",
                                    id_prefix, idx
                                )))
                                .outline()
                                .icon_only_sm()
                                .icon(IconName::EllipsisVertical)
                                .tooltip("More actions")
                                .into_inner()
                                .dropdown_menu(move |menu, _, _| {
                                    let cmd_edit_m = cmd_edit.clone();
                                    let store_edit_m = store_edit.clone();
                                    let store_pin_m = store_pin.clone();
                                    let cmd_id_pin_m = cmd_id_pin.clone();
                                    let store_del_m = store_del.clone();
                                    let cmd_id_del_m = cmd_id_del.clone();

                                    let mut menu = menu.item(
                                        PopupMenuItem::new("Edit")
                                            .icon(IconName::Pencil)
                                            .on_click(move |_, window, cx| {
                                                open_command_dialog(
                                                    store_edit_m.clone(),
                                                    Some(cmd_edit_m.clone()),
                                                    cmd_edit_m.scope,
                                                    cmd_edit_m.machine_id.clone(),
                                                    cmd_edit_m.application_id.clone(),
                                                    cmd_edit_m.working_dir.clone(),
                                                    window,
                                                    cx,
                                                );
                                            }),
                                    );
                                    menu = menu.item(
                                        PopupMenuItem::new(if is_pinned {
                                            "Unpin from Overview"
                                        } else {
                                            "Pin to Overview"
                                        })
                                        .icon(if is_pinned {
                                            IconName::PinOff
                                        } else {
                                            IconName::Pin
                                        })
                                        .on_click(move |_, _, cx| {
                                            store_pin_m.update(cx, |s, cx| {
                                                s.toggle_pinned_command(&cmd_id_pin_m, cx);
                                            });
                                        }),
                                    );
                                    if !is_running {
                                        menu = menu
                                            .separator()
                                            .item(
                                                PopupMenuItem::new("Delete")
                                                    .icon(IconName::Trash)
                                                    .danger()
                                                    .on_click(move |_, window, cx| {
                                                        AppStore::request_delete_command(
                                                            store_del_m.clone(),
                                                            cmd_id_del_m.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    }),
                                            );
                                    }
                                    menu
                                }),
                            )
                        }),
                ),
        )
        // Inline Terminal Drawer (`servolio_minima_web_inline_terminals`)
        .when(is_term_expanded, |el| {
            el.when_some(latest_exec, |el, exec| {
                let exec_id_clear = exec.id.clone();
                let copy_out = exec.combined_output();
                let dot_color = if exec.status.is_running() {
                    pal.success
                } else if exec.exit_code == Some(0) {
                    pal.outline
                } else {
                    pal.error
                };
                let shell_meta = if exec.status.is_running() {
                    format!("zsh · {}", exec.working_dir)
                } else {
                    let dur_str = exec
                        .duration_ms
                        .map(|ms| format!(" · {:.1}s", ms as f64 / 1000.0))
                        .unwrap_or_default();
                    format!(
                        "zsh · exit {}{}",
                        exec.exit_code.unwrap_or(0),
                        dur_str
                    )
                };

                let inline_term_bg = if pal.is_dark {
                    pal.surface_lowest
                } else {
                    pal.surface
                };

                el.child(
                    div()
                        .mx_6()
                        .mb_4()
                        .rounded(DesignTokens::RADIUS_MD)
                        .border_1()
                        .border_color(pal.outline_variant)
                        .bg(inline_term_bg)
                        .overflow_hidden()
                        .flex()
                        .flex_col()
                        // Inline terminal header bar
                        .child(
                            div()
                                .px_4()
                                .py_1p5()
                                .bg(pal.surface_low)
                                .border_b_1()
                                .border_color(pal.outline_variant)
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .child(
                                    div()
                                        .min_w_0()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(div().size(px(8.0)).rounded_full().bg(dot_color))
                                        .child(
                                            mono_text(shell_meta, cx)
                                                .text_xs()
                                                .text_color(pal.on_surface_variant)
                                                .truncate(),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .child(
                                            div()
                                                .id(SharedString::from(format!(
                                                    "{}-iterm-clear-{}",
                                                    id_prefix, idx
                                                )))
                                                .px_2()
                                                .py(px(2.0))
                                                .rounded(DesignTokens::RADIUS_SM)
                                                .cursor_pointer()
                                                .hover(move |s| {
                                                    s.bg(pal.card_hover).text_color(pal.on_surface)
                                                })
                                                .text_xs()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(pal.on_surface_variant)
                                                .on_click(move |_, _, cx| {
                                                    store_clear.update(cx, |s, cx| {
                                                        s.clear_execution_output(
                                                            &exec_id_clear,
                                                            cx,
                                                        );
                                                    });
                                                })
                                                .child("Clear"),
                                        )
                                        .child(
                                            div()
                                                .id(SharedString::from(format!(
                                                    "{}-iterm-copy-{}",
                                                    id_prefix, idx
                                                )))
                                                .px_2()
                                                .py(px(2.0))
                                                .rounded(DesignTokens::RADIUS_SM)
                                                .cursor_pointer()
                                                .hover(move |s| {
                                                    s.bg(pal.card_hover).text_color(pal.on_surface)
                                                })
                                                .text_xs()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(pal.on_surface_variant)
                                                .on_click(move |_, window, cx| {
                                                    cx.write_to_clipboard(
                                                        ClipboardItem::new_string(
                                                            copy_out.clone(),
                                                        ),
                                                    );
                                                    AppStore::toast_success(
                                                        "Output copied",
                                                        window,
                                                        cx,
                                                    );
                                                })
                                                .child("Copy"),
                                        )
                                        .child(
                                            div()
                                                .id(SharedString::from(format!(
                                                    "{}-iterm-hide-{}",
                                                    id_prefix, idx
                                                )))
                                                .px_2()
                                                .py(px(2.0))
                                                .rounded(DesignTokens::RADIUS_SM)
                                                .cursor_pointer()
                                                .hover(move |s| {
                                                    s.bg(pal.card_hover).text_color(pal.on_surface)
                                                })
                                                .text_xs()
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(pal.on_surface_variant)
                                                .on_click(move |_, _, cx| {
                                                    store_hide.update(cx, |s, cx| {
                                                        s.toggle_inline_terminal(
                                                            &cmd_id_hide,
                                                            cx,
                                                        );
                                                    });
                                                })
                                                .child("Hide"),
                                        ),
                                ),
                        )
                        // Inline terminal output body
                        .child(
                            div()
                                .id(SharedString::from(format!("{}-iterm-body-{}", id_prefix, idx)))
                                .max_h(px(220.0))
                                .p_4()
                                .overflow_y_scrollbar()
                                .font_family(cx.theme().mono_font_family.clone())
                                .text_xs()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .child(
                                            div()
                                                .text_color(pal.text_accent)
                                                .child("$"),
                                        )
                                        .child(
                                            div()
                                                .text_color(pal.on_surface_variant)
                                                .child(exec.command_text.clone()),
                                        ),
                                )
                                .when(exec.lines.is_empty() && exec.status.is_running(), |d| {
                                    d.child(
                                        div()
                                            .text_color(pal.on_surface_variant)
                                            .child("Running... waiting for output"),
                                    )
                                })
                                .children(exec.lines.iter().map(|line| {
                                    div()
                                        .text_color(if line.is_stderr {
                                            pal.error
                                        } else {
                                            pal.on_surface
                                        })
                                        .child(line.text.clone())
                                })),
                        ),
                )
            })
        })
}
