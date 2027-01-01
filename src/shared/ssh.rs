use crate::entities::{AuthType, Machine};
use std::path::PathBuf;
use std::process::Command;

/// Expands `~` to the user's home directory.
pub fn expand_tilde(path: &str) -> String {
    if path == "~" {
        if let Some(home) = dirs::home_dir() {
            return home.to_string_lossy().to_string();
        }
    } else if let Some(rest) = path.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest).to_string_lossy().to_string();
        }
    }
    path.to_string()
}

/// Escapes a string for single-quoted POSIX shell usage.
pub fn shell_escape(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Guard that cleans up a temporary `SSH_ASKPASS` script when dropped.
pub struct AskpassGuard {
    pub path: Option<PathBuf>,
}

impl Drop for AskpassGuard {
    fn drop(&mut self) {
        if let Some(ref p) = self.path {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// Builds an `ssh` Command configured for either key-based or password auth.
pub fn build_ssh_command(machine: &Machine, remote_cmd: &str) -> Result<(Command, AskpassGuard), String> {
    let mut cmd = Command::new("ssh");
    cmd.args([
        "-o",
        "StrictHostKeyChecking=accept-new",
        "-o",
        "ConnectTimeout=10",
        "-o",
        "BatchMode=no",
        "-p",
        &machine.port.to_string(),
    ]);

    let mut guard = AskpassGuard { path: None };

    match machine.auth_type {
        AuthType::Key => {
            cmd.args(["-o", "IdentitiesOnly=yes"]);
            if let Some(ref id_file) = machine.identity_file {
                let trimmed = id_file.trim();
                if !trimmed.is_empty() {
                    cmd.arg("-i").arg(expand_tilde(trimmed));
                }
            }
        }
        AuthType::Password => {
            cmd.args(["-o", "PubkeyAuthentication=no"]);
            let password = machine.password.clone().unwrap_or_default();
            let askpass_path = create_askpass_script(&password)?;
            cmd.env("SSH_ASKPASS", &askpass_path);
            cmd.env("SSH_ASKPASS_REQUIRE", "force");
            cmd.env("DISPLAY", ":0");
            guard.path = Some(askpass_path);
        }
    }

    let target = format!("{}@{}", machine.username, machine.host);
    cmd.arg(target).arg(remote_cmd);
    Ok((cmd, guard))
}

fn create_askpass_script(password: &str) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir();
    let filename = format!("servolio-askpass-{}.sh", uuid::Uuid::new_v4());
    let path = dir.join(filename);
    let escaped = shell_escape(password);
    let script = format!("#!/bin/sh\nprintf '%s\\n' {}\n", escaped);
    std::fs::write(&path, script).map_err(|e| format!("Failed to write askpass script: {}", e))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))
            .map_err(|e| format!("Failed to chmod askpass script: {}", e))?;
    }

    Ok(path)
}

/// Reads a file from either a local or remote machine.
pub fn read_machine_file(machine: &Machine, path: &str) -> Result<String, String> {
    if machine.is_local() {
        let expanded = expand_tilde(path);
        std::fs::read_to_string(&expanded).map_err(|e| format!("Failed to read {}: {}", expanded, e))
    } else {
        let remote_cmd = format!("cat {}", shell_escape(path));
        let (mut cmd, _guard) = build_ssh_command(machine, &remote_cmd)?;
        let out = cmd.output().map_err(|e| format!("SSH error: {}", e))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).to_string())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }
}

/// Writes a file on either a local or remote machine, creating parent directories if needed.
pub fn write_machine_file(machine: &Machine, path: &str, content: &str) -> Result<(), String> {
    if machine.is_local() {
        let expanded = expand_tilde(path);
        let p = std::path::Path::new(&expanded);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {}", e))?;
        }
        std::fs::write(p, content).map_err(|e| format!("Failed to write {}: {}", expanded, e))
    } else {
        let parent = std::path::Path::new(path)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| ".".to_string());
        let remote_cmd = format!(
            "mkdir -p {} && cat > {}",
            shell_escape(&parent),
            shell_escape(path)
        );
        let (mut cmd, _guard) = build_ssh_command(machine, &remote_cmd)?;
        cmd.stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        let mut child = cmd.spawn().map_err(|e| format!("SSH spawn error: {}", e))?;
        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            stdin
                .write_all(content.as_bytes())
                .map_err(|e| format!("SSH write error: {}", e))?;
        }
        let out = child
            .wait_with_output()
            .map_err(|e| format!("SSH wait error: {}", e))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }
}

/// Lists filenames inside a directory on a local or remote machine (returns empty vec if directory does not exist).
pub fn list_machine_dir_files(machine: &Machine, dir_path: &str) -> Result<Vec<String>, String> {
    if machine.is_local() {
        let expanded = expand_tilde(dir_path);
        let p = std::path::Path::new(&expanded);
        if !p.exists() || !p.is_dir() {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        let entries = std::fs::read_dir(p)
            .map_err(|e| format!("Failed to read directory {}: {}", expanded, e))?;
        for entry in entries.flatten() {
            if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                if let Some(name) = entry.file_name().to_str() {
                    names.push(name.to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    } else {
        let remote_cmd = format!(
            "if [ -d {} ]; then ls -1A {}; fi",
            shell_escape(dir_path),
            shell_escape(dir_path)
        );
        let (mut cmd, _guard) = build_ssh_command(machine, &remote_cmd)?;
        let out = cmd.output().map_err(|e| format!("SSH error: {}", e))?;
        if out.status.success() {
            let mut names: Vec<String> = String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect();
            names.sort();
            Ok(names)
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }
}

/// Deletes a file on a local or remote machine.
pub fn delete_machine_file(machine: &Machine, path: &str) -> Result<(), String> {
    if machine.is_local() {
        let expanded = expand_tilde(path);
        if std::path::Path::new(&expanded).exists() {
            std::fs::remove_file(&expanded)
                .map_err(|e| format!("Failed to delete {}: {}", expanded, e))?;
        }
        Ok(())
    } else {
        let remote_cmd = format!("rm -f {}", shell_escape(path));
        let (mut cmd, _guard) = build_ssh_command(machine, &remote_cmd)?;
        let out = cmd.output().map_err(|e| format!("SSH error: {}", e))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }
}
