use crate::entities::{Machine, ProjectType};
use crate::shared::ssh::{build_ssh_command, expand_tilde, shell_escape};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct InspectedProject {
    pub name: String,
    pub path: String,
    pub project_type: ProjectType,
}

/// Detects project stack based on marker files in a local directory.
pub fn detect_local_project_type(dir: &Path) -> ProjectType {
    if dir.join("artisan").exists() {
        return ProjectType::Laravel;
    }
    if dir.join("pubspec.yaml").exists() {
        return ProjectType::Flutter;
    }
    if dir.join("Cargo.toml").exists() {
        return ProjectType::Rust;
    }
    if dir.join("docker-compose.yml").exists()
        || dir.join("docker-compose.yaml").exists()
        || dir.join("compose.yml").exists()
        || dir.join("compose.yaml").exists()
    {
        return ProjectType::Docker;
    }
    if dir.join("next.config.js").exists()
        || dir.join("next.config.mjs").exists()
        || dir.join("next.config.ts").exists()
    {
        return ProjectType::NextJs;
    }
    if dir.join("package.json").exists() {
        return ProjectType::Node;
    }
    ProjectType::Generic
}

pub fn inspect_project_path(machine: &Machine, raw_path: &str) -> Result<InspectedProject, String> {
    if machine.is_local() {
        let expanded = expand_tilde(raw_path.trim());
        let path = Path::new(&expanded);
        if !path.exists() || !path.is_dir() {
            return Err(format!("Directory does not exist: {}", expanded));
        }
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| expanded.clone());
        let project_type = detect_local_project_type(path);
        Ok(InspectedProject {
            name,
            path: expanded,
            project_type,
        })
    } else {
        let p = raw_path.trim();
        let script = format!(
            "if [ ! -d {p} ]; then exit 1; fi; \
             if [ -f {p}/artisan ]; then t=laravel; \
             elif [ -f {p}/pubspec.yaml ]; then t=flutter; \
             elif [ -f {p}/Cargo.toml ]; then t=rust; \
             elif [ -f {p}/docker-compose.yml ] || [ -f {p}/docker-compose.yaml ] || [ -f {p}/compose.yml ] || [ -f {p}/compose.yaml ]; then t=docker; \
             elif [ -f {p}/next.config.js ] || [ -f {p}/next.config.mjs ] || [ -f {p}/next.config.ts ]; then t=nextjs; \
             elif [ -f {p}/package.json ]; then t=node; \
             else t=generic; fi; \
             if [ -f {p}/.servolio/commands.yaml ] || [ -f {p}/servolio.yaml ] || [ -f {p}/.servolio.yaml ]; then y=1; else y=0; fi; \
             printf '%s\\n%s\\n' \"$t\" \"$y\"",
            p = shell_escape(p)
        );
        let (mut cmd, _guard) = build_ssh_command(machine, &script)?;
        let out = cmd.output().map_err(|e| format!("SSH error: {}", e))?;
        if !out.status.success() {
            return Err(format!("Remote directory not found: {}", p));
        }
        let stdout = String::from_utf8_lossy(&out.stdout);
        let mut lines = stdout.lines();
        let pt = ProjectType::from_str(lines.next().unwrap_or("generic"));
        let name = Path::new(p)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| p.to_string());
        Ok(InspectedProject {
            name,
            path: p.to_string(),
            project_type: pt,
        })
    }
}

/// Discovers recognizable project subdirectories inside `parent_dir`.
pub fn discover_applications(
    machine: &Machine,
    parent_dir: &str,
) -> Result<Vec<InspectedProject>, String> {
    if machine.is_local() {
        let expanded = expand_tilde(parent_dir.trim());
        let root = Path::new(&expanded);
        if !root.is_dir() {
            return Err(format!("Not a directory: {}", expanded));
        }
        let mut results = Vec::new();
        let entries = std::fs::read_dir(root).map_err(|e| e.to_string())?;
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                let name = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                if name.starts_with('.') {
                    continue;
                }
                let pt = detect_local_project_type(&p);
                let has_yaml = p.join(".servolio/commands.yaml").exists()
                    || p.join("servolio.yaml").exists()
                    || p.join(".servolio.yaml").exists();
                if pt != ProjectType::Generic || has_yaml {
                    results.push(InspectedProject {
                        name,
                        path: p.to_string_lossy().to_string(),
                        project_type: pt,
                    });
                }
            }
        }
        results.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(results)
    } else {
        let p = parent_dir.trim();
        let script = format!(
            "for d in {p}/*/; do \
               [ -d \"$d\" ] || continue; \
               d=${{d%/}}; \
               if [ -f \"$d/artisan\" ]; then t=laravel; \
               elif [ -f \"$d/pubspec.yaml\" ]; then t=flutter; \
               elif [ -f \"$d/Cargo.toml\" ]; then t=rust; \
               elif [ -f \"$d/docker-compose.yml\" ] || [ -f \"$d/docker-compose.yaml\" ] || [ -f \"$d/compose.yml\" ] || [ -f \"$d/compose.yaml\" ]; then t=docker; \
               elif [ -f \"$d/next.config.js\" ] || [ -f \"$d/next.config.mjs\" ] || [ -f \"$d/next.config.ts\" ]; then t=nextjs; \
               elif [ -f \"$d/package.json\" ]; then t=node; \
               else continue; fi; \
               printf '%s\\t%s\\n' \"$d\" \"$t\"; \
             done",
            p = shell_escape(p)
        );
        let (mut cmd, _guard) = build_ssh_command(machine, &script)?;
        let out = cmd.output().map_err(|e| format!("SSH error: {}", e))?;
        if !out.status.success() {
            return Err("Failed to scan remote directory".to_string());
        }
        let mut results = Vec::new();
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let mut parts = line.splitn(2, '\t');
            if let (Some(path), Some(kind)) = (parts.next(), parts.next()) {
                let name = Path::new(path)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.to_string());
                results.push(InspectedProject {
                    name,
                    path: path.to_string(),
                    project_type: ProjectType::from_str(kind),
                });
            }
        }
        Ok(results)
    }
}
