use crate::entities::{AppSettings, ShortcutAction};
use gpui::Keystroke;

/// Formats a GPUI `Keystroke` into a human-readable binding string like `Mod+K` or `Mod+Shift+N`.
pub fn format_keystroke(ks: &Keystroke) -> Option<String> {
    let key = ks.key.as_str();
    if matches!(
        key,
        "shift" | "control" | "alt" | "platform" | "cmd" | "super"
    ) {
        return None;
    }

    let mut parts: Vec<String> = Vec::new();
    if ks.modifiers.platform || ks.modifiers.control {
        parts.push("Mod".to_string());
    }
    if ks.modifiers.alt {
        parts.push("Alt".to_string());
    }
    if ks.modifiers.shift {
        parts.push("Shift".to_string());
    }

    let display_key = if key.len() == 1 {
        key.to_uppercase()
    } else {
        match key {
            "comma" => ",".to_string(),
            "period" => ".".to_string(),
            "slash" => "/".to_string(),
            _ => key.to_string(),
        }
    };
    parts.push(display_key);
    Some(parts.join("+"))
}

/// Checks if a `Keystroke` matches a stored binding string like `Mod+K`.
pub fn matches_binding(ks: &Keystroke, binding: &str) -> bool {
    let Some(formatted) = format_keystroke(ks) else {
        return false;
    };
    formatted.eq_ignore_ascii_case(binding.trim())
}

/// Resolves which `ShortcutAction` (if any) matches the pressed keystroke.
pub fn match_shortcut_action(ks: &Keystroke, settings: &AppSettings) -> Option<ShortcutAction> {
    for &action in ShortcutAction::all() {
        let binding = settings.shortcut_for(action);
        if matches_binding(ks, &binding) {
            return Some(action);
        }
    }
    None
}
