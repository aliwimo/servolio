use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutionStatus {
    Running,
    Success,
    Failed,
    Stopped,
    Timeout,
    Error,
}

impl ExecutionStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Success => "success",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
            Self::Timeout => "timeout",
            Self::Error => "error",
        }
    }

    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running)
    }
}

#[derive(Debug, Clone)]
pub struct OutputLine {
    pub is_stderr: bool,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct Execution {
    pub id: String,
    pub command_id: Option<String>,
    pub command_name: String,
    pub command_text: String,
    pub machine_id: String,
    pub machine_name: String,
    pub application_id: Option<String>,
    pub working_dir: String,
    pub status: ExecutionStatus,
    pub exit_code: Option<i32>,
    pub duration_ms: Option<u64>,
    pub lines: Vec<OutputLine>,
    pub pid: Option<u32>,
}

impl Execution {
    pub fn combined_output(&self) -> String {
        self.lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }
}
