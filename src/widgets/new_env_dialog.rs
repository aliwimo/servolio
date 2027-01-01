use crate::app::AppStore;
use crate::entities::{Application, Machine};
use crate::features::env_ops::{create_env_file, validate_env_filename};
use crate::shared::theme::{DesignTokens, studio_palette};
use crate::ui::{AppButton, AppInput, form_field, mono_text};
use gpui::{
    App, AppContext, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, Window,
    div, px,
};
use gpui_kit::component::button::ButtonVariants;
use gpui_kit::component::input::InputState;
use gpui_kit::component::{Sizable, WindowExt};
use std::rc::Rc;

const PRESET_NAMES: &[&str] = &[
    ".env.local",
    ".env.development",
    ".env.production",
    ".env.staging",
    ".env.example",
];

pub fn open_new_env_dialog(
    machine: Machine,
    app: Application,
    on_created: Rc<dyn Fn(String, &mut Window, &mut App)>,
    window: &mut Window,
    cx: &mut App,
) {
    let name_input = cx.new(|cx| {
        let mut s = InputState::new(window, cx).placeholder(".env.local");
        s.set_value(".env.local".to_string(), window, cx);
        s
    });

    window.open_dialog(cx, move |dialog, _, cx| {
        let pal = studio_palette(cx);
        let name_in_presets = name_input.clone();
        let name_in_create = name_input.clone();
        let machine_c = machine.clone();
        let app_c = app.clone();
        let on_created_c = on_created.clone();

        dialog
            .title("New .env File")
            .width(DesignTokens::DIALOG_WIDTH_SM)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .text_xs()
                            .text_color(pal.on_surface_variant)
                            .child(format!(
                                "Create a new environment file inside {} ({}).",
                                app.name,
                                app.display_path()
                            )),
                    )
                    .child(form_field(
                        "Filename",
                        AppInput::new(&name_input),
                        cx,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(pal.on_surface_variant)
                                    .child("Quick presets"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .gap_1p5()
                                    .children(PRESET_NAMES.iter().enumerate().map(|(i, preset)| {
                                        let inp = name_in_presets.clone();
                                        let p_str = (*preset).to_string();
                                        div()
                                            .id(("env-preset", i))
                                            .px_2()
                                            .py(px(3.0))
                                            .rounded(DesignTokens::RADIUS_SM)
                                            .bg(pal.tag_bg)
                                            .cursor_pointer()
                                            .hover(move |s| s.bg(pal.surface_high))
                                            .on_click(move |_, window, cx| {
                                                let val = p_str.clone();
                                                inp.update(cx, |s, cx| {
                                                    s.set_value(val, window, cx);
                                                });
                                            })
                                            .child(
                                                mono_text(*preset, cx)
                                                    .text_xs()
                                                    .text_color(pal.on_surface),
                                            )
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_2()
                            .pt_2()
                            .child(
                                AppButton::new("cancel-new-env")
                                    .outline()
                                    .small()
                                    .label("Cancel")
                                    .on_click(|_, window, cx| {
                                        window.close_dialog(cx);
                                    }),
                            )
                            .child(
                                AppButton::new("confirm-new-env")
                                    .primary()
                                    .small()
                                    .label("Create File")
                                    .on_click(move |_, window, cx| {
                                        let raw_name = name_in_create.read(cx).value().to_string();
                                        let valid_name = match validate_env_filename(&raw_name) {
                                            Ok(n) => n,
                                            Err(e) => {
                                                AppStore::toast_error(e, window, cx);
                                                return;
                                            }
                                        };
                                        match create_env_file(&machine_c, &app_c.path, &valid_name, "") {
                                            Ok(full_path) => {
                                                AppStore::toast_success(
                                                    format!("Created {}", valid_name),
                                                    window,
                                                    cx,
                                                );
                                                window.close_dialog(cx);
                                                (on_created_c)(full_path, window, cx);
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
