use crate::shared::theme::DesignTokens;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement, Interactivity,
    IntoElement, ParentElement, RenderOnce, SharedString, StyleRefinement, Styled, Window, px,
};
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariant, ButtonVariants};
use gpui_kit::component::{Disableable, Icon, Placement, Selectable, Sizable, Size};
use std::ops::{Deref, DerefMut};
use std::time::Duration;

/// Shared application button element wrapping `gpui-kit`'s `Button`
/// with Servolio's compact desktop defaults (`.small()` and `DesignTokens::RADIUS_SM`).
#[allow(dead_code)]
#[derive(IntoElement)]
pub struct AppButton {
    inner: Button,
}

impl From<AppButton> for AnyElement {
    fn from(button: AppButton) -> Self {
        button.into_any_element()
    }
}

impl From<AppButton> for Button {
    fn from(button: AppButton) -> Self {
        button.inner
    }
}

impl Deref for AppButton {
    type Target = Button;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DerefMut for AppButton {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

#[allow(dead_code)]
impl AppButton {
    /// Create a new `AppButton` with consistent compact desktop defaults.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            inner: Button::new(id)
                .xsmall()
                .rounded(DesignTokens::RADIUS_MD)
                .h_auto()
                .px(px(12.0))
                .py(px(6.0)),
        }
    }

    /// Unwrap the underlying `gpui-kit` `Button`.
    pub fn into_inner(self) -> Button {
        self.inner
    }

    /// Compact small button with smaller text and tighter padding.
    pub fn sm(mut self) -> Self {
        self.inner = self
            .inner
            .xsmall()
            .rounded(DesignTokens::RADIUS_MD)
            .h_auto()
            .px(px(10.0))
            .py(px(5.0));
        self
    }

    /// Larger button with more generous padding.
    pub fn lg(mut self) -> Self {
        self.inner = self
            .inner
            .with_size(Size::Medium)
            .h_auto()
            .px(DesignTokens::GAP_LG)
            .py(px(10.0));
        self
    }

    /// Square icon-only button.
    pub fn icon_only(mut self) -> Self {
        self.inner = self
            .inner
            .rounded(DesignTokens::RADIUS_MD)
            .size(DesignTokens::CONTROL_HEIGHT)
            .p_0();
        self
    }

    /// Compact square icon-only button.
    pub fn icon_only_sm(mut self) -> Self {
        self.inner = self
            .inner
            .xsmall()
            .rounded(DesignTokens::RADIUS_SM)
            .size(DesignTokens::CONTROL_HEIGHT_SM)
            .p_0();
        self
    }

    pub fn outline(mut self) -> Self {
        // Default ButtonVariant already draws a 1px border (`cx.theme().input`) with solid
        // `cx.theme().button` (`#FFFFFF` in Light, `#161A23` in Dark) and `button_hover`
        // (`#F2F4F6` in Light, `#1F2430` in Dark), matching the Stitch secondary buttons.
        self.inner = self.inner.with_variant(ButtonVariant::Default);
        self
    }

    pub fn rounded(mut self, rounded: impl Into<ButtonRounded>) -> Self {
        self.inner = self.inner.rounded(rounded);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.inner = self.inner.label(label);
        self
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.inner = self.inner.icon(icon.into());
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.inner = self
            .inner
            .tooltip(tooltip)
            .tooltip_show_delay(Duration::from_millis(500));
        self
    }

    pub fn tooltip_placement(mut self, placement: Placement) -> Self {
        self.inner = self.inner.tooltip_placement(placement);
        self
    }

    pub fn tooltip_show_delay(mut self, delay: Duration) -> Self {
        self.inner = self.inner.tooltip_show_delay(delay);
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.inner = self.inner.loading(loading);
        self
    }

    pub fn compact(mut self) -> Self {
        self.inner = self.inner.compact();
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.inner = self.inner.on_click(handler);
        self
    }

    pub fn on_hover(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.inner = self.inner.on_hover(handler);
        self
    }

    pub fn loading_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.inner = self.inner.loading_icon(icon);
        self
    }

    pub fn track_focus(mut self, focus_handle: &FocusHandle) -> Self {
        self.inner = self.inner.track_focus(focus_handle);
        self
    }

    pub fn dropdown_caret(mut self, dropdown_caret: bool) -> Self {
        self.inner = self.inner.dropdown_caret(dropdown_caret);
        self
    }

    pub fn toggled(mut self, toggled: bool) -> Self {
        self.inner = self.inner.toggled(toggled);
        self
    }

    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.inner = self.inner.accessibility_id(id);
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.inner = self.inner.accessibility_label(label);
        self
    }

    pub fn tab_index(mut self, tab_index: isize) -> Self {
        self.inner = self.inner.tab_index(tab_index);
        self
    }

    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.inner = self.inner.tab_stop(tab_stop);
        self
    }

    pub fn active(mut self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.inner = self.inner.active(f);
        self
    }
}

impl Disableable for AppButton {
    fn disabled(mut self, disabled: bool) -> Self {
        self.inner = self.inner.disabled(disabled);
        self
    }
}

impl Selectable for AppButton {
    fn selected(mut self, selected: bool) -> Self {
        self.inner = self.inner.selected(selected);
        self
    }

    fn is_selected(&self) -> bool {
        self.inner.is_selected()
    }

    fn open(mut self, open: bool) -> Self {
        self.inner = self.inner.open(open);
        self
    }

    fn is_open(&self) -> bool {
        self.inner.is_open()
    }
}

impl Sizable for AppButton {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.inner = self.inner.with_size(size);
        self
    }

    fn prepare_for_toolbar(mut self) -> Self {
        self.inner = self.inner.prepare_for_toolbar();
        self
    }
}

impl ButtonVariants for AppButton {
    fn with_variant(mut self, variant: ButtonVariant) -> Self {
        self.inner = self.inner.with_variant(variant);
        self
    }
}

impl Styled for AppButton {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl ParentElement for AppButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.inner.extend(elements);
    }
}

impl InteractiveElement for AppButton {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.inner.interactivity()
    }
}

impl RenderOnce for AppButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.inner
    }
}
