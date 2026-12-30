use crate::entities::ThemePreference;
use gpui::{App, Hsla, Pixels, Window, WindowAppearance, px, rgb};
use gpui_kit::component::theme::{Theme, ThemeMode};

/// Consistent compact desktop layout tokens derived from docs/design.md.
/// All screens and shared `src/ui/` components use these constants
/// alongside `cx.theme()` tokens so there is a single styling system.
pub struct DesignTokens;

impl DesignTokens {
    pub const TOPBAR_HEIGHT: Pixels = px(48.0);
    pub const SUBBAR_HEIGHT: Pixels = px(40.0);
    pub const PAGE_MAX_WIDTH: Pixels = px(1020.0);
    pub const CARD_PADDING_X: Pixels = px(16.0);
    pub const CARD_PADDING_Y: Pixels = px(14.0);
    pub const PAGE_PADDING: Pixels = px(20.0);
    pub const GAP_SM: Pixels = px(8.0);
    pub const GAP_MD: Pixels = px(12.0);
    pub const GAP_LG: Pixels = px(16.0);
    pub const RADIUS_SM: Pixels = px(6.0);
    pub const RADIUS_MD: Pixels = px(8.0);
    pub const RADIUS_LG: Pixels = px(10.0);
    pub const RADIUS_PILL: Pixels = px(999.0);
}

fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

/// Apply global theme mode with Servolio's crisp neutral desktop palette
/// and enforce `Roboto` (UI) and `Roboto Mono` (code/commands).
pub fn apply_theme(pref: ThemePreference, window: Option<&mut Window>, cx: &mut App) {
    let mode = match pref {
        ThemePreference::Light => ThemeMode::Light,
        ThemePreference::Dark => ThemeMode::Dark,
        ThemePreference::System => match cx.window_appearance() {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeMode::Dark,
            _ => ThemeMode::Light,
        },
    };

    Theme::change(mode, window, cx);
    {
        let theme = Theme::global_mut(cx);
        theme.font_family = "Roboto".into();
        theme.mono_font_family = "Roboto Mono".into();
        theme.radius = DesignTokens::RADIUS_MD;
        theme.radius_lg = DesignTokens::RADIUS_LG;

        let c = &mut theme.colors;
        if mode == ThemeMode::Light {
            c.background = hex(0xffffff);
            c.secondary = hex(0xf6f7f9);
            c.secondary_hover = hex(0xeef0f3);
            c.secondary_active = hex(0xe5e7eb);
            c.secondary_foreground = hex(0x18181b);
            c.muted = hex(0xf1f3f5);
            c.muted_foreground = hex(0x6b7280);
            c.foreground = hex(0x111827);
            c.border = hex(0xe4e6ea);
            c.input = hex(0xdcdde2);
            c.ring = hex(0x9ca3af);
            c.accent = hex(0xeeeff2);
            c.accent_foreground = hex(0x111827);

            c.primary = hex(0x18181b);
            c.primary_hover = hex(0x27272a);
            c.primary_active = hex(0x09090b);
            c.primary_foreground = hex(0xffffff);

            c.button = hex(0xffffff);
            c.button_hover = hex(0xf6f7f9);
            c.button_active = hex(0xeef0f3);
            c.button_foreground = hex(0x18181b);

            c.button_primary = hex(0x18181b);
            c.button_primary_hover = hex(0x27272a);
            c.button_primary_active = hex(0x09090b);
            c.button_primary_foreground = hex(0xffffff);

            c.success = hex(0x16a34a);
            c.danger = hex(0xdc2626);
            c.warning = hex(0xd97706);
        } else {
            c.background = hex(0x16161a);
            c.secondary = hex(0x0e0e11);
            c.secondary_hover = hex(0x1e1e24);
            c.secondary_active = hex(0x26262e);
            c.secondary_foreground = hex(0xf4f4f5);
            c.muted = hex(0x202026);
            c.muted_foreground = hex(0x9ca3af);
            c.foreground = hex(0xf4f4f5);
            c.border = hex(0x282830);
            c.input = hex(0x32323c);
            c.ring = hex(0x71717a);
            c.accent = hex(0x24242c);
            c.accent_foreground = hex(0xf4f4f5);

            c.primary = hex(0xf4f4f5);
            c.primary_hover = hex(0xe4e4e7);
            c.primary_active = hex(0xd4d4d8);
            c.primary_foreground = hex(0x111827);

            c.button = hex(0x1c1c21);
            c.button_hover = hex(0x26262e);
            c.button_active = hex(0x30303a);
            c.button_foreground = hex(0xf4f4f5);

            c.button_primary = hex(0xf4f4f5);
            c.button_primary_hover = hex(0xe4e4e7);
            c.button_primary_active = hex(0xd4d4d8);
            c.button_primary_foreground = hex(0x111827);

            c.success = hex(0x22c55e);
            c.danger = hex(0xef4444);
            c.warning = hex(0xf59e0b);
        }
    }
    Theme::sync_scrollbar_appearance(cx);
    cx.refresh_windows();
}
