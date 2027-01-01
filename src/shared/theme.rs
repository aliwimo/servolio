use crate::entities::ThemePreference;
use gpui::{App, Hsla, Pixels, Window, WindowAppearance, px, rgb};
use gpui_kit::component::theme::{Theme, ThemeMode};

/// Consistent desktop layout, geometry, and color tokens derived from `docs/design.md` ("Servolio Studio").
/// All screens and shared `src/ui/` components use these constants alongside `cx.theme()` tokens
/// so there is a single unified styling system across light and dark modes.
#[allow(dead_code)]
pub struct DesignTokens;

#[allow(dead_code)]
impl DesignTokens {
    // Unified Split Canvas layout & spacing (`docs/design.md`)
    pub const HEADER_HEIGHT: Pixels = px(56.0);
    pub const PAGE_MAX_WIDTH: Pixels = px(1024.0);
    pub const PAGE_PADDING: Pixels = px(32.0);
    pub const CARD_PADDING_X: Pixels = px(20.0);
    pub const CARD_PADDING_Y: Pixels = px(16.0);

    pub const GUTTER_XS: Pixels = px(4.0);
    pub const GAP_SM: Pixels = px(8.0);
    pub const GAP_MD: Pixels = px(16.0);
    pub const GAP_LG: Pixels = px(24.0);
    pub const GAP_XL: Pixels = px(32.0);

    // Soft Modern geometry (`docs/design.md`)
    pub const RADIUS_SM: Pixels = px(6.0);
    pub const RADIUS_MD: Pixels = px(8.0);
    pub const RADIUS_DEFAULT: Pixels = px(10.0);
    pub const RADIUS_LG: Pixels = px(12.0);
    pub const RADIUS_PILL: Pixels = px(9999.0);

    // Control sizing
    pub const CONTROL_HEIGHT: Pixels = px(32.0);
    pub const CONTROL_HEIGHT_SM: Pixels = px(26.0);
    pub const BRAND_ICON_SIZE: Pixels = px(28.0);
    pub const ICON_MD: Pixels = px(16.0);
    pub const AVATAR_SIZE: Pixels = px(36.0);
    pub const STATUS_DOT: Pixels = px(8.0);

    // Pill / tag padding
    pub const PILL_PADDING_Y: Pixels = px(2.0);

    // Dialog widths
    pub const DIALOG_WIDTH_SM: Pixels = px(480.0);
    pub const DIALOG_WIDTH_MD: Pixels = px(560.0);

    // Side panels / lists
    pub const NAV_SIDEBAR_WIDTH: Pixels = px(224.0);
    pub const SIDEBAR_WIDTH: Pixels = px(240.0);
    pub const LABEL_COLUMN_WIDTH: Pixels = px(210.0);
}

/// Resolved semantic surface & status tokens for Servolio Studio (`docs/design.md`).
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct StudioPalette {
    pub is_dark: bool,
    pub surface: Hsla,
    pub surface_lowest: Hsla,
    pub surface_low: Hsla,
    pub surface_container: Hsla,
    pub surface_high: Hsla,
    pub surface_highest: Hsla,
    /// Elevated surface for grouped cards, inputs, and active navigation pills:
    /// `surface-container-lowest` (`#FFFFFF`) in Light mode, `surface-container` (`#161A23`) in Dark mode.
    pub card: Hsla,
    /// Hover background for rows inside a grouped card or navigation rail:
    /// `surface-container-low` (`#F2F4F6`) in Light mode, `surface-container-high` (`#1F2430`) in Dark mode.
    pub card_hover: Hsla,
    /// Pill / tag surface inside cards:
    /// `surface-container` (`#ECEEF0`) in Light mode, `surface-container-high` (`#1F2430`) in Dark mode.
    pub tag_bg: Hsla,
    pub on_surface: Hsla,
    pub on_surface_variant: Hsla,
    pub outline: Hsla,
    pub outline_variant: Hsla,
    pub primary: Hsla,
    pub primary_container: Hsla,
    pub on_primary_container: Hsla,
    pub on_primary: Hsla,
    /// High-contrast monochrome text/icon accent (`primary` `#18181B` in Light mode, `primary` `#F4F4F5` in Dark mode).
    pub text_accent: Hsla,
    pub secondary: Hsla,
    pub accent: Hsla,
    pub success: Hsla,
    pub success_container: Hsla,
    pub on_success_container: Hsla,
    pub warning: Hsla,
    pub warning_container: Hsla,
    pub on_warning_container: Hsla,
    pub error: Hsla,
    pub on_error: Hsla,
    pub error_container: Hsla,
    pub on_error_container: Hsla,
}

pub fn studio_palette(cx: &App) -> StudioPalette {
    use gpui_kit::component::theme::ActiveTheme;
    let is_dark = cx.theme().mode.is_dark();
    if !is_dark {
        StudioPalette {
            is_dark: false,
            surface: hex(0xF7F9FB),
            surface_lowest: hex(0xFFFFFF),
            surface_low: hex(0xF2F4F6),
            surface_container: hex(0xECEEF0),
            surface_high: hex(0xE6E8EA),
            surface_highest: hex(0xE0E3E5),
            card: hex(0xFFFFFF),
            card_hover: hex(0xF2F4F6),
            tag_bg: hex(0xECEEF0),
            on_surface: hex(0x191C1E),
            on_surface_variant: hex(0x434655),
            outline: hex(0x737686),
            outline_variant: hex(0xE2E8F0),
            primary: hex(0x18181B),
            primary_container: hex(0x27272A),
            on_primary_container: hex(0xF4F4F5),
            on_primary: hex(0xFFFFFF),
            text_accent: hex(0x18181B),
            secondary: hex(0x52525B),
            accent: hex(0x52525B),
            success: hex(0x059669),
            success_container: hex(0xECFDF5),
            on_success_container: hex(0x065F46),
            warning: hex(0xB45309),
            warning_container: hex(0xFFFBEB),
            on_warning_container: hex(0x78350F),
            error: hex(0xBA1A1A),
            on_error: hex(0xFFFFFF),
            error_container: hex(0xFFDAD6),
            on_error_container: hex(0x93000A),
        }
    } else {
        StudioPalette {
            is_dark: true,
            surface: hex(0x090B0F),
            surface_lowest: hex(0x06080B),
            surface_low: hex(0x10131A),
            surface_container: hex(0x161A23),
            surface_high: hex(0x1F2430),
            surface_highest: hex(0x282E3D),
            card: hex(0x161A23),
            card_hover: hex(0x1F2430),
            tag_bg: hex(0x1F2430),
            on_surface: hex(0xF4F4F5),
            on_surface_variant: hex(0xA1A1AA),
            outline: hex(0x71717A),
            outline_variant: hex(0x262B36),
            primary: hex(0xF4F4F5),
            primary_container: hex(0x27272A),
            on_primary_container: hex(0xF4F4F5),
            on_primary: hex(0x18181B),
            text_accent: hex(0xF4F4F5),
            secondary: hex(0xA1A1AA),
            accent: hex(0x52525B),
            success: hex(0x059669),
            success_container: hex(0x064E3B),
            on_success_container: hex(0x6EE7B7),
            warning: hex(0xF59E0B),
            warning_container: hex(0x451A03),
            on_warning_container: hex(0xFDE68A),
            error: hex(0xF87171),
            on_error: hex(0x450A0A),
            error_container: hex(0x7F1D1D),
            on_error_container: hex(0xFECACA),
        }
    }
}

fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

/// Apply global theme mode with Servolio Studio's cool porcelain & deep slate dark palette
/// (`docs/design.md`) and enforce `Roboto` (UI) and `Roboto Mono` (code/commands).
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
    Theme::update(cx, |theme| {
        theme.font_family = "Roboto".into();
        theme.mono_font_family = "Roboto Mono".into();
        theme.radius = DesignTokens::RADIUS_MD;
        theme.radius_lg = DesignTokens::RADIUS_LG;

        let c = &mut theme.colors;
        if mode == ThemeMode::Light {
            // Cool porcelain canvas (#F7F9FB) & pure white elevated cards (#FFFFFF)
            c.background = hex(0xFFFFFF);
            c.secondary = hex(0xF7F9FB);
            c.secondary_hover = hex(0xF2F4F6);
            c.secondary_active = hex(0xECEEF0);
            c.secondary_foreground = hex(0x191C1E);

            c.muted = hex(0xECEEF0);
            c.muted_foreground = hex(0x434655);
            c.foreground = hex(0x191C1E);
            c.border = hex(0xE2E8F0);
            c.input = hex(0xE2E8F0);
            c.ring = hex(0x18181B);
            c.accent = hex(0xF2F4F6);
            c.accent_foreground = hex(0x191C1E);

            c.popover = hex(0xFFFFFF);
            c.popover_foreground = hex(0x191C1E);
            c.title_bar = hex(0xF2F4F6);
            c.title_bar_border = hex(0xE2E8F0);
            c.list = hex(0xFFFFFF);
            c.list_hover = hex(0xF2F4F6);
            c.list_active = hex(0xECEEF0);
            c.list_active_border = hex(0x18181B);

            // Left Navigation Rail (#F2F4F6) with pure white active pills
            c.sidebar = hex(0xF2F4F6);
            c.sidebar_foreground = hex(0x191C1E);
            c.sidebar_border = hex(0xE2E8F0);
            c.sidebar_accent = hex(0xFFFFFF);
            c.sidebar_accent_foreground = hex(0x191C1E);
            c.sidebar_primary = hex(0x18181B);
            c.sidebar_primary_foreground = hex(0xFFFFFF);

            // Graphite Obsidian primary actions (#18181B / #27272A)
            c.primary = hex(0x18181B);
            c.primary_hover = hex(0x27272A);
            c.primary_active = hex(0x3F3F46);
            c.primary_foreground = hex(0xFFFFFF);

            c.button = hex(0xFFFFFF);
            c.button_hover = hex(0xF2F4F6);
            c.button_active = hex(0xECEEF0);
            c.button_foreground = hex(0x191C1E);

            c.button_primary = hex(0x18181B);
            c.button_primary_hover = hex(0x27272A);
            c.button_primary_active = hex(0x3F3F46);
            c.button_primary_foreground = hex(0xFFFFFF);

            c.button_secondary = hex(0xFFFFFF);
            c.button_secondary_hover = hex(0xF2F4F6);
            c.button_secondary_active = hex(0xECEEF0);
            c.button_secondary_foreground = hex(0x191C1E);

            c.info = hex(0x52525B);
            c.success = hex(0x059669);
            c.danger = hex(0xBA1A1A);
            c.danger_hover = hex(0x93000A);
            c.danger_active = hex(0x690005);
            c.danger_foreground = hex(0xFFFFFF);
            c.button_danger = hex(0xFFDAD6);
            c.button_danger_hover = hex(0xBA1A1A);
            c.button_danger_active = hex(0x93000A);
            c.button_danger_foreground = hex(0x93000A);
            c.warning = hex(0xB45309);
        } else {
            // Dark mode tokens from docs/design.md & Stitch dark redesign
            c.background = hex(0x161A23);
            c.secondary = hex(0x090B0F);
            c.secondary_hover = hex(0x1F2430);
            c.secondary_active = hex(0x282E3D);
            c.secondary_foreground = hex(0xF4F4F5);

            c.muted = hex(0x1F2430);
            c.muted_foreground = hex(0xA1A1AA);
            c.foreground = hex(0xF4F4F5);
            c.border = hex(0x262B36);
            c.input = hex(0x262B36);
            c.ring = hex(0xF4F4F5);
            c.accent = hex(0x1F2430);
            c.accent_foreground = hex(0xF4F4F5);
            c.caret = hex(0xF4F4F5);

            c.popover = hex(0x161A23);
            c.popover_foreground = hex(0xF4F4F5);
            c.title_bar = hex(0x090B0F);
            c.title_bar_border = hex(0x262B36);
            c.status_bar = hex(0x10131A);
            c.status_bar_border = hex(0x262B36);
            c.list = hex(0x161A23);
            c.list_hover = hex(0x1F2430);
            c.list_active = hex(0x282E3D);
            c.list_active_border = hex(0xF4F4F5);
            c.scrollbar = hex(0x090B0F).opacity(0.0);
            c.scrollbar_thumb = hex(0x282E3D);
            c.scrollbar_thumb_hover = hex(0x71717A);

            c.sidebar = hex(0x10131A);
            c.sidebar_foreground = hex(0xF4F4F5);
            c.sidebar_border = hex(0x262B36);
            c.sidebar_accent = hex(0x161A23);
            c.sidebar_accent_foreground = hex(0xF4F4F5);
            c.sidebar_primary = hex(0xF4F4F5);
            c.sidebar_primary_foreground = hex(0x18181B);

            c.primary = hex(0xF4F4F5);
            c.primary_hover = hex(0xE4E4E7);
            c.primary_active = hex(0xD4D4D8);
            c.primary_foreground = hex(0x18181B);

            c.button = hex(0x161A23);
            c.button_hover = hex(0x1F2430);
            c.button_active = hex(0x282E3D);
            c.button_foreground = hex(0xF4F4F5);

            c.button_primary = hex(0xF4F4F5);
            c.button_primary_hover = hex(0xE4E4E7);
            c.button_primary_active = hex(0xD4D4D8);
            c.button_primary_foreground = hex(0x18181B);

            c.button_secondary = hex(0x161A23);
            c.button_secondary_hover = hex(0x1F2430);
            c.button_secondary_active = hex(0x282E3D);
            c.button_secondary_foreground = hex(0xF4F4F5);

            c.link = hex(0xF4F4F5);
            c.link_hover = hex(0xE4E4E7);
            c.link_active = hex(0xD4D4D8);

            c.info = hex(0xA1A1AA);
            c.success = hex(0x059669);
            c.danger = hex(0xF87171);
            c.danger_hover = hex(0xEF4444);
            c.danger_active = hex(0xDC2626);
            c.danger_foreground = hex(0x450A0A);
            c.button_danger = hex(0x7F1D1D);
            c.button_danger_hover = hex(0xF87171);
            c.button_danger_active = hex(0xEF4444);
            c.button_danger_foreground = hex(0xFECACA);
            c.warning = hex(0xF59E0B);
            c.warning_foreground = hex(0x1C1917);
        }
    });
    Theme::sync_scrollbar_appearance(cx);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;
    use gpui_kit::component::theme::ActiveTheme;

    #[gpui::test]
    fn test_dark_and_light_studio_palette_match_design_spec(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            apply_theme(ThemePreference::Dark, None, cx);
            let dark = studio_palette(cx);
            assert!(dark.is_dark);
            assert_eq!(dark.surface, hex(0x090B0F));
            assert_eq!(dark.surface_lowest, hex(0x06080B));
            assert_eq!(dark.surface_low, hex(0x10131A));
            assert_eq!(dark.surface_container, hex(0x161A23));
            assert_eq!(dark.surface_high, hex(0x1F2430));
            assert_eq!(dark.surface_highest, hex(0x282E3D));
            assert_eq!(dark.card, hex(0x161A23));
            assert_eq!(dark.card_hover, hex(0x1F2430));
            assert_eq!(dark.tag_bg, hex(0x1F2430));
            assert_eq!(dark.on_surface, hex(0xF4F4F5));
            assert_eq!(dark.on_surface_variant, hex(0xA1A1AA));
            assert_eq!(dark.outline, hex(0x71717A));
            assert_eq!(dark.outline_variant, hex(0x262B36));
            assert_eq!(dark.primary, hex(0xF4F4F5));
            assert_eq!(dark.on_primary, hex(0x18181B));
            assert_eq!(dark.primary_container, hex(0x27272A));
            assert_eq!(dark.on_primary_container, hex(0xF4F4F5));
            assert_eq!(dark.text_accent, hex(0xF4F4F5));
            assert_eq!(dark.secondary, hex(0xA1A1AA));
            assert_eq!(dark.accent, hex(0x52525B));
            assert_eq!(dark.error, hex(0xF87171));
            assert_eq!(dark.error_container, hex(0x7F1D1D));
            assert_eq!(dark.on_error_container, hex(0xFECACA));
            assert_eq!(cx.theme().secondary, hex(0x090B0F));
            assert_eq!(cx.theme().background, hex(0x161A23));
            assert_eq!(cx.theme().border, hex(0x262B36));
            assert_eq!(cx.theme().button_primary, hex(0xF4F4F5));
            assert_eq!(cx.theme().button_primary_hover, hex(0xE4E4E7));
            assert_eq!(cx.theme().button_primary_foreground, hex(0x18181B));

            apply_theme(ThemePreference::Light, None, cx);
            let light = studio_palette(cx);
            assert!(!light.is_dark);
            assert_eq!(light.surface, hex(0xF7F9FB));
            assert_eq!(light.card, hex(0xFFFFFF));
            assert_eq!(light.surface_low, hex(0xF2F4F6));
            assert_eq!(light.primary, hex(0x18181B));
            assert_eq!(light.primary_container, hex(0x27272A));
            assert_eq!(light.on_primary_container, hex(0xF4F4F5));
            assert_eq!(light.secondary, hex(0x52525B));
            assert_eq!(light.accent, hex(0x52525B));
            assert_eq!(light.text_accent, hex(0x18181B));
            assert_eq!(cx.theme().button_primary, hex(0x18181B));
            assert_eq!(cx.theme().button_primary_hover, hex(0x27272A));
            assert_eq!(cx.theme().button_primary_foreground, hex(0xFFFFFF));
        });
    }
}
