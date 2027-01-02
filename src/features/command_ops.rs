use crate::entities::Machine;
use crate::shared::process::{ProcessEvent, ProcessHandle, spawn_streaming_command};
#[cfg(not(windows))]
use crate::shared::shell_env::resolved_local_path;
use crate::shared::ssh::{AskpassGuard, build_ssh_command, expand_tilde, shell_escape};
use std::process::Command;

pub struct StartedProcess {
    pub handle: ProcessHandle,
    pub rx: async_channel::Receiver<ProcessEvent>,
    pub _askpass_guard: Option<AskpassGuard>,
}

/// Starts a command asynchronously on either the local machine or a remote SSH machine,
/// streaming stdout/stderr line-by-line via `ProcessEvent`.
pub fn start_command(
    machine: &Machine,
    working_dir: &str,
    command_text: &str,
    timeout_secs: Option<u64>,
) -> Result<StartedProcess, String> {
    let (tx, rx) = async_channel::unbounded();
    let handle = ProcessHandle::new();

    if machine.is_local() {
        let dir = if working_dir.trim().is_empty() {
            dirs::home_dir()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| ".".to_string())
        } else {
            expand_tilde(working_dir.trim())
        };

        #[cfg(windows)]
        let mut cmd = {
            let mut c = Command::new("cmd");
            c.args(["/C", command_text]);
            c
        };

        #[cfg(not(windows))]
        let mut cmd = {
            let mut c = Command::new("sh");
            c.args(["-c", command_text]);
            c.env("PATH", resolved_local_path());
            c
        };

        if std::path::Path::new(&dir).is_dir() {
            cmd.current_dir(&dir);
        }

        spawn_streaming_command(cmd, timeout_secs, handle.clone(), tx);
        Ok(StartedProcess {
            handle,
            rx,
            _askpass_guard: None,
        })
    } else {
        let dir = if working_dir.trim().is_empty() {
            "~".to_string()
        } else {
            working_dir.trim().to_string()
        };
        let remote_cmd = if dir == "~" {
            command_text.to_string()
        } else {
            format!("cd {} && {}", shell_escape(&dir), command_text)
        };
        let (cmd, guard) = build_ssh_command(machine, &remote_cmd)?;
        spawn_streaming_command(cmd, timeout_secs, handle.clone(), tx);
        Ok(StartedProcess {
            handle,
            rx,
            _askpass_guard: Some(guard),
        })
    }
}
