use crate::shared::theme::DesignTokens;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_kit::component::theme::ActiveTheme;
use std::rc::Rc;

/// Shared application toggle switch matching Servolio's compact pill switch style.
#[allow(dead_code)]
#[derive(IntoElement)]
pub struct AppToggle {
    id: ElementId,
    checked: bool,
    disabled: bool,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl From<AppToggle> for AnyElement {
    fn from(toggle: AppToggle) -> Self {
        toggle.into_any_element()
    }
}

#[allow(dead_code)]
impl AppToggle {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for AppToggle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let track_bg = if self.checked {
            cx.theme().primary
        } else {
            cx.theme().muted_foreground.opacity(0.35)
        };

        let mut el = div()
            .id(self.id)
            .w(px(36.0))
            .h(px(20.0))
            .p(px(2.0))
            .rounded_full()
            .bg(track_bg)
            .flex()
            .items_center()
            .flex_shrink_0();

        if self.checked {
            el = el.justify_end();
        } else {
            el = el.justify_start();
        }

        if self.disabled {
            el = el.opacity(0.5);
        } else {
            el = el.cursor_pointer().hover(|s| s.opacity(0.9));
            if let Some(handler) = self.on_click {
                el = el.on_click(move |ev, window, cx| handler(ev, window, cx));
            }
        }

        el.child(
            div()
                .size(DesignTokens::ICON_MD)
                .rounded_full()
                .bg(cx.theme().primary_foreground),
        )
    }
}
