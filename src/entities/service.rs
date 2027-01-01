use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServiceManager {
    Brew,
    Systemd,
    Manual,
    Custom,
    Unknown,
}

impl ServiceManager {
    pub fn from_str(s: &str) -> Self {
        match s {
            "brew" => Self::Brew,
            "systemd" => Self::Systemd,
            "manual" => Self::Manual,
            "custom" => Self::Custom,
            _ => Self::Unknown,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Brew => "brew",
            Self::Systemd => "systemd",
            Self::Manual => "manual",
            Self::Custom => "custom",
            Self::Unknown => "unknown",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Brew => "Homebrew",
            Self::Systemd => "systemd",
            Self::Manual => "Unmanaged",
            Self::Custom => "Custom",
            Self::Unknown => "Unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceAction {
    Start,
    Stop,
    Restart,
}

impl ServiceAction {
    pub fn verb(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Restart => "restart",
        }
    }

    pub fn progress_label(&self) -> &'static str {
        match self {
            Self::Start => "Starting...",
            Self::Stop => "Stopping...",
            Self::Restart => "Restarting...",
        }
    }
}

/// A user-defined service attached to a machine, persisted in SQLite.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomService {
    pub id: String,
    pub machine_id: String,
    pub name: String,
    pub description: String,
    pub port: Option<u16>,
    pub manager: ServiceManager,
    /// Homebrew formula, systemd unit, or process match pattern for custom commands.
    pub unit: String,
    pub start_command: Option<String>,
    pub stop_command: Option<String>,
    pub restart_command: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceEntry {
    pub machine_id: String,
    pub machine_name: String,
    pub id: String,
    pub name: String,
    pub description: String,
    pub port: Option<u16>,
    pub installed: bool,
    pub running: bool,
    pub manager: ServiceManager,
    pub unit: String,
    pub custom_id: Option<String>,
    pub start_command: Option<String>,
    pub stop_command: Option<String>,
    pub restart_command: Option<String>,
}

impl ServiceEntry {
    pub fn key(&self) -> String {
        format!("{}:{}", self.machine_id, self.id)
    }

    pub fn is_custom(&self) -> bool {
        self.custom_id.is_some()
    }

    pub fn can_toggle(&self) -> bool {
        self.installed
            && matches!(
                self.manager,
                ServiceManager::Brew | ServiceManager::Systemd | ServiceManager::Custom
            )
    }

    pub fn can_restart(&self) -> bool {
        self.can_toggle()
    }
}
