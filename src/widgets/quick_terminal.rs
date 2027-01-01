use crate::app::AppStore;
use crate::app::shortcuts::format_shortcut_display;
use crate::entities::ShortcutAction;
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{AppButton, AppInput, execution_status_badge, mono_text};
use gpui::{
    AppContext, ClipboardItem, Context, Entity, Focusable, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Render, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::ActiveTheme;

/// Sticky Bottom Quick Command Bar (`bg-surface-container-low`, `px-32px`, `py-8px`):
/// - Pure-white rounded input container with emerald `$` prompt, dynamic target placeholder,
///   inline `⌘J` focus shortcut pill, and compact emerald teal return button
/// - Square outline terminal toggle button to expand/collapse live output drawer
pub struct QuickTerminal {
    store: Entity<AppStore>,
    input_state: Entity<InputState>,
    last_placeholder: String,
}

impl QuickTerminal {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial_placeholder = "Quick command on Local Machine...".to_string();
        let placeholder_clone = initial_placeholder.clone();
        let input_state = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder_clone));
        Self {
            store,
            input_state,
            last_placeholder: initial_placeholder,
        }
    }

    pub fn focus_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.input_state.focus_handle(cx).focus(window, cx);
    }

    fn run_current(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cmd = self.input_state.read(cx).value().trim().to_string();
        if cmd.is_empty() {
            return;
        }
        self.input_state.update(cx, |s, cx| {
            s.set_value(String::new(), window, cx);
        });
        self.store.update(cx, |s, cx| {
            s.run_quick_command(cmd, window, cx);
        });
    }
}

impl Render for QuickTerminal {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);
        let state = self.store.read(cx);
        let machine = state.selected_machine();
        let machine_name = machine
            .map(|m| m.name.clone())
            .unwrap_or_else(|| "Local Machine".to_string());
        let placeholder = if let Some(app) = state.selected_application() {
            format!("Quick command on {} · {}...", machine_name, app.name)
        } else {
            format!("Quick command on {}...", machine_name)
        };
        let shortcut_label =
            format_shortcut_display(&state.settings.shortcut_for(ShortcutAction::ToggleTerminal));

        let is_open = state.terminal_open;
        let active_exec = state
            .terminal_execution_id
            .as_ref()
            .and_then(|id| state.executions.iter().find(|e| &e.id == id))
            .cloned();

        if placeholder != self.last_placeholder {
            self.last_placeholder = placeholder.clone();
            self.input_state.update(cx, |s, cx| {
                s.set_placeholder(placeholder, window, cx);
            });
        }

        let store_toggle = self.store.clone();
        let store_stop = self.store.clone();
        let store_clear = self.store.clone();

        div()
            .w_full()
            .bg(pal.surface_low)
            .border_t_1()
            .border_color(pal.outline_variant)
            .flex_shrink_0()
            .flex()
            .flex_col()
            // Expandable integrated terminal output drawer above the command bar
            .when(is_open, |el| {
                el.child(
                    div()
                        .w_full()
                        .border_b_1()
                        .border_color(pal.outline_variant)
                        .bg(if pal.is_dark {
                            pal.surface_lowest
                        } else {
                            pal.surface
                        })
                        .flex()
                        .flex_col()
                        .when_some(active_exec.as_ref(), |panel, exec| {
                            let is_running = exec.status.is_running();
                            let exec_id_stop = exec.id.clone();
                            let copy_text = exec.combined_output();
                            let store_s = store_stop.clone();
                            let store_c = store_clear.clone();

                            panel
                                .child(
                                    div()
                                        .w_full()
                                        .px(DesignTokens::PAGE_PADDING)
                                        .py_2()
                                        .bg(pal.surface_low)
                                        .border_b_1()
                                        .border_color(pal.outline_variant)
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_3()
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .child(execution_status_badge(exec.status, cx))
                                                .child(
                                                    mono_text(
                                                        format!("$ {}", exec.command_text),
                                                        cx,
                                                    )
                                                    .text_xs()
                                                    .text_color(pal.on_surface)
                                                    .truncate(),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex_shrink_0()
                                                .flex()
                                                .items_center()
                                                .gap_1p5()
                                                .when_some(exec.exit_code, |d, code| {
                                                    let dur = exec
                                                        .duration_ms
                                                        .map(|ms| format!(" · {}ms", ms))
                                                        .unwrap_or_default();
                                                    d.child(
                                                        mono_text(
                                                            format!("exit {}{}", code, dur),
                                                            cx,
                                                        )
                                                        .text_xs()
                                                        .text_color(pal.on_surface_variant),
                                                    )
                                                })
                                                .when(is_running, |d| {
                                                    d.child(
                                                        AppButton::new("term-stop")
                                                            .label("Stop")
                                                            .danger()
                                                            .sm()
                                                            .tooltip("Stop running command")
                                                            .on_click(move |_, _, cx| {
                                                                store_s.update(cx, |s, cx| {
                                                                    s.stop_execution(
                                                                        &exec_id_stop,
                                                                        cx,
                                                                    );
                                                                });
                                                            }),
                                                    )
                                                })
                                                .child(
                                                    AppButton::new("term-copy")
                                                        .ghost()
                                                        .icon_only_sm()
                                                        .icon(IconName::Copy)
                                                        .tooltip("Copy terminal output")
                                                        .on_click(move |_, window, cx| {
                                                            cx.write_to_clipboard(
                                                                ClipboardItem::new_string(
                                                                    copy_text.clone(),
                                                                ),
                                                            );
                                                            AppStore::toast_success(
                                                                "Output copied",
                                                                window,
                                                                cx,
                                                            );
                                                        }),
                                                )
                                                .child(
                                                    AppButton::new("term-clear")
                                                        .ghost()
                                                        .icon_only_sm()
                                                        .icon(IconName::Close)
                                                        .tooltip("Clear terminal output")
                                                        .on_click(move |_, _, cx| {
                                                            store_c.update(cx, |s, cx| {
                                                                s.terminal_execution_id = None;
                                                                cx.notify();
                                                            });
                                                        }),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("quick-term-output")
                                        .w_full()
                                        .h(px(190.0))
                                        .px(DesignTokens::PAGE_PADDING)
                                        .py_3()
                                        .overflow_y_scrollbar()
                                        .font_family(cx.theme().mono_font_family.clone())
                                        .text_xs()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .children(exec.lines.iter().map(|line| {
                                            div()
                                                .text_color(if line.is_stderr {
                                                    pal.error
                                                } else {
                                                    pal.on_surface
                                                })
                                                .child(line.text.clone())
                                        })),
                                )
                        })
                        .when(active_exec.is_none(), |panel| {
                            panel.child(
                                div()
                                    .w_full()
                                    .px(DesignTokens::PAGE_PADDING)
                                    .py_3()
                                    .child(
                                        mono_text(
                                            "Terminal ready — run a shell command below to stream live output here.",
                                            cx,
                                        )
                                        .text_xs()
                                        .text_color(pal.on_surface_variant),
                                    ),
                            )
                        }),
                )
            })
            // Docked command bar
            .child(
                div()
                    .w_full()
                    .px(DesignTokens::PAGE_PADDING)
                    .py_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                        if ev.keystroke.key == "enter" && !ev.keystroke.modifiers.modified() {
                            this.run_current(window, cx);
                        }
                    }))
                    // Unified white input pill with `$` prompt, `⌘J` badge, and inline run button
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .pl_3()
                            .pr_1p5()
                            .py_1()
                            .rounded(DesignTokens::RADIUS_LG)
                            .bg(pal.card)
                            .border_1()
                            .border_color(pal.outline_variant)
                            .shadow_xs()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                mono_text("$", cx)
                                    .text_size(px(13.0))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(pal.text_accent),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .font_family(cx.theme().mono_font_family.clone())
                                    .child(AppInput::new(&self.input_state).ghost()),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded(DesignTokens::RADIUS_SM)
                                    .bg(pal.tag_bg)
                                    .child(
                                        mono_text(shortcut_label, cx)
                                            .text_xs()
                                            .text_color(pal.on_surface_variant),
                                    ),
                            )
                            .child(
                                AppButton::new("quick-run-btn")
                                    .primary()
                                    .icon_only_sm()
                                    .icon(IconName::CornerDownLeft)
                                    .tooltip("Run command (Enter)")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.run_current(window, cx);
                                    })),
                            ),
                    )
                    // Square outline button to toggle terminal output drawer
                    .child(
                        AppButton::new("quick-term-collapse")
                            .outline()
                            .icon_only()
                            .icon(IconName::SquareTerminal)
                            .tooltip(if is_open {
                                "Hide terminal output"
                            } else {
                                "Show terminal output"
                            })
                            .on_click(move |_, _, cx| {
                                store_toggle.update(cx, |s, cx| {
                                    s.terminal_open = !s.terminal_open;
                                    cx.notify();
                                });
                            }),
                    ),
            )
    }
}
