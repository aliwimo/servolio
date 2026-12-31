use crate::shared::theme::DesignTokens;
use gpui::{
    AnyElement, App, ElementId, Entity, IntoElement, RenderOnce, SharedString, StyleRefinement,
    Styled, Window, px,
};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Selectable, Sizable, Size};
use std::ops::{Deref, DerefMut};

/// Shared application input element wrapping `gpui-kit`'s `Input`
/// with Servolio's pill-rounded, padded desktop defaults matching `AppButton`.
#[allow(dead_code)]
#[derive(IntoElement)]
pub struct AppInput {
    inner: Input,
    has_appearance: bool,
}

impl From<AppInput> for AnyElement {
    fn from(input: AppInput) -> Self {
        input.into_any_element()
    }
}

impl From<AppInput> for Input {
    fn from(input: AppInput) -> Self {
        input.inner
    }
}

impl Deref for AppInput {
    type Target = Input;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DerefMut for AppInput {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

#[allow(dead_code)]
impl AppInput {
    /// Create a new `AppInput` with pill-rounded, padded defaults matching `AppButton`.
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            inner: Input::new(state)
                .xsmall()
                .rounded(DesignTokens::RADIUS_MD)
                .h_auto()
                .px(px(12.0))
                .py(px(6.0)),
            has_appearance: true,
        }
    }

    /// Unwrap the underlying `gpui-kit` `Input`.
    pub fn into_inner(self) -> Input {
        self.inner
    }

    /// Compact small input with smaller text and tighter padding.
    pub fn sm(mut self) -> Self {
        self.inner = self.inner.xsmall().h_auto().px(DesignTokens::GAP_SM).py(px(4.0));
        self
    }

    /// Larger input with more generous padding.
    pub fn lg(mut self) -> Self {
        self.inner = self
            .inner
            .with_size(Size::Medium)
            .h_auto()
            .px(DesignTokens::GAP_LG)
            .py(px(10.0));
        self
    }

    /// Borderless, unpadded inline input (for terminal prompt or command palette).
    pub fn ghost(mut self) -> Self {
        self.inner = self.inner.appearance(false).p_0();
        self.has_appearance = false;
        self
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.inner = self.inner.id(id);
        self
    }

    pub fn appearance(mut self, appearance: bool) -> Self {
        self.inner = self.inner.appearance(appearance);
        self.has_appearance = appearance;
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.inner = self.inner.bordered(bordered);
        self
    }

    pub fn focus_bordered(mut self, bordered: bool) -> Self {
        self.inner = self.inner.focus_bordered(bordered);
        self
    }

    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.inner = self.inner.cleanable(cleanable);
        self
    }

    pub fn mask_toggle(mut self) -> Self {
        self.inner = self.inner.mask_toggle();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.inner = self.inner.disabled(disabled);
        self
    }

    pub fn readonly(mut self, readonly: bool) -> Self {
        self.inner = self.inner.readonly(readonly);
        self
    }

    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.inner = self.inner.prefix(prefix);
        self
    }

    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.inner = self.inner.suffix(suffix);
        self
    }

    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.inner = self.inner.accessibility_id(id);
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.inner = self.inner.aria_label(label);
        self
    }
}

impl Sizable for AppInput {
    fn with_size(mut self, size: impl Into<Size>) -> Self {
        self.inner = self.inner.with_size(size);
        self
    }
}

impl Selectable for AppInput {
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

impl Styled for AppInput {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl RenderOnce for AppInput {
    fn render(mut self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.has_appearance && self.inner.style().background.is_none() {
            let pal = crate::shared::theme::studio_palette(cx);
            self.inner = self.inner.bg(pal.card);
        }
        self.inner
    }
}
