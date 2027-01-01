use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemePreference {
    Light,
    Dark,
    System,
}

impl ThemePreference {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::System => "System",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShortcutAction {
    CommandCenter,
    ToggleTerminal,
    OpenSettings,
    GoOverview,
    AddMachine,
}

impl ShortcutAction {
    pub fn label(&self) -> &'static str {
        match self {
            Self::CommandCenter => "Command Center",
            Self::ToggleTerminal => "Toggle Quick Terminal",
            Self::OpenSettings => "Open Settings",
            Self::GoOverview => "Go to Overview",
            Self::AddMachine => "Add Remote Machine",
        }
    }

    pub fn default_key(&self) -> &'static str {
        match self {
            Self::CommandCenter => "Mod+K",
            Self::ToggleTerminal => "Mod+J",
            Self::OpenSettings => "Mod+,",
            Self::GoOverview => "Mod+1",
            Self::AddMachine => "Mod+Shift+N",
        }
    }

    pub fn all() -> &'static [ShortcutAction] {
        &[
            Self::CommandCenter,
            Self::ToggleTerminal,
            Self::OpenSettings,
            Self::GoOverview,
            Self::AddMachine,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutBinding {
    pub action: ShortcutAction,
    pub binding: String,
}

/// How many Quick-Run Commands rows the overview shows.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuickRunLimit {
    #[default]
    Four,
    Six,
    Eight,
    All,
}

impl QuickRunLimit {
    pub fn label(self) -> &'static str {
        match self {
            Self::Four => "4 rows",
            Self::Six => "6 rows",
            Self::Eight => "8 rows",
            Self::All => "All rows",
        }
    }

    pub fn rows(self) -> Option<usize> {
        match self {
            Self::Four => Some(4),
            Self::Six => Some(6),
            Self::Eight => Some(8),
            Self::All => None,
        }
    }

    pub fn all() -> &'static [QuickRunLimit] {
        &[Self::Four, Self::Six, Self::Eight, Self::All]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: ThemePreference,
    pub default_ssh_port: u16,
    pub default_ssh_key: String,
    pub auto_connect_remote: bool,
    pub auto_open_terminal: bool,
    #[serde(default)]
    pub show_command_bar: bool,
    pub shortcuts: Vec<ShortcutBinding>,
    #[serde(default)]
    pub pinned_command_ids: Vec<String>,
    #[serde(default)]
    pub quick_run_pinned_only: bool,
    #[serde(default)]
    pub quick_run_limit: QuickRunLimit,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemePreference::System,
            default_ssh_port: 22,
            default_ssh_key: "~/.ssh/id_ed25519".to_string(),
            auto_connect_remote: false,
            auto_open_terminal: true,
            show_command_bar: false,
            pinned_command_ids: Vec::new(),
            quick_run_pinned_only: false,
            quick_run_limit: QuickRunLimit::default(),
            shortcuts: ShortcutAction::all()
                .iter()
                .map(|&action| ShortcutBinding {
                    action,
                    binding: action.default_key().to_string(),
                })
                .collect(),
        }
    }
}

impl AppSettings {
    pub fn shortcut_for(&self, action: ShortcutAction) -> String {
        self.shortcuts
            .iter()
            .find(|s| s.action == action)
            .map(|s| s.binding.clone())
            .unwrap_or_else(|| action.default_key().to_string())
    }

    pub fn set_shortcut(&mut self, action: ShortcutAction, binding: String) {
        if let Some(entry) = self.shortcuts.iter_mut().find(|s| s.action == action) {
            entry.binding = binding;
        } else {
            self.shortcuts.push(ShortcutBinding { action, binding });
        }
    }

    pub fn reset_shortcut(&mut self, action: ShortcutAction) {
        self.set_shortcut(action, action.default_key().to_string());
    }

    pub fn reset_all_shortcuts(&mut self) {
        self.shortcuts = ShortcutAction::all()
            .iter()
            .map(|&action| ShortcutBinding {
                action,
                binding: action.default_key().to_string(),
            })
            .collect();
    }
}
