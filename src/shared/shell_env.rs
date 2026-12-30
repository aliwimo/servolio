use std::collections::HashSet;
use std::process::Command;
use std::sync::OnceLock;

static RESOLVED_PATH: OnceLock<String> = OnceLock::new();

/// Resolves the user's interactive login shell PATH and merges common developer
/// tool directories (Homebrew, Volta, fnm, nvm, Cargo, ~/.local/bin).
pub fn resolved_local_path() -> &'static str {
    RESOLVED_PATH.get_or_init(|| {
        #[cfg(windows)]
        {
            std::env::var("PATH").unwrap_or_default()
        }
        #[cfg(not(windows))]
        {
            let mut entries: Vec<String> = Vec::new();
            let mut seen: HashSet<String> = HashSet::new();

            let mut push_path = |p: &str| {
                let trimmed = p.trim();
                if !trimmed.is_empty() && seen.insert(trimmed.to_string()) {
                    entries.push(trimmed.to_string());
                }
            };

            // 1. Try user's login shell PATH
            let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_string());
            if let Ok(output) = Command::new(&shell)
                .args(["-l", "-c", "printf '%s' \"$PATH\""])
                .output()
            {
                if output.status.success() {
                    let shell_path = String::from_utf8_lossy(&output.stdout);
                    for part in shell_path.split(':') {
                        push_path(part);
                    }
                }
            }

            // 2. Current process PATH
            if let Ok(cur) = std::env::var("PATH") {
                for part in cur.split(':') {
                    push_path(part);
                }
            }

            // 3. Common tool paths
            let common = ["/opt/homebrew/bin", "/opt/homebrew/sbin", "/usr/local/bin"];
            for p in common {
                push_path(p);
            }

            if let Some(home) = dirs::home_dir() {
                let home_str = home.to_string_lossy();
                let user_bins = [
                    format!("{}/.volta/bin", home_str),
                    format!("{}/.fnm/current/bin", home_str),
                    format!("{}/.nvm/current/bin", home_str),
                    format!("{}/.cargo/bin", home_str),
                    format!("{}/.local/bin", home_str),
                ];
                for p in &user_bins {
                    push_path(p);
                }
            }

            entries.join(":")
        }
    })
}
