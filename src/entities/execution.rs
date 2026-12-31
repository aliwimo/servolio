use chrono::{DateTime, Utc};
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
            Self::Running => "Running",
            Self::Success => "Completed",
            Self::Failed => "Failed",
            Self::Stopped => "Stopped",
            Self::Timeout => "Timeout",
            Self::Error => "Error",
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
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

impl Execution {
    pub fn combined_output(&self) -> String {
        self.lines
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Formats elapsed running duration as `MM:SS` (e.g. `00:14`).
    pub fn elapsed_mm_ss(&self) -> String {
        let secs = if let Some(ms) = self.duration_ms {
            ms / 1000
        } else {
            let delta = Utc::now().signed_duration_since(self.started_at);
            delta.num_seconds().max(0) as u64
        };
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }

    /// Formats relative completion timestamp (e.g. `just now`, `18s ago`, `2m ago`).
    pub fn finished_ago_label(&self) -> String {
        let Some(done) = self.finished_at else {
            return self.elapsed_mm_ss();
        };
        let secs = Utc::now().signed_duration_since(done).num_seconds().max(0);
        if secs < 5 {
            "just now".to_string()
        } else if secs < 60 {
            format!("{}s ago", secs)
        } else if secs < 3600 {
            format!("{}m ago", secs / 60)
        } else {
            format!("{}h ago", secs / 3600)
        }
    }
}
