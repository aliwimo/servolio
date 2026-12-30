use crate::shared::theme::DesignTokens;
use crate::ui::AppButton;
use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, px,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenu};
use gpui_kit::component::{Icon, Sizable};

/// Shared application dropdown trigger wrapping `AppButton` with a trailing
/// chevron-down indicator and `gpui-kit` `DropdownMenu` support.
#[allow(dead_code)]
#[derive(IntoElement)]
pub struct AppDropdown {
    inner: Button,
}

impl From<AppDropdown> for AnyElement {
    fn from(dropdown: AppDropdown) -> Self {
        dropdown.into_any_element()
    }
}

#[allow(dead_code)]
impl AppDropdown {
    /// Create a new `AppDropdown` with Servolio's compact desktop defaults.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            inner: AppButton::new(id)
                .small()
                .rounded(DesignTokens::RADIUS_MD)
                .px(px(10.0))
                .py(px(5.0))
                .into_inner(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.inner = self.inner.label(label);
        self
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.inner = self.inner.icon(icon);
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.inner = self.inner.tooltip(tooltip);
        self
    }

    pub fn small(mut self) -> Self {
        self.inner = self.inner.small();
        self
    }

    pub fn xsmall(mut self) -> Self {
        self.inner = self.inner.xsmall();
        self
    }

    pub fn ghost(mut self) -> Self {
        self.inner = self.inner.ghost();
        self
    }

    pub fn outline(mut self) -> Self {
        self.inner = self.inner.outline();
        self
    }

    pub fn primary(mut self) -> Self {
        self.inner = self.inner.primary();
        self
    }

    /// Attach a `PopupMenu` builder and return the rendered dropdown element.
    pub fn dropdown_menu(
        self,
        f: impl Fn(PopupMenu, &mut Window, &mut gpui::Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> impl IntoElement {
        self.inner
            .child(Icon::new(IconName::ChevronDown).xsmall().ml(px(2.0)))
            .dropdown_menu(f)
    }
}

impl RenderOnce for AppDropdown {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.inner
            .child(Icon::new(IconName::ChevronDown).xsmall().ml(px(2.0)))
    }
}
