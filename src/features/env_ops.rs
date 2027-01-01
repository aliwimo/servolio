use crate::entities::{EnvEditorMode, EnvEntry, EnvFileMeta, EnvFileStatus, Machine};
use crate::shared::ssh::{
    build_ssh_command, expand_tilde, read_machine_file, shell_escape, write_machine_file,
};
use std::path::Path;
use std::process::Command;
use std::time::SystemTime;
use uuid::Uuid;

/// Heuristic to detect whether an environment variable key likely holds a secret.
pub fn is_secret_key(key: &str) -> bool {
    let upper = key.to_uppercase();
    const PATTERNS: &[&str] = &[
        "SECRET",
        "PASSWORD",
        "PASSWD",
        "TOKEN",
        "API_KEY",
        "APIKEY",
        "PRIVATE_KEY",
        "ACCESS_KEY",
        "AUTH_KEY",
        "DATABASE_URL",
        "DB_URL",
        "DB_PASS",
        "CREDENTIAL",
        "DSN",
        "SIGNING_KEY",
        "ENCRYPTION_KEY",
        "CLIENT_SECRET",
        "JWT",
    ];
    PATTERNS.iter().any(|p| upper.contains(p))
}

/// Parses raw `.env` file content into structured key-value entries.
pub fn parse_env_content(content: &str) -> Vec<EnvEntry> {
    let mut entries = Vec::new();
    for raw_line in content.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let line = trimmed.strip_prefix("export ").unwrap_or(trimmed).trim();
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim().to_string();
        if key.is_empty() {
            continue;
        }
        let value = unquote_env_value(v.trim());
        let is_secret = is_secret_key(&key);
        entries.push(EnvEntry {
            id: Uuid::new_v4().to_string(),
            key,
            value,
            is_secret,
        });
    }
    entries
}

fn unquote_env_value(raw: &str) -> String {
    if raw.len() >= 2 {
        if (raw.starts_with('"') && raw.ends_with('"'))
            || (raw.starts_with('\'') && raw.ends_with('\''))
        {
            return raw[1..raw.len() - 1].to_string();
        }
    }
    raw.to_string()
}

/// Serializes structured `EnvEntry` rows into `.env` file text.
pub fn serialize_env_entries(entries: &[EnvEntry]) -> String {
    let mut out = String::new();
    for entry in entries {
        let key = entry.key.trim();
        if key.is_empty() {
            continue;
        }
        let val = &entry.value;
        let needs_quotes = val.contains(' ')
            || val.contains('#')
            || val.contains('\t')
            || val.contains('"')
            || val.contains('\'');
        if needs_quotes {
            let escaped = val.replace('\\', "\\\\").replace('"', "\\\"");
            out.push_str(&format!("{}=\"{}\"\n", key, escaped));
        } else {
            out.push_str(&format!("{}={}\n", key, val));
        }
    }
    out
}

/// Validates a new `.env` filename (e.g., `.env`, `.env.local`, `.env.staging`).
pub fn validate_env_filename(raw: &str) -> Result<String, String> {
    let name = raw.trim();
    if name.is_empty() {
        return Err("Filename cannot be empty.".to_string());
    }
    if name.contains('/') || name.contains('\\') || name.contains("..") {
        return Err("Filename must not contain path separators.".to_string());
    }
    if name != ".env" && !name.starts_with(".env.") {
        return Err("Filename must be '.env' or start with '.env.' (e.g. .env.local).".to_string());
    }
    if name == ".env." {
        return Err("Please provide a suffix after '.env.' (e.g. .env.local).".to_string());
    }
    Ok(name.to_string())
}

/// Formats elapsed seconds into a compact relative time string (`just now`, `12m ago`, `2h ago`, `3d ago`).
pub fn format_relative_time(secs: u64) -> String {
    if secs < 60 {
        "just now".to_string()
    } else if secs < 3600 {
        format!("{}m ago", secs / 60)
    } else if secs < 86400 {
        format!("{}h ago", secs / 3600)
    } else {
        format!("{}d ago", secs / 86400)
    }
}

fn env_sort_priority(filename: &str) -> (u8, String) {
    let rank = match filename {
        ".env.local" => 0,
        ".env" => 1,
        ".env.development" | ".env.development.local" => 2,
        ".env.production" | ".env.production.local" => 3,
        ".env.staging" | ".env.staging.local" => 4,
        ".env.test" | ".env.test.local" => 5,
        ".env.example" | ".env.sample" | ".env.template" => 6,
        _ => 7,
    };
    (rank, filename.to_string())
}

fn is_template_filename(filename: &str) -> bool {
    let lower = filename.to_lowercase();
    lower.ends_with(".example") || lower.ends_with(".sample") || lower.ends_with(".template")
}

fn is_sensitive_filename(filename: &str) -> bool {
    let lower = filename.to_lowercase();
    lower.contains("prod") || lower.contains("secret") || lower.contains("live")
}

fn count_env_vars(content: &str) -> usize {
    parse_env_content(content).len()
}

/// Lists all `.env` / `.env.*` files in `project_path` on either a local or remote machine.
pub fn list_env_files(machine: &Machine, project_path: &str) -> Result<Vec<EnvFileMeta>, String> {
    if machine.is_local() {
        list_local_env_files(project_path)
    } else {
        list_remote_env_files(machine, project_path)
    }
}

fn list_local_env_files(project_path: &str) -> Result<Vec<EnvFileMeta>, String> {
    let expanded = expand_tilde(project_path.trim());
    let dir = Path::new(&expanded);
    if !dir.is_dir() {
        return Err(format!("Project directory does not exist: {}", expanded));
    }

    let mut files = Vec::new();
    let entries = std::fs::read_dir(dir).map_err(|e| e.to_string())?;
    let now = SystemTime::now();

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name_os) = path.file_name() else {
            continue;
        };
        let filename = name_os.to_string_lossy().to_string();
        if filename != ".env" && !filename.starts_with(".env.") {
            continue;
        }

        let content = std::fs::read_to_string(&path).unwrap_or_default();
        let variable_count = count_env_vars(&content);
        let modified_secs_ago = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| now.duration_since(t).ok())
            .map(|d| d.as_secs());

        let status = detect_local_env_status(dir, &filename);
        let is_sensitive = is_sensitive_filename(&filename);

        files.push(EnvFileMeta {
            filename,
            full_path: path.to_string_lossy().to_string(),
            variable_count,
            status,
            is_active: false,
            is_sensitive,
            modified_secs_ago,
        });
    }

    finalize_env_list(&mut files);
    Ok(files)
}

fn detect_local_env_status(dir: &Path, filename: &str) -> EnvFileStatus {
    if is_template_filename(filename) {
        return EnvFileStatus::Template;
    }
    if let Ok(out) = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["check-ignore", "-q", filename])
        .status()
    {
        if out.success() {
            return EnvFileStatus::Gitignored;
        }
    }
    if let Ok(out) = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["ls-files", "--error-unmatch", filename])
        .output()
    {
        if out.status.success() {
            return EnvFileStatus::Committed;
        }
    }
    EnvFileStatus::Untracked
}

fn list_remote_env_files(machine: &Machine, project_path: &str) -> Result<Vec<EnvFileMeta>, String> {
    let p = project_path.trim();
    let script = format!(
        "cd {p} 2>/dev/null || exit 1; \
         now=$(date +%s); \
         for f in .env .env.*; do \
           [ -f \"$f\" ] || continue; \
           cnt=$(grep -Ec '^[[:space:]]*(export[[:space:]]+)?[A-Za-z_][A-Za-z0-9_]*=' \"$f\" 2>/dev/null || echo 0); \
           mtime=$(stat -c %Y \"$f\" 2>/dev/null || stat -f %m \"$f\" 2>/dev/null || echo 0); \
           if git check-ignore -q \"$f\" 2>/dev/null; then st=gitignored; \
           elif git ls-files --error-unmatch \"$f\" >/dev/null 2>&1; then st=committed; \
           else st=untracked; fi; \
           printf '%s\\t%s\\t%s\\t%s\\t%s\\n' \"$f\" \"$cnt\" \"$mtime\" \"$now\" \"$st\"; \
         done",
        p = shell_escape(p)
    );
    let (mut cmd, _guard) = build_ssh_command(machine, &script)?;
    let out = cmd.output().map_err(|e| format!("SSH error: {}", e))?;
    if !out.status.success() {
        return Err(format!("Failed to list .env files in {}", p));
    }

    let mut files = Vec::new();
    let base = p.trim_end_matches('/');
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 5 {
            continue;
        }
        let filename = parts[0].to_string();
        let variable_count = parts[1].trim().parse::<usize>().unwrap_or(0);
        let mtime = parts[2].trim().parse::<u64>().unwrap_or(0);
        let now = parts[3].trim().parse::<u64>().unwrap_or(0);
        let modified_secs_ago = if mtime > 0 && now >= mtime {
            Some(now - mtime)
        } else {
            None
        };
        let status = if is_template_filename(&filename) {
            EnvFileStatus::Template
        } else {
            match parts[4].trim() {
                "gitignored" => EnvFileStatus::Gitignored,
                "committed" => EnvFileStatus::Committed,
                _ => EnvFileStatus::Untracked,
            }
        };

        files.push(EnvFileMeta {
            is_sensitive: is_sensitive_filename(&filename),
            full_path: format!("{}/{}", base, filename),
            filename,
            variable_count,
            status,
            is_active: false,
            modified_secs_ago,
        });
    }

    finalize_env_list(&mut files);
    Ok(files)
}

fn finalize_env_list(files: &mut Vec<EnvFileMeta>) {
    files.sort_by_key(|f| env_sort_priority(&f.filename));
    // Mark `.env.local` as Active if present, otherwise `.env`.
    if let Some(f) = files.iter_mut().find(|f| f.filename == ".env.local") {
        f.is_active = true;
    } else if let Some(f) = files.iter_mut().find(|f| f.filename == ".env") {
        f.is_active = true;
    }
}

pub fn read_env_file(machine: &Machine, path: &str) -> Result<String, String> {
    read_machine_file(machine, path)
}

pub fn write_env_file(machine: &Machine, path: &str, content: &str) -> Result<(), String> {
    write_machine_file(machine, path, content)
}

pub fn create_env_file(
    machine: &Machine,
    project_path: &str,
    raw_filename: &str,
    initial_content: &str,
) -> Result<String, String> {
    let filename = validate_env_filename(raw_filename)?;
    let full_path = if machine.is_local() {
        let expanded = expand_tilde(project_path.trim());
        let p = Path::new(&expanded).join(&filename);
        if p.exists() {
            return Err(format!("{} already exists in this project.", filename));
        }
        p.to_string_lossy().to_string()
    } else {
        format!("{}/{}", project_path.trim().trim_end_matches('/'), filename)
    };
    write_machine_file(machine, &full_path, initial_content)?;
    Ok(full_path)
}

#[allow(dead_code)]
pub fn _keep_mode_used(_m: EnvEditorMode) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_and_serialize_env() {
        let raw = r#"
# Database config
NEXT_PUBLIC_APP_URL=http://minima.test:3000
export NEXTAUTH_SECRET="super-secret-value"
EMPTY_VAL=
QUOTED_SPACES="hello world"
REDIS_URL='redis://127.0.0.1:6379'
"#;
        let entries = parse_env_content(raw);
        assert_eq!(entries.len(), 5);
        assert_eq!(entries[0].key, "NEXT_PUBLIC_APP_URL");
        assert_eq!(entries[0].value, "http://minima.test:3000");
        assert!(!entries[0].is_secret);

        assert_eq!(entries[1].key, "NEXTAUTH_SECRET");
        assert_eq!(entries[1].value, "super-secret-value");
        assert!(entries[1].is_secret);

        assert_eq!(entries[3].key, "QUOTED_SPACES");
        assert_eq!(entries[3].value, "hello world");

        let serialized = serialize_env_entries(&entries);
        assert!(serialized.contains("NEXT_PUBLIC_APP_URL=http://minima.test:3000\n"));
        assert!(serialized.contains("QUOTED_SPACES=\"hello world\"\n"));
    }

    #[test]
    fn test_secret_key_detection() {
        assert!(is_secret_key("NEXTAUTH_SECRET"));
        assert!(is_secret_key("DATABASE_URL"));
        assert!(is_secret_key("STRIPE_SECRET_KEY"));
        assert!(is_secret_key("RESEND_API_KEY"));
        assert!(!is_secret_key("NEXT_PUBLIC_APP_URL"));
        assert!(!is_secret_key("REDIS_URL"));
        assert!(!is_secret_key("LOG_LEVEL"));
    }

    #[test]
    fn test_validate_env_filename() {
        assert!(validate_env_filename(".env").is_ok());
        assert!(validate_env_filename(".env.local").is_ok());
        assert!(validate_env_filename(".env.staging").is_ok());
        assert!(validate_env_filename("").is_err());
        assert!(validate_env_filename(".env.").is_err());
        assert!(validate_env_filename("foo.env").is_err());
        assert!(validate_env_filename("../.env").is_err());
    }
}
