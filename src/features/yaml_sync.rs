use crate::entities::{Application, CommandItem, CommandScope, Machine};
use crate::shared::ssh::{read_machine_file, write_machine_file};
use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlCommandEntry {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shell: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_secs: Option<u64>,
    #[serde(default)]
    pub require_confirmation: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct YamlCommandsWrapper {
    commands: Vec<YamlCommandEntry>,
}

const CANDIDATE_YAML_PATHS: [&str; 3] = [".servolio/commands.yaml", "servolio.yaml", ".servolio.yaml"];

/// Resolves the active YAML file path for a project (checking candidates, defaulting to `.servolio/commands.yaml`).
pub fn resolve_yaml_path(machine: &Machine, app: &Application) -> (String, Option<String>) {
    for rel in CANDIDATE_YAML_PATHS {
        let full = format!("{}/{}", app.path.trim_end_matches('/'), rel);
        if let Ok(content) = read_machine_file(machine, &full) {
            return (full, Some(content));
        }
    }
    (
        format!("{}/.servolio/commands.yaml", app.path.trim_end_matches('/')),
        None,
    )
}

/// Parses YAML supporting both `{ commands: [...] }` and root sequence `[...]`.
pub fn parse_yaml_commands(
    yaml_text: &str,
    machine_id: &str,
    app: &Application,
) -> Result<Vec<CommandItem>, String> {
    let trimmed = yaml_text.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let entries: Vec<YamlCommandEntry> =
        if let Ok(wrapper) = serde_yaml::from_str::<YamlCommandsWrapper>(trimmed) {
            wrapper.commands
        } else {
            serde_yaml::from_str::<Vec<YamlCommandEntry>>(trimmed)
                .map_err(|e| format!("Invalid YAML format: {}", e))?
        };

    let servolio_dir = format!("{}/.servolio", app.path.trim_end_matches('/'));
    let now = Utc::now().to_rfc3339();

    Ok(entries
        .into_iter()
        .map(|entry| {
            let cmd_text = if let Some(sh) = entry.shell.or(entry.command) {
                sh
            } else if let Some(ref script) = entry.script {
                let resolved = if script.starts_with('/') || script.starts_with("~/") {
                    script.clone()
                } else {
                    format!("{}/{}", servolio_dir, script.trim_start_matches("./"))
                };
                format!("sh {}", resolved)
            } else {
                String::new()
            };

            CommandItem {
                id: format!("yaml:{}:{}", app.id, entry.name),
                name: entry.name,
                command: cmd_text,
                description: entry.description,
                scope: CommandScope::Project,
                machine_id: Some(machine_id.to_string()),
                application_id: Some(app.id.clone()),
                working_dir: entry.working_dir.or_else(|| Some(app.path.clone())),
                timeout_secs: entry.timeout_secs,
                require_confirmation: entry.require_confirmation,
                tags: entry.tags,
                from_yaml: true,
                script_path: entry.script,
                created_at: now.clone(),
            }
        })
        .collect())
}

/// Serializes project commands to `.servolio/commands.yaml` on local or remote machine.
pub fn write_project_yaml(
    machine: &Machine,
    app: &Application,
    commands: &[CommandItem],
) -> Result<String, String> {
    let entries: Vec<YamlCommandEntry> = commands
        .iter()
        .filter(|c| c.application_id.as_deref() == Some(&app.id))
        .map(|c| YamlCommandEntry {
            name: c.name.clone(),
            shell: if c.script_path.is_some() {
                None
            } else {
                Some(c.command.clone())
            },
            command: None,
            script: c.script_path.clone(),
            description: c.description.clone(),
            working_dir: c
                .working_dir
                .clone()
                .filter(|w| w != &app.path),
            timeout_secs: c.timeout_secs,
            require_confirmation: c.require_confirmation,
            tags: c.tags.clone(),
        })
        .collect();

    let wrapper = YamlCommandsWrapper { commands: entries };
    let yaml = serde_yaml::to_string(&wrapper).map_err(|e| e.to_string())?;
    let (target_path, _) = resolve_yaml_path(machine, app);
    write_machine_file(machine, &target_path, &yaml)?;
    Ok(target_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::ProjectType;

    fn dummy_app() -> Application {
        Application {
            id: "app-1".to_string(),
            machine_id: "local-host".to_string(),
            name: "demo".to_string(),
            path: "/tmp/demo".to_string(),
            project_type: ProjectType::Rust,
            color_index: 0,
            icon_index: 0,
            created_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn parses_wrapped_and_sequence_yaml() {
        let app = dummy_app();
        let wrapped = r#"
commands:
  - name: Build
    shell: cargo build
    tags: [rust, build]
  - name: Deploy
    script: deploy.sh
"#;
        let cmds = parse_yaml_commands(wrapped, "local-host", &app).unwrap();
        assert_eq!(cmds.len(), 2);
        assert_eq!(cmds[0].command, "cargo build");
        assert_eq!(cmds[0].tags, vec!["rust", "build"]);
        assert_eq!(cmds[1].command, "sh /tmp/demo/.servolio/deploy.sh");

        let seq = r#"
- name: Test
  shell: cargo test
"#;
        let cmds_seq = parse_yaml_commands(seq, "local-host", &app).unwrap();
        assert_eq!(cmds_seq.len(), 1);
        assert_eq!(cmds_seq[0].name, "Test");
    }
}
