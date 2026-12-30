use gpui_kit::assets::IconName;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectType {
    Laravel,
    Flutter,
    Rust,
    Docker,
    NextJs,
    Node,
    Generic,
}

impl ProjectType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Laravel => "laravel",
            Self::Flutter => "flutter",
            Self::Rust => "rust",
            Self::Docker => "docker",
            Self::NextJs => "nextjs",
            Self::Node => "node",
            Self::Generic => "generic",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "laravel" => Self::Laravel,
            "flutter" => Self::Flutter,
            "rust" => Self::Rust,
            "docker" => Self::Docker,
            "nextjs" => Self::NextJs,
            "node" => Self::Node,
            _ => Self::Generic,
        }
    }

    pub fn all() -> &'static [ProjectType] {
        &[
            Self::Laravel,
            Self::Flutter,
            Self::Rust,
            Self::Docker,
            Self::NextJs,
            Self::Node,
            Self::Generic,
        ]
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorPreset {
    pub hex: u32,
}

/// 18 color presets for project card customization.
pub const COLOR_PRESETS: [ColorPreset; 18] = [
    ColorPreset { hex: 0x64748b },
    ColorPreset { hex: 0x71717a },
    ColorPreset { hex: 0xef4444 },
    ColorPreset { hex: 0xf97316 },
    ColorPreset { hex: 0xf59e0b },
    ColorPreset { hex: 0xeab308 },
    ColorPreset { hex: 0x84cc16 },
    ColorPreset { hex: 0x22c55e },
    ColorPreset { hex: 0x10b981 },
    ColorPreset { hex: 0x14b8a6 },
    ColorPreset { hex: 0x06b6d4 },
    ColorPreset { hex: 0x0ea5e9 },
    ColorPreset { hex: 0x3b82f6 },
    ColorPreset { hex: 0x6366f1 },
    ColorPreset { hex: 0x8b5cf6 },
    ColorPreset { hex: 0xa855f7 },
    ColorPreset { hex: 0xd946ef },
    ColorPreset { hex: 0xec4899 },
];

#[derive(Debug, Clone, Copy)]
pub struct ProjectIconItem {
    pub icon: IconName,
}

/// 32 icons for project card customization (all verified to exist in `gpui_kit::assets::Assets`).
pub const PROJECT_ICONS: [ProjectIconItem; 32] = [
    ProjectIconItem { icon: IconName::Folder },
    ProjectIconItem { icon: IconName::FolderOpen },
    ProjectIconItem { icon: IconName::SquareTerminal },
    ProjectIconItem { icon: IconName::Globe },
    ProjectIconItem { icon: IconName::Cpu },
    ProjectIconItem { icon: IconName::HardDrive },
    ProjectIconItem { icon: IconName::MemoryStick },
    ProjectIconItem { icon: IconName::Network },
    ProjectIconItem { icon: IconName::Settings },
    ProjectIconItem { icon: IconName::Settings2 },
    ProjectIconItem { icon: IconName::Star },
    ProjectIconItem { icon: IconName::LayoutDashboard },
    ProjectIconItem { icon: IconName::FileText },
    ProjectIconItem { icon: IconName::File },
    ProjectIconItem { icon: IconName::BookOpen },
    ProjectIconItem { icon: IconName::Bot },
    ProjectIconItem { icon: IconName::Building2 },
    ProjectIconItem { icon: IconName::Calendar },
    ProjectIconItem { icon: IconName::ChartPie },
    ProjectIconItem { icon: IconName::Github },
    ProjectIconItem { icon: IconName::Heart },
    ProjectIconItem { icon: IconName::Inbox },
    ProjectIconItem { icon: IconName::Inspector },
    ProjectIconItem { icon: IconName::Map },
    ProjectIconItem { icon: IconName::Palette },
    ProjectIconItem { icon: IconName::Play },
    ProjectIconItem { icon: IconName::Search },
    ProjectIconItem { icon: IconName::User },
    ProjectIconItem { icon: IconName::Bell },
    ProjectIconItem { icon: IconName::Moon },
    ProjectIconItem { icon: IconName::Sun },
    ProjectIconItem { icon: IconName::Frame },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Application {
    pub id: String,
    pub machine_id: String,
    pub name: String,
    pub path: String,
    pub project_type: ProjectType,
    pub color_index: usize,
    pub icon_index: usize,
    pub created_at: String,
}

impl Application {
    pub fn color(&self) -> ColorPreset {
        COLOR_PRESETS[self.color_index % COLOR_PRESETS.len()]
    }

    pub fn icon(&self) -> IconName {
        PROJECT_ICONS[self.icon_index % PROJECT_ICONS.len()].icon.clone()
    }

    /// Format path with `~` for the user's home directory when applicable.
    pub fn display_path(&self) -> String {
        if let Some(home) = dirs::home_dir() {
            let home_str = home.to_string_lossy();
            if self.path == home_str.as_ref() {
                return "~".to_string();
            }
            if let Some(rest) = self.path.strip_prefix(home_str.as_ref()) {
                if rest.starts_with('/') || rest.starts_with('\\') {
                    return format!("~{}", rest);
                }
            }
        }
        self.path.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::AssetSource;

    #[test]
    fn test_project_icons_exist_in_assets() {
        let available = gpui_kit::assets::Assets.list("icons").unwrap_or_default();
        println!("Available icons ({}): {:?}", available.len(), available);
        let mut missing = Vec::new();
        for (idx, item) in PROJECT_ICONS.iter().enumerate() {
            let path = item.icon.path();
            if crate::shared::assets::AppAssets.load(path.as_ref()).ok().flatten().is_none() {
                missing.push((idx, path));
            }
        }
        assert!(
            missing.is_empty(),
            "Missing icons in AppAssets: {:?}",
            missing
        );
    }
}
