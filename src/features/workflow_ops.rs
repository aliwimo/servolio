use crate::entities::{
    Application, Machine, OnFailurePolicy, WorkflowDefinition, WorkflowScope, WorkflowStep,
};
use crate::shared::ssh::{
    delete_machine_file, expand_tilde, list_machine_dir_files, read_machine_file,
    write_machine_file,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct YamlWorkflowFile {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env_file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<String>,
    #[serde(default)]
    pub steps: Vec<WorkflowStep>,
}

/// Converts a workflow name into a safe `.yaml` filename (e.g. "Deploy minima-web" -> "deploy_minima_web.yaml").
pub fn slugify_workflow_filename(name: &str) -> String {
    let mut slug = String::new();
    let mut last_underscore = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_underscore = false;
        } else if !last_underscore && !slug.is_empty() {
            slug.push('_');
            last_underscore = true;
        }
    }
    let slug = slug.trim_end_matches('_');
    if slug.is_empty() {
        "workflow.yaml".to_string()
    } else {
        format!("{}.yaml", slug)
    }
}

/// Returns the `.servolio/workflows` directory for a machine (machine-based workflows).
pub fn machine_workflows_dir(machine: &Machine) -> String {
    if machine.is_local() {
        expand_tilde("~/.servolio/workflows")
    } else {
        "~/.servolio/workflows".to_string()
    }
}

/// Returns the `.servolio/workflows` directory for a project (project-based workflows).
pub fn project_workflows_dir(app: &Application) -> String {
    format!("{}/.servolio/workflows", app.path.trim_end_matches('/'))
}

/// Builds the full file path and concise display path for a workflow.
pub fn workflow_paths(
    machine: &Machine,
    app: Option<&Application>,
    filename: &str,
) -> (String, String) {
    match app {
        Some(a) => {
            let full = format!("{}/{}", project_workflows_dir(a), filename);
            let display = format!(".servolio/workflows/{}", filename);
            (full, display)
        }
        None => {
            let full = format!("{}/{}", machine_workflows_dir(machine), filename);
            let display = format!("~/.servolio/workflows/{}", filename);
            (full, display)
        }
    }
}

/// Parses a workflow YAML file into a `WorkflowDefinition`.
pub fn parse_workflow_yaml(
    yaml_text: &str,
    scope: WorkflowScope,
    machine_id: &str,
    app: Option<&Application>,
    file_path: String,
    display_path: String,
) -> Result<WorkflowDefinition, String> {
    let trimmed = yaml_text.trim();
    if trimmed.is_empty() {
        return Err("Workflow YAML is empty".to_string());
    }

    let parsed: YamlWorkflowFile =
        serde_yaml::from_str(trimmed).map_err(|e| format!("Invalid workflow YAML: {}", e))?;

    let filename = std::path::Path::new(&file_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("workflow.yaml");

    let id = match app {
        Some(a) => format!("project:{}:{}", a.id, filename),
        None => format!("machine:{}:{}", machine_id, filename),
    };

    Ok(WorkflowDefinition {
        id,
        name: if parsed.name.trim().is_empty() {
            filename.trim_end_matches(".yaml").trim_end_matches(".yml").to_string()
        } else {
            parsed.name
        },
        description: parsed.description,
        scope,
        machine_id: machine_id.to_string(),
        application_id: app.map(|a| a.id.clone()),
        application_name: app.map(|a| a.name.clone()),
        working_dir: parsed
            .working_dir
            .or_else(|| app.map(|a| a.path.clone())),
        env_file: parsed.env_file,
        schedule: parsed.schedule,
        file_path,
        display_path,
        steps: parsed.steps,
    })
}

/// Serializes a `WorkflowDefinition` into clean YAML.
pub fn serialize_workflow_yaml(wf: &WorkflowDefinition) -> Result<String, String> {
    let doc = YamlWorkflowFile {
        name: wf.name.clone(),
        description: wf.description.clone().filter(|s| !s.trim().is_empty()),
        working_dir: wf.working_dir.clone().filter(|s| !s.trim().is_empty()),
        env_file: wf.env_file.clone().filter(|s| !s.trim().is_empty()),
        schedule: wf.schedule.clone().filter(|s| !s.trim().is_empty()),
        steps: wf.steps.clone(),
    };
    serde_yaml::to_string(&doc).map_err(|e| format!("Failed to serialize workflow YAML: {}", e))
}

/// Writes a structured `WorkflowDefinition` to its `.servolio/workflows/<file>.yaml` path.
pub fn save_workflow_yaml(machine: &Machine, wf: &WorkflowDefinition) -> Result<String, String> {
    let yaml = serialize_workflow_yaml(wf)?;
    write_machine_file(machine, &wf.file_path, &yaml)?;
    Ok(yaml)
}

/// Writes raw YAML text to disk after validating it parses cleanly.
pub fn save_raw_workflow_yaml(
    machine: &Machine,
    wf: &WorkflowDefinition,
    app: Option<&Application>,
    raw_yaml: &str,
) -> Result<WorkflowDefinition, String> {
    let parsed = parse_workflow_yaml(
        raw_yaml,
        wf.scope,
        &wf.machine_id,
        app,
        wf.file_path.clone(),
        wf.display_path.clone(),
    )?;
    write_machine_file(machine, &wf.file_path, raw_yaml)?;
    Ok(parsed)
}

/// Deletes a workflow YAML file from the machine.
pub fn delete_workflow_file(machine: &Machine, file_path: &str) -> Result<(), String> {
    delete_machine_file(machine, file_path)
}

/// Reads the raw YAML contents of a workflow file (or falls back to serialized struct).
pub fn read_workflow_raw_yaml(machine: &Machine, wf: &WorkflowDefinition) -> String {
    read_machine_file(machine, &wf.file_path)
        .unwrap_or_else(|_| serialize_workflow_yaml(wf).unwrap_or_default())
}

/// Discovers all machine-based and project-based workflows for a given machine.
pub fn discover_workflows_for_machine(
    machine: &Machine,
    machine_apps: &[Application],
) -> Vec<WorkflowDefinition> {
    let mut results = Vec::new();

    // 1. Project-based workflows: <app.path>/.servolio/workflows/*.{yaml,yml}
    for app in machine_apps {
        let dir = project_workflows_dir(app);
        if let Ok(files) = list_machine_dir_files(machine, &dir) {
            for fname in files {
                if !is_yaml_file(&fname) {
                    continue;
                }
                let (full, display) = workflow_paths(machine, Some(app), &fname);
                if let Ok(content) = read_machine_file(machine, &full) {
                    if let Ok(wf) = parse_workflow_yaml(
                        &content,
                        WorkflowScope::Project,
                        &machine.id,
                        Some(app),
                        full,
                        display,
                    ) {
                        results.push(wf);
                    }
                }
            }
        }
    }

    // 2. Machine-based workflows: ~/.servolio/workflows/*.{yaml,yml}
    let m_dir = machine_workflows_dir(machine);
    if let Ok(files) = list_machine_dir_files(machine, &m_dir) {
        for fname in files {
            if !is_yaml_file(&fname) {
                continue;
            }
            let (full, display) = workflow_paths(machine, None, &fname);
            if let Ok(content) = read_machine_file(machine, &full) {
                if let Ok(wf) = parse_workflow_yaml(
                    &content,
                    WorkflowScope::Machine,
                    &machine.id,
                    None,
                    full,
                    display,
                ) {
                    results.push(wf);
                }
            }
        }
    }

    results
}

fn is_yaml_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".yaml") || lower.ends_with(".yml")
}

/// Helper to create a starter step for a brand new workflow.
pub fn default_starter_step() -> WorkflowStep {
    WorkflowStep {
        id: Some("step_1".to_string()),
        name: "Hello World".to_string(),
        run: "echo \"Running workflow step\"".to_string(),
        working_dir: None,
        env_file: None,
        timeout_secs: None,
        on_failure: OnFailurePolicy::Abort,
        needs: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::ProjectType;

    fn dummy_app() -> Application {
        Application {
            id: "app-1".to_string(),
            machine_id: "local-host".to_string(),
            name: "minima-web".to_string(),
            path: "/tmp/minima-web".to_string(),
            project_type: ProjectType::Node,
            color_index: 0,
            icon_index: 0,
            created_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn slugifies_workflow_names() {
        assert_eq!(
            slugify_workflow_filename("Deploy minima-web"),
            "deploy_minima_web.yaml"
        );
        assert_eq!(
            slugify_workflow_filename("  Nightly DB Snapshot!! "),
            "nightly_db_snapshot.yaml"
        );
        assert_eq!(slugify_workflow_filename(""), "workflow.yaml");
    }

    #[test]
    fn roundtrips_workflow_yaml() {
        let app = dummy_app();
        let yaml = r#"
name: Deploy minima-web
description: Runs sequentially in ~/Codespace/minima/minima-web
env_file: .env.production
steps:
  - id: install
    name: Install Dependencies
    run: npm ci
    on-failure: abort
  - id: lint
    name: Run Linter & Typecheck
    run: npm run lint && npx tsc --noEmit
    needs: [install]
  - name: Restart PM2 Service
    run: pm2 reload minima-web
    timeout_secs: 30
    on-failure: continue
"#;
        let wf = parse_workflow_yaml(
            yaml,
            WorkflowScope::Project,
            "local-host",
            Some(&app),
            "/tmp/minima-web/.servolio/workflows/deploy.yaml".to_string(),
            ".servolio/workflows/deploy.yaml".to_string(),
        )
        .unwrap();

        assert_eq!(wf.name, "Deploy minima-web");
        assert_eq!(wf.steps.len(), 3);
        assert_eq!(wf.steps[0].on_failure, OnFailurePolicy::Abort);
        assert_eq!(wf.steps[1].needs, vec!["install"]);
        assert_eq!(wf.steps[2].timeout_secs, Some(30));
        assert_eq!(wf.steps[2].on_failure, OnFailurePolicy::Continue);

        let serialized = serialize_workflow_yaml(&wf).unwrap();
        let reparsed = parse_workflow_yaml(
            &serialized,
            WorkflowScope::Project,
            "local-host",
            Some(&app),
            wf.file_path.clone(),
            wf.display_path.clone(),
        )
        .unwrap();
        assert_eq!(reparsed.name, wf.name);
        assert_eq!(reparsed.steps, wf.steps);
    }
}
