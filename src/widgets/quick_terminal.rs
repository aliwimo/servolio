use crate::app::AppStore;
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{AppButton, AppInput, execution_status_badge, mono_text};
use gpui::{
    AppContext, ClipboardItem, Context, Entity, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Render, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::theme::ActiveTheme;

/// Sticky Bottom Quick Terminal Bar (`bg-surface-container-low`, `px-32px`, `py-8px`)
/// matching Servolio Studio Stitch screens:
/// - Pure-white bordered input with emerald `$` prompt
/// - Pure-white target badge (`local · Local Machine` or `Local Machine · ~/path`)
/// - Emerald teal `Run` button + secondary `Output` / `Hide` button
pub struct QuickTerminal {
    store: Entity<AppStore>,
    input_state: Entity<InputState>,
}

impl QuickTerminal {
    pub fn new(store: Entity<AppStore>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input_state = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Run a shell command... (e.g. git status)")
        });
        Self { store, input_state }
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = studio_palette(cx);
        let state = self.store.read(cx);
        let machine = state.selected_machine();
        let machine_name = machine
            .map(|m| m.name.clone())
            .unwrap_or_else(|| "Local Machine".to_string());
        let target_label = if let Some(app) = state.selected_application() {
            format!("{} · {}", machine_name, app.display_path())
        } else {
            let kind = if machine.map(|m| m.is_local()).unwrap_or(true) {
                "local"
            } else {
                "ssh"
            };
            format!("{} · {}", kind, machine_name)
        };

        let is_open = state.terminal_open;
        let active_exec = state
            .terminal_execution_id
            .as_ref()
            .and_then(|id| state.executions.iter().find(|e| &e.id == id))
            .cloned();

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
                    .gap_3()
                    .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                        if ev.keystroke.key == "enter" && !ev.keystroke.modifiers.modified() {
                            this.run_current(window, cx);
                        }
                    }))
                    // Bordered input box with emerald `$` prompt
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .px_3()
                            .py_1()
                            .rounded(DesignTokens::RADIUS_MD)
                            .bg(pal.card)
                            .border_1()
                            .border_color(pal.outline_variant)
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
                            ),
                    )
                    // Target machine & directory pill
                    .child(
                        div()
                            .flex_shrink_0()
                            .px_2p5()
                            .py_1p5()
                            .rounded(DesignTokens::RADIUS_MD)
                            .bg(pal.card)
                            .border_1()
                            .border_color(pal.outline_variant)
                            .max_w(px(260.0))
                            .truncate()
                            .child(
                                mono_text(target_label, cx)
                                    .text_xs()
                                    .text_color(pal.on_surface_variant),
                            ),
                    )
                    .child(
                        AppButton::new("quick-run-btn")
                            .primary()
                            .sm()
                            .icon(IconName::Play)
                            .label("Run")
                            .tooltip("Run command")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.run_current(window, cx);
                            })),
                    )
                    .child(
                        AppButton::new("quick-term-collapse")
                            .outline()
                            .sm()
                            .icon(IconName::SquareTerminal)
                            .label(if is_open { "Hide" } else { "Output" })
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
