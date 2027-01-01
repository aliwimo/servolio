use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MachineOverviewTab {
    #[default]
    Projects,
    Commands,
    Workflows,
    Ports,
    Services,
}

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
            Self::Online => "Online",
            Self::Offline => "Offline",
            Self::Connecting => "Connecting",
            Self::Error(_) => "Error",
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

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MachineMetrics {
    pub hostname: String,
    pub os: String,
    pub arch: String,
    pub cpu_cores: u32,
    pub uptime_display: String,
    pub total_memory_mb: u64,
    pub used_memory_mb: u64,
    pub cached_memory_mb: u64,
    pub cpu_usage_pct: u32,
    pub load_avg: String,
    pub disk_total_gb: u64,
    pub disk_used_gb: u64,
    pub disk_fs_label: String,
    pub net_rx_bytes_per_sec: u64,
    pub net_tx_bytes_per_sec: u64,
    pub net_iface: String,
    pub net_ip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenPortEntry {
    pub machine_id: String,
    pub machine_name: String,
    pub port: u16,
    pub protocol: String,
    pub bind_address: String,
    pub process_name: String,
    pub pid: Option<u32>,
    pub command_line: String,
    pub tag: Option<String>,
    pub is_public: bool,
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
