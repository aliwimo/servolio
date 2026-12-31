use crate::app::AppStore;
use crate::entities::{Application, Machine};
use crate::features::yaml_sync::{parse_yaml_commands, resolve_yaml_path};
use crate::shared::ssh::write_machine_file;
use crate::shared::theme::DesignTokens;
use crate::ui::{mono_text, subtle_pill};
use crate::ui::AppButton;
use gpui::{App, AppContext, Entity, ParentElement, Styled, Window, div, px};
use gpui_kit::component::{Sizable, WindowExt};
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::theme::ActiveTheme;

pub fn open_yaml_editor_dialog(
    store: Entity<AppStore>,
    machine: Machine,
    app: Application,
    window: &mut Window,
    cx: &mut App,
) {
    let (yaml_path, content_opt) = resolve_yaml_path(&machine, &app);
    let initial_content = content_opt.unwrap_or_else(|| {
        "commands:\n  - name: Build\n    shell: echo \"Building...\"\n    description: Run build\n"
            .to_string()
    });

    let editor_state = cx.new(|cx| {
        let mut s = TextareaState::new(window, cx);
        s.set_value(initial_content, window, cx);
        s
    });

    let yaml_path_display = yaml_path.clone();

    window.open_sheet(cx, move |sheet, _, cx| {
        let store_save = store.clone();
        let editor_save = editor_state.clone();
        let machine_save = machine.clone();
        let app_save = app.clone();
        let target_path = yaml_path.clone();

        sheet
            .title(format!("YAML Config — {}", app.name))
            .size(DesignTokens::DIALOG_WIDTH_MD)
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div().flex().items_center().gap_2()
                            .child(subtle_pill(format!("Machine: {}", machine.name), cx))
                            .child(subtle_pill(format!("App: {}", app.name), cx)),
                    )
                    .child(
                        mono_text(yaml_path_display.clone(), cx)
                            .text_xs()
                            .text_color(cx.theme().muted_foreground),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_h(px(420.0))
                            .font_family(cx.theme().mono_font_family.clone())
                            .child(Textarea::new(&editor_state).h_full()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .pt_2()
                            .child(
                                AppButton::new("cancel-yaml")
                                    .label("Cancel")
                                    .small()
                                    .outline()
                                    .tooltip("Discard changes and close")
                                    .on_click(|_, window, cx| {
                                        window.close_sheet(cx);
                                    }),
                            )
                            .child(
                                AppButton::new("save-yaml")
                                    .label("Save")
                                    .small()
                                    .primary()
                                    .tooltip("Save YAML commands")
                                    .on_click(move |_, window, cx| {
                                        let content = editor_save.read(cx).value().to_string();
                                        match parse_yaml_commands(&content, &machine_save.id, &app_save) {
                                            Ok(parsed_cmds) => {
                                                if let Err(e) = write_machine_file(&machine_save, &target_path, &content) {
                                                    AppStore::toast_error(format!("Failed to write YAML: {}", e), window, cx);
                                                    return;
                                                }
                                                store_save.update(cx, |s, cx| {
                                                    s.apply_synced_yaml_commands(&app_save.id, parsed_cmds);
                                                    cx.notify();
                                                });
                                                AppStore::toast_success("YAML saved and synced", window, cx);
                                                window.close_sheet(cx);
                                            }
                                            Err(e) => {
                                                AppStore::toast_error(e, window, cx);
                                            }
                                        }
                                    }),
                            ),
                    ),
            )
    });
}
