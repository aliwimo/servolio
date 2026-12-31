use gpui::{App, ClickEvent, SharedString, Window};
use gpui_kit::component::WindowExt;
use gpui_kit::component::button::ButtonVariant;
use gpui_kit::component::dialog::DialogEntrance;
use std::rc::Rc;

/// Opens a compact, consistent confirmation dialog for destructive or guarded actions.
///
/// Uses `gpui-kit`'s `AlertDialog` so keyboard dismissal (`Escape` to cancel),
/// safe default focus on Cancel for `Danger` actions, and accessibility attributes
/// work consistently across all screens.
pub fn open_confirm_dialog(
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    confirm_label: impl Into<SharedString>,
    danger: bool,
    on_confirm: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let title: SharedString = title.into();
    let description: SharedString = description.into();
    let confirm_label: SharedString = confirm_label.into();
    let on_confirm = Rc::new(on_confirm);
    let variant = if danger {
        ButtonVariant::Danger
    } else {
        ButtonVariant::Primary
    };

    window.open_alert_dialog(cx, move |alert, _, _| {
        let on_confirm = on_confirm.clone();
        alert
            .confirm()
            .centered()
            .entrance(DialogEntrance::None)
            .title(title.clone())
            .description(description.clone())
            .ok_text(confirm_label.clone())
            .ok_variant(variant)
            .cancel_text("Cancel")
            .on_ok(move |ev, window, cx| {
                on_confirm(ev, window, cx);
                true
            })
    });
}
