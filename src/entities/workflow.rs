use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WorkflowScope {
    Project,
    Machine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OnFailurePolicy {
    #[default]
    Abort,
    Continue,
}

impl OnFailurePolicy {
    pub fn label(&self) -> &'static str {
        match self {
            OnFailurePolicy::Abort => "abort",
            OnFailurePolicy::Continue => "continue",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowStep {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
    #[serde(alias = "command", alias = "shell")]
    pub run: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_secs: Option<u64>,
    #[serde(default, rename = "on-failure", alias = "on_failure")]
    pub on_failure: OnFailurePolicy,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowDefinition {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub scope: WorkflowScope,
    pub machine_id: String,
    pub application_id: Option<String>,
    pub application_name: Option<String>,
    pub working_dir: Option<String>,
    pub env_file: Option<String>,
    pub schedule: Option<String>,
    pub file_path: String,
    pub display_path: String,
    pub steps: Vec<WorkflowStep>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkflowStepRunStatus {
    Pending,
    Running,
    Passed,
    Failed,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkflowRunStatus {
    Ready,
    Running {
        current_step: usize,
        total_steps: usize,
    },
    Passed,
    Failed {
        failed_step: usize,
        error: String,
    },
}

impl WorkflowRunStatus {
    pub fn is_running(&self) -> bool {
        matches!(self, WorkflowRunStatus::Running { .. })
    }
}

#[derive(Debug, Clone)]
pub struct WorkflowRunState {
    pub status: WorkflowRunStatus,
    pub last_run_at: Option<DateTime<Utc>>,
    pub last_execution_id: Option<String>,
    pub step_statuses: Vec<WorkflowStepRunStatus>,
}

impl Default for WorkflowRunState {
    fn default() -> Self {
        Self {
            status: WorkflowRunStatus::Ready,
            last_run_at: None,
            last_execution_id: None,
            step_statuses: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WorkflowEditorMode {
    #[default]
    Gui,
    Yaml,
}
