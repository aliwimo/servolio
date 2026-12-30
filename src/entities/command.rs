use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandScope {
    Global,
    Machine,
    Project,
}

impl CommandScope {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::Machine => "machine",
            Self::Project => "project",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "machine" => Self::Machine,
            "project" => Self::Project,
            _ => Self::Global,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandItem {
    pub id: String,
    pub name: String,
    pub command: String,
    pub description: Option<String>,
    pub scope: CommandScope,
    pub machine_id: Option<String>,
    pub application_id: Option<String>,
    pub working_dir: Option<String>,
    pub timeout_secs: Option<u64>,
    pub require_confirmation: bool,
    pub tags: Vec<String>,
    pub from_yaml: bool,
    pub script_path: Option<String>,
    pub created_at: String,
}
