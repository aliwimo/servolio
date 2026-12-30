use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MachineKind {
    Local,
    Remote,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MachineStatus {
    Online,
    Offline,
    Connecting,
    Error(String),
}

impl MachineStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Online => "online",
            Self::Offline => "offline",
            Self::Connecting => "connecting",
            Self::Error(_) => "error",
        }
    }

    pub fn is_online(&self) -> bool {
        matches!(self, Self::Online)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthType {
    Key,
    Password,
}

impl AuthType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Key => "key",
            Self::Password => "password",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "password" => Self::Password,
            _ => Self::Key,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineMetrics {
    pub hostname: String,
    pub os: String,
    pub arch: String,
    pub cpu_cores: u32,
    pub uptime_display: String,
    pub total_memory_mb: u64,
    pub used_memory_mb: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Machine {
    pub id: String,
    pub name: String,
    pub kind: MachineKind,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth_type: AuthType,
    pub identity_file: Option<String>,
    pub password: Option<String>,
    pub status: MachineStatus,
    pub metrics: Option<MachineMetrics>,
    pub created_at: String,
}

impl Machine {
    pub fn is_local(&self) -> bool {
        self.kind == MachineKind::Local
    }

    pub fn display_target(&self) -> String {
        if self.is_local() {
            "local".to_string()
        } else {
            format!("{}@{}:{}", self.username, self.host, self.port)
        }
    }
}
