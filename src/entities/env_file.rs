use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProjectDetailTab {
    #[default]
    Commands,
    Workflows,
    EnvFiles,
    Yaml,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EnvEditorMode {
    #[default]
    KeyValue,
    Raw,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnvFileStatus {
    Gitignored,
    Committed,
    Template,
    Untracked,
}

impl EnvFileStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Gitignored => "Gitignored",
            Self::Committed => "Committed",
            Self::Template => "Template",
            Self::Untracked => "Untracked",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvFileMeta {
    pub filename: String,
    pub full_path: String,
    pub variable_count: usize,
    pub status: EnvFileStatus,
    pub is_active: bool,
    pub is_sensitive: bool,
    pub modified_secs_ago: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvEntry {
    pub id: String,
    pub key: String,
    pub value: String,
    pub is_secret: bool,
}
