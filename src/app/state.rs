use crate::entities::{
    AppSettings, Application, CommandItem, CommandScope, CustomService, Execution, ExecutionStatus,
    Machine, MachineOverviewTab, MachineStatus, OnFailurePolicy, OpenPortEntry, OutputLine,
    ProjectDetailTab,
    QuickRunLimit, ServiceAction, ServiceEntry, ShortcutAction, ThemePreference,
    WorkflowDefinition, WorkflowRunState, WorkflowRunStatus, WorkflowStepRunStatus,
};
use crate::features::{
    command_ops::start_command,
    machine_ops::{
        connect_remote_and_fetch_metrics, fetch_local_metrics, scan_open_ports,
        terminate_port_process,
    },
    service_ops::{apply_service_action, scan_services_with_custom},
    workflow_ops::{
        delete_workflow_file, discover_workflows_for_machine, save_workflow_yaml,
    },
    yaml_sync::{parse_yaml_commands, resolve_yaml_path, write_project_yaml},
};
use crate::shared::db::{Database, DbStats, LOCAL_MACHINE_ID};
use crate::shared::process::{ProcessEvent, ProcessHandle};
use crate::shared::theme::apply_theme;
use crate::ui::open_confirm_dialog;
use chrono::{DateTime, Utc};
use gpui::{App, Context, Entity, Window};
use gpui_kit::component::WindowExt;
use gpui_kit::component::notification::Notification;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppRoute {
    Overview,
    MachineOverview,
    Projects,
    ProjectDetail(String),
    Commands,
    Workflows,
    WorkflowEditor,
    OpenPorts,
    Services,
    Processes,
    Settings,
}

pub struct AppStore {
    pub db: Database,
    pub machines: Vec<Machine>,
    pub selected_machine_id: String,
    pub applications: Vec<Application>,
    pub selected_application_id: Option<String>,
    pub commands: Vec<CommandItem>,
    pub executions: Vec<Execution>,
    pub active_handles: HashMap<String, ProcessHandle>,
    pub settings: AppSettings,
    pub route: AppRoute,

    pub open_ports: Vec<OpenPortEntry>,
    pub ports_scanned_at: Option<DateTime<Utc>>,
    pub ports_scanning: bool,

    pub services: Vec<ServiceEntry>,
    pub custom_services: Vec<CustomService>,
    pub services_scanned_at: Option<DateTime<Utc>>,
    pub services_scanning: bool,
    pub service_pending: HashMap<String, ServiceAction>,
    pub service_errors: HashMap<String, String>,

    pub expanded_inline_terminals: HashSet<String>,
    pub expanded_machines: HashSet<String>,

    pub terminal_open: bool,
    pub terminal_execution_id: Option<String>,
    pub command_center_open: bool,
    pub recording_shortcut: Option<ShortcutAction>,

    pub machine_overview_tab: MachineOverviewTab,
    pub project_detail_tab: ProjectDetailTab,
    pub env_dirty: bool,
    pub env_save_nonce: u64,
    pub env_new_file_nonce: u64,
    pub env_file_count: usize,
    pub yaml_dirty: bool,
    pub yaml_save_nonce: u64,
    pub yaml_reload_nonce: u64,

    pub workflows: Vec<WorkflowDefinition>,
    pub workflow_runs: HashMap<String, WorkflowRunState>,
    pub workflows_loading: bool,
    pub selected_workflow_id: Option<String>,

    pub workflow_editor_target_id: Option<String>,
    pub workflow_editor_project_scoped: bool,
    pub workflow_editor_initial_step: Option<usize>,
    pub workflow_editor_return_route: AppRoute,
    pub workflow_editor_path_preview: String,
    pub workflow_editor_open_nonce: u64,
    pub workflow_editor_save_nonce: u64,
}

impl AppStore {
    pub fn new() -> Result<Self, String> {
        Self::with_db(Database::open()?)
    }

    pub fn with_db(db: Database) -> Result<Self, String> {
        let machines = db.list_machines()?;
        let applications = db.list_applications()?;
        let commands = db.list_commands()?;
        let custom_services = db.list_custom_services()?;
        let settings = db.load_settings();

        let selected_machine_id = machines
            .first()
            .map(|m| m.id.clone())
            .unwrap_or_else(|| LOCAL_MACHINE_ID.to_string());

        let expanded_machines: HashSet<String> = machines.iter().map(|m| m.id.clone()).collect();

        Ok(Self {
            db,
            machines,
            selected_machine_id,
            applications,
            selected_application_id: None,
            commands,
            executions: Vec::new(),
            active_handles: HashMap::new(),
            settings,
            route: AppRoute::Overview,
            open_ports: Vec::new(),
            ports_scanned_at: None,
            ports_scanning: false,
            services: Vec::new(),
            custom_services,
            services_scanned_at: None,
            services_scanning: false,
            service_pending: HashMap::new(),
            service_errors: HashMap::new(),
            expanded_inline_terminals: HashSet::new(),
            expanded_machines,
            terminal_open: false,
            terminal_execution_id: None,
            command_center_open: false,
            recording_shortcut: None,
            machine_overview_tab: MachineOverviewTab::Projects,
            project_detail_tab: ProjectDetailTab::Commands,
            env_dirty: false,
            env_save_nonce: 0,
            env_new_file_nonce: 0,
            env_file_count: 0,
            yaml_dirty: false,
            yaml_save_nonce: 0,
            yaml_reload_nonce: 0,
            workflows: Vec::new(),
            workflow_runs: HashMap::new(),
            workflows_loading: false,
            selected_workflow_id: None,
            workflow_editor_target_id: None,
            workflow_editor_project_scoped: false,
            workflow_editor_initial_step: None,
            workflow_editor_return_route: AppRoute::MachineOverview,
            workflow_editor_path_preview: String::new(),
            workflow_editor_open_nonce: 0,
            workflow_editor_save_nonce: 0,
        })
    }

    pub fn init_startup(&mut self, cx: &mut Context<Self>) {
        // Refresh local machine metrics & initial open port scan
        self.refresh_local_metrics(cx);
        self.refresh_open_ports(cx);
        self.refresh_services(cx);
        self.refresh_workflows(cx);

        // Live 2s background telemetry & running timer refresh when viewing MachineOverview or while commands run
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(2)).await;
                let should_poll_metrics = this
                    .read_with(cx, |s, _| {
                        matches!(s.route, AppRoute::MachineOverview)
                            || s.executions.iter().any(|e| e.status.is_running())
                    })
                    .unwrap_or(false);
                if !should_poll_metrics {
                    continue;
                }
                let is_viewing_local = this
                    .read_with(cx, |s, _| {
                        matches!(s.route, AppRoute::MachineOverview)
                            && s.selected_machine_id == LOCAL_MACHINE_ID
                    })
                    .unwrap_or(false);

                if is_viewing_local {
                    let metrics = cx
                        .background_executor()
                        .spawn(async move { fetch_local_metrics() })
                        .await;
                    if this
                        .update(cx, |store, cx| {
                            if let Some(m) =
                                store.machines.iter_mut().find(|m| m.id == LOCAL_MACHINE_ID)
                            {
                                m.status = MachineStatus::Online;
                                m.metrics = Some(metrics);
                            }
                            cx.notify();
                        })
                        .is_err()
                    {
                        break;
                    }
                } else if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        })
        .detach();

        // Auto-connect remote machines if enabled
        if self.settings.auto_connect_remote {
            let remote_ids: Vec<String> = self
                .machines
                .iter()
                .filter(|m| !m.is_local())
                .map(|m| m.id.clone())
                .collect();
            for id in remote_ids {
                self.connect_machine(&id, cx);
            }
        }
    }

    pub fn selected_machine(&self) -> Option<&Machine> {
        self.machines
            .iter()
            .find(|m| m.id == self.selected_machine_id)
    }

    pub fn selected_application(&self) -> Option<&Application> {
        let id = self.selected_application_id.as_ref()?;
        self.applications.iter().find(|a| &a.id == id)
    }

    pub fn active_working_dir(&self) -> String {
        if let Some(app) = self.selected_application() {
            app.path.clone()
        } else if let Some(m) = self.selected_machine() {
            if m.is_local() {
                dirs::home_dir()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|| "~".to_string())
            } else {
                "~".to_string()
            }
        } else {
            "~".to_string()
        }
    }

    pub fn running_executions(&self) -> Vec<&Execution> {
        self.executions
            .iter()
            .filter(|e| e.status.is_running())
            .collect()
    }

    pub fn is_application_running(&self, app_id: &str) -> bool {
        self.executions
            .iter()
            .any(|e| e.status.is_running() && e.application_id.as_deref() == Some(app_id))
    }

    pub fn select_machine(&mut self, machine_id: String, cx: &mut Context<Self>) {
        self.expanded_machines.insert(machine_id.clone());
        let changed = self.selected_machine_id != machine_id;
        self.selected_machine_id = machine_id;
        self.selected_application_id = None;
        if matches!(self.route, AppRoute::Overview | AppRoute::ProjectDetail(_)) {
            self.route = AppRoute::MachineOverview;
        }
        if changed {
            self.refresh_workflows(cx);
        }
        cx.notify();
    }

    pub fn toggle_machine_expanded(&mut self, machine_id: String, cx: &mut Context<Self>) {
        if !self.expanded_machines.remove(&machine_id) {
            self.expanded_machines.insert(machine_id);
        }
        cx.notify();
    }

    pub fn select_application(
        &mut self,
        app_id: Option<String>,
        open_detail: bool,
        cx: &mut Context<Self>,
    ) {
        self.selected_application_id = app_id.clone();
        if let Some(id) = app_id {
            if let Some(app) = self.applications.iter().find(|a| a.id == id) {
                self.selected_machine_id = app.machine_id.clone();
            }
            if open_detail {
                self.route = AppRoute::ProjectDetail(id);
            }
        }
        cx.notify();
    }

    pub fn set_machine_overview_tab(&mut self, tab: MachineOverviewTab, cx: &mut Context<Self>) {
        self.machine_overview_tab = tab;
        match tab {
            MachineOverviewTab::Ports => self.refresh_open_ports(cx),
            MachineOverviewTab::Services => self.refresh_services(cx),
            MachineOverviewTab::Workflows => self.refresh_workflows(cx),
            _ => {}
        }
        cx.notify();
    }

    pub fn navigate(&mut self, route: AppRoute, cx: &mut Context<Self>) {
        let should_scan_ports = matches!(route, AppRoute::OpenPorts);
        let should_scan_services = matches!(route, AppRoute::Services);
        let should_scan_workflows = matches!(route, AppRoute::Workflows);
        if let AppRoute::ProjectDetail(ref id) = route {
            self.selected_application_id = Some(id.clone());
        } else if !matches!(route, AppRoute::Commands) {
            if matches!(
                route,
                AppRoute::Overview
                    | AppRoute::MachineOverview
                    | AppRoute::Workflows
                    | AppRoute::OpenPorts
                    | AppRoute::Services
            ) {
                self.selected_application_id = None;
            }
        }
        self.route = route;
        if should_scan_ports {
            self.refresh_open_ports(cx);
        }
        if should_scan_services {
            self.refresh_services(cx);
        }
        if should_scan_workflows {
            self.refresh_workflows(cx);
        }
        cx.notify();
    }

    pub fn open_workflow_editor(
        &mut self,
        workflow_id: Option<String>,
        project_scoped: bool,
        initial_step: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        if !matches!(self.route, AppRoute::WorkflowEditor) {
            self.workflow_editor_return_route = self.route.clone();
        }
        self.workflow_editor_target_id = workflow_id.clone();
        self.workflow_editor_project_scoped = project_scoped;
        self.workflow_editor_initial_step = initial_step;
        self.workflow_editor_path_preview = workflow_id
            .as_ref()
            .and_then(|id| self.workflows.iter().find(|w| &w.id == id))
            .map(|w| w.display_path.clone())
            .unwrap_or_else(|| {
                if project_scoped {
                    ".servolio/workflows/workflow.yaml".to_string()
                } else {
                    "~/.servolio/workflows/workflow.yaml".to_string()
                }
            });
        self.workflow_editor_open_nonce = self.workflow_editor_open_nonce.wrapping_add(1);
        self.route = AppRoute::WorkflowEditor;
        cx.notify();
    }

    pub fn close_workflow_editor(&mut self, cx: &mut Context<Self>) {
        let target = self.workflow_editor_return_route.clone();
        self.route = target;
        cx.notify();
    }

    pub fn built_in_commands(&self) -> Vec<CommandItem> {
        let mid = Some(self.selected_machine_id.clone());
        vec![
            CommandItem {
                id: "builtin:sysinfo".to_string(),
                name: "System Info".to_string(),
                command: "uname -a && uptime".to_string(),
                description: None,
                scope: CommandScope::Global,
                machine_id: mid.clone(),
                application_id: None,
                working_dir: None,
                timeout_secs: None,
                require_confirmation: false,
                tags: vec!["System".to_string()],
                from_yaml: false,
                script_path: None,
                created_at: String::new(),
            },
            CommandItem {
                id: "builtin:df".to_string(),
                name: "Disk Usage".to_string(),
                command: "df -h".to_string(),
                description: None,
                scope: CommandScope::Global,
                machine_id: mid.clone(),
                application_id: None,
                working_dir: None,
                timeout_secs: None,
                require_confirmation: false,
                tags: vec!["Filesystem".to_string()],
                from_yaml: false,
                script_path: None,
                created_at: String::new(),
            },
            CommandItem {
                id: "builtin:ps".to_string(),
                name: "Top Processes".to_string(),
                command: "ps aux | head -n 20".to_string(),
                description: None,
                scope: CommandScope::Global,
                machine_id: mid.clone(),
                application_id: None,
                working_dir: None,
                timeout_secs: None,
                require_confirmation: false,
                tags: vec!["Processes".to_string()],
                from_yaml: false,
                script_path: None,
                created_at: String::new(),
            },
            CommandItem {
                id: "builtin:ports".to_string(),
                name: "Open Ports".to_string(),
                command: "lsof -i -P -n | head -n 25 || ss -tulpn 2>/dev/null || netstat -an | head -n 25".to_string(),
                description: None,
                scope: CommandScope::Global,
                machine_id: mid,
                application_id: None,
                working_dir: None,
                timeout_secs: None,
                require_confirmation: false,
                tags: vec!["Networking".to_string()],
                from_yaml: false,
                script_path: None,
                created_at: String::new(),
            },
        ]
    }

    pub fn refresh_local_metrics(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let metrics = cx
                .background_executor()
                .spawn(async move { fetch_local_metrics() })
                .await;
            let _ = this.update(cx, |store, cx| {
                if let Some(m) = store.machines.iter_mut().find(|m| m.id == LOCAL_MACHINE_ID) {
                    m.status = MachineStatus::Online;
                    m.metrics = Some(metrics);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn connect_machine(&mut self, machine_id: &str, cx: &mut Context<Self>) {
        let Some(machine) = self.machines.iter_mut().find(|m| m.id == machine_id) else {
            return;
        };
        if machine.is_local() {
            self.refresh_local_metrics(cx);
            return;
        }
        machine.status = MachineStatus::Connecting;
        let machine_clone = machine.clone();
        let target_id = machine_id.to_string();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { connect_remote_and_fetch_metrics(&machine_clone) })
                .await;
            let _ = this.update(cx, |store, cx| {
                if let Some(m) = store.machines.iter_mut().find(|m| m.id == target_id) {
                    match res {
                        Ok(metrics) => {
                            m.status = MachineStatus::Online;
                            m.metrics = Some(metrics);
                        }
                        Err(err) => {
                            m.status = MachineStatus::Error(err);
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn disconnect_machine(&mut self, machine_id: &str, cx: &mut Context<Self>) {
        // Terminate all active command executions on this machine
        let running_ids: Vec<String> = self
            .executions
            .iter()
            .filter(|e| e.machine_id == machine_id && e.status.is_running())
            .map(|e| e.id.clone())
            .collect();
        for exec_id in running_ids {
            self.stop_execution(&exec_id, cx);
        }

        if let Some(m) = self.machines.iter_mut().find(|m| m.id == machine_id) {
            if !m.is_local() {
                m.status = MachineStatus::Offline;
                m.metrics = None;
            }
        }
        cx.notify();
    }

    pub fn save_machine(&mut self, machine: Machine, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(e) = self.db.upsert_machine(&machine) {
            Self::toast_error(format!("Failed to save machine: {}", e), window, cx);
            return;
        }
        if let Some(existing) = self.machines.iter_mut().find(|m| m.id == machine.id) {
            *existing = machine;
        } else {
            self.machines.push(machine);
        }
        Self::toast_success("Machine saved", window, cx);
        cx.notify();
    }

    pub fn delete_machine(
        &mut self,
        machine_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.disconnect_machine(machine_id, cx);
        if let Err(e) = self.db.delete_machine(machine_id) {
            Self::toast_error(e, window, cx);
            return;
        }
        self.machines.retain(|m| m.id != machine_id);
        self.applications.retain(|a| a.machine_id != machine_id);
        self.services.retain(|s| s.machine_id != machine_id);
        self.custom_services.retain(|s| s.machine_id != machine_id);
        self.service_pending
            .retain(|k, _| !k.starts_with(&format!("{}:", machine_id)));
        self.service_errors
            .retain(|k, _| !k.starts_with(&format!("{}:", machine_id)));
        if self.selected_machine_id == machine_id {
            self.selected_machine_id = LOCAL_MACHINE_ID.to_string();
        }
        Self::toast_success("Machine deleted", window, cx);
        cx.notify();
    }

    pub fn request_delete_machine(
        store: Entity<Self>,
        machine_id: String,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(machine) = store
            .read(cx)
            .machines
            .iter()
            .find(|m| m.id == machine_id)
            .cloned()
        else {
            return;
        };
        if machine.is_local() {
            Self::toast_error("Cannot delete the local machine", window, cx);
            return;
        }
        let app_count = store
            .read(cx)
            .applications
            .iter()
            .filter(|a| a.machine_id == machine_id)
            .count();
        let cmd_count = store
            .read(cx)
            .commands
            .iter()
            .filter(|c| c.machine_id.as_deref() == Some(&machine_id))
            .count();

        let mut extra = Vec::new();
        if app_count > 0 {
            extra.push(format!(
                "{} project{}",
                app_count,
                if app_count == 1 { "" } else { "s" }
            ));
        }
        if cmd_count > 0 {
            extra.push(format!(
                "{} command{}",
                cmd_count,
                if cmd_count == 1 { "" } else { "s" }
            ));
        }

        let description = if extra.is_empty() {
            format!(
                "Are you sure you want to delete remote machine '{}' ({})? Active connections on this machine will be closed. This action cannot be undone.",
                machine.name,
                machine.display_target()
            )
        } else {
            format!(
                "Are you sure you want to delete remote machine '{}' ({})? This will also remove {} associated with it from Servolio. This action cannot be undone.",
                machine.name,
                machine.display_target(),
                extra.join(" and ")
            )
        };

        open_confirm_dialog(
            format!("Delete Machine '{}'?", machine.name),
            description,
            "Delete Machine",
            true,
            move |_, window, cx| {
                let mid = machine_id.clone();
                store.update(cx, |s, cx| {
                    s.delete_machine(&mid, window, cx);
                });
            },
            window,
            cx,
        );
    }

    pub fn save_application(
        &mut self,
        app: Application,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Err(e) = self.db.upsert_application(&app) {
            Self::toast_error(format!("Failed to save project: {}", e), window, cx);
            return;
        }
        let app_clone = app.clone();
        if let Some(existing) = self.applications.iter_mut().find(|a| a.id == app.id) {
            *existing = app;
        } else {
            self.applications.push(app);
        }
        self.sync_yaml_from_disk_for_app(&app_clone, cx);
        Self::toast_success("Project saved", window, cx);
        cx.notify();
    }

    pub fn delete_application(
        &mut self,
        app_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Err(e) = self.db.delete_application(app_id) {
            Self::toast_error(format!("Failed to remove project: {}", e), window, cx);
            return;
        }
        self.applications.retain(|a| a.id != app_id);
        self.commands
            .retain(|c| c.application_id.as_deref() != Some(app_id));
        if self.selected_application_id.as_deref() == Some(app_id) {
            self.selected_application_id = None;
        }
        if matches!(&self.route, AppRoute::ProjectDetail(id) if id == app_id) {
            self.route = AppRoute::Projects;
        }
        Self::toast_success("Project removed", window, cx);
        cx.notify();
    }

    pub fn request_delete_application(
        store: Entity<Self>,
        app_id: String,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(app) = store
            .read(cx)
            .applications
            .iter()
            .find(|a| a.id == app_id)
            .cloned()
        else {
            return;
        };
        let machine_name = store
            .read(cx)
            .machines
            .iter()
            .find(|m| m.id == app.machine_id)
            .map(|m| m.name.clone())
            .unwrap_or_else(|| "Selected Machine".to_string());
        let cmd_count = store.read(cx).commands_for_project(&app_id).len();

        let cmd_note = if cmd_count > 0 {
            format!(
                " and its {} saved project command{}",
                cmd_count,
                if cmd_count == 1 { "" } else { "s" }
            )
        } else {
            String::new()
        };

        let description = format!(
            "Are you sure you want to remove project '{}' ({} on '{}'){} from Servolio? Your files on disk will not be deleted.",
            app.name,
            app.display_path(),
            machine_name,
            cmd_note
        );

        open_confirm_dialog(
            format!("Delete Project '{}'?", app.name),
            description,
            "Delete Project",
            true,
            move |_, window, cx| {
                let aid = app_id.clone();
                store.update(cx, |s, cx| {
                    s.delete_application(&aid, window, cx);
                });
            },
            window,
            cx,
        );
    }

    pub fn sync_yaml_from_disk_for_app(&mut self, app: &Application, cx: &mut Context<Self>) {
        let Some(machine) = self
            .machines
            .iter()
            .find(|m| m.id == app.machine_id)
            .cloned()
        else {
            return;
        };
        if !machine.is_local() && !machine.status.is_online() {
            return;
        }
        let app_clone = app.clone();
        let app_id = app.id.clone();
        cx.spawn(async move |this, cx| {
            let parsed = cx
                .background_executor()
                .spawn(async move {
                    let (_, content_opt) = resolve_yaml_path(&machine, &app_clone);
                    content_opt.map(|c| parse_yaml_commands(&c, &machine.id, &app_clone))
                })
                .await;

            if let Some(Ok(yaml_cmds)) = parsed {
                let _ = this.update(cx, |store, cx| {
                    store.apply_synced_yaml_commands(&app_id, yaml_cmds);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn apply_synced_yaml_commands(&mut self, app_id: &str, yaml_cmds: Vec<CommandItem>) {
        // Prune stale YAML commands for this app from SQLite & memory
        let stale_ids: Vec<String> = self
            .commands
            .iter()
            .filter(|c| {
                c.application_id.as_deref() == Some(app_id)
                    && c.from_yaml
                    && !yaml_cmds.iter().any(|y| y.id == c.id)
            })
            .map(|c| c.id.clone())
            .collect();
        for id in stale_ids {
            let _ = self.db.delete_command(&id);
            self.commands.retain(|c| c.id != id);
        }
        for cmd in yaml_cmds {
            let _ = self.db.upsert_command(&cmd);
            if let Some(existing) = self.commands.iter_mut().find(|c| c.id == cmd.id) {
                *existing = cmd;
            } else {
                self.commands.push(cmd);
            }
        }
    }

    pub fn save_command(&mut self, cmd: CommandItem, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(e) = self.db.upsert_command(&cmd) {
            Self::toast_error(format!("Failed to save command: {}", e), window, cx);
            return;
        }
        let app_id = cmd.application_id.clone();
        if let Some(existing) = self.commands.iter_mut().find(|c| c.id == cmd.id) {
            *existing = cmd;
        } else {
            self.commands.push(cmd);
        }

        // Two-way sync back to .servolio/commands.yaml for project commands
        if let Some(aid) = app_id {
            self.write_back_project_yaml(&aid);
        }
        Self::toast_success("Command saved", window, cx);
        cx.notify();
    }

    pub fn delete_command(&mut self, cmd_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let app_id = self
            .commands
            .iter()
            .find(|c| c.id == cmd_id)
            .and_then(|c| c.application_id.clone());

        if let Err(e) = self.db.delete_command(cmd_id) {
            Self::toast_error(format!("Failed to delete command: {}", e), window, cx);
            return;
        }
        self.commands.retain(|c| c.id != cmd_id);
        self.settings.pinned_command_ids.retain(|id| id != cmd_id);
        let _ = self.db.save_settings(&self.settings);
        if let Some(aid) = app_id {
            self.write_back_project_yaml(&aid);
        }
        Self::toast_success("Command deleted", window, cx);
        cx.notify();
    }

    pub fn request_delete_command(
        store: Entity<Self>,
        cmd_id: String,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(cmd) = store
            .read(cx)
            .commands
            .iter()
            .find(|c| c.id == cmd_id)
            .cloned()
        else {
            return;
        };

        let yaml_note = if cmd.application_id.is_some() {
            " It will also be removed from the project's YAML configuration."
        } else {
            ""
        };

        let description = format!(
            "Are you sure you want to delete command '{}' (`{}`)?{} This action cannot be undone.",
            cmd.name, cmd.command, yaml_note
        );

        open_confirm_dialog(
            format!("Delete Command '{}'?", cmd.name),
            description,
            "Delete Command",
            true,
            move |_, window, cx| {
                let cid = cmd_id.clone();
                store.update(cx, |s, cx| {
                    s.delete_command(&cid, window, cx);
                });
            },
            window,
            cx,
        );
    }

    fn write_back_project_yaml(&self, app_id: &str) {
        let Some(app) = self.applications.iter().find(|a| a.id == app_id) else {
            return;
        };
        let Some(machine) = self.machines.iter().find(|m| m.id == app.machine_id) else {
            return;
        };
        if !machine.is_local() && !machine.status.is_online() {
            return;
        }
        let _ = write_project_yaml(machine, app, &self.commands);
    }

    pub fn run_command_item(
        &mut self,
        item: &CommandItem,
        open_in_terminal: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if item.require_confirmation {
            let store = cx.entity().clone();
            let item_clone = item.clone();
            let machine_id = item
                .machine_id
                .clone()
                .unwrap_or_else(|| self.selected_machine_id.clone());
            let machine_name = self
                .machines
                .iter()
                .find(|m| m.id == machine_id)
                .map(|m| m.name.clone())
                .unwrap_or_else(|| machine_id.clone());
            let working_dir = item
                .working_dir
                .clone()
                .unwrap_or_else(|| self.active_working_dir());

            let description = format!(
                "Run '{}' (`{}`) on '{}' in '{}'?",
                item.name, item.command, machine_name, working_dir
            );

            open_confirm_dialog(
                format!("Run Command '{}'?", item.name),
                description,
                "Run Command",
                false,
                move |_, window, cx| {
                    let cmd = item_clone.clone();
                    store.update(cx, |s, cx| {
                        s.execute_command_item_now(&cmd, open_in_terminal, window, cx);
                    });
                },
                window,
                cx,
            );
            return;
        }

        self.execute_command_item_now(item, open_in_terminal, window, cx);
    }

    pub fn execute_command_item_now(
        &mut self,
        item: &CommandItem,
        open_in_terminal: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let machine_id = item
            .machine_id
            .clone()
            .unwrap_or_else(|| self.selected_machine_id.clone());
        let working_dir = item
            .working_dir
            .clone()
            .unwrap_or_else(|| self.active_working_dir());

        self.start_execution_internal(
            Some(item.id.clone()),
            item.name.clone(),
            item.command.clone(),
            machine_id,
            item.application_id.clone(),
            working_dir,
            item.timeout_secs,
            open_in_terminal,
            window,
            cx,
        );
    }

    pub fn run_quick_command(
        &mut self,
        command_text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let trimmed = command_text.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let machine_id = self.selected_machine_id.clone();
        let app_id = self.selected_application_id.clone();
        let working_dir = self.active_working_dir();
        let open = self.settings.auto_open_terminal;

        self.start_execution_internal(
            None,
            trimmed.clone(),
            trimmed,
            machine_id,
            app_id,
            working_dir,
            None,
            open,
            window,
            cx,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn start_execution_internal(
        &mut self,
        command_id: Option<String>,
        command_name: String,
        command_text: String,
        machine_id: String,
        application_id: Option<String>,
        working_dir: String,
        timeout_secs: Option<u64>,
        open_in_terminal: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(machine) = self.machines.iter().find(|m| m.id == machine_id).cloned() else {
            Self::toast_error("Selected machine not found", window, cx);
            return;
        };

        if !machine.is_local() && !machine.status.is_online() {
            Self::toast_error(
                format!("Machine '{}' is offline. Connect first.", machine.name),
                window,
                cx,
            );
            return;
        }

        let started = match start_command(&machine, &working_dir, &command_text, timeout_secs) {
            Ok(s) => s,
            Err(e) => {
                Self::toast_error(format!("Failed to start command: {}", e), window, cx);
                return;
            }
        };

        let exec_id = uuid::Uuid::new_v4().to_string();
        let is_quick_command = command_id.is_none();
        if let Some(ref cid) = command_id {
            self.expanded_inline_terminals.insert(cid.clone());
        }
        let exec = Execution {
            id: exec_id.clone(),
            command_id,
            command_name,
            command_text,
            machine_id: machine.id.clone(),
            machine_name: machine.name.clone(),
            application_id,
            working_dir,
            status: ExecutionStatus::Running,
            exit_code: None,
            duration_ms: None,
            lines: Vec::new(),
            pid: None,
            started_at: Utc::now(),
            finished_at: None,
        };

        self.executions.insert(0, exec);
        self.active_handles.insert(exec_id.clone(), started.handle);
        if is_quick_command {
            self.terminal_execution_id = Some(exec_id.clone());
            if open_in_terminal {
                self.terminal_open = true;
            }
        }
        cx.notify();

        let rx = started.rx;
        let _guard = started._askpass_guard;

        cx.spawn(async move |this, cx| {
            let _keep_guard = _guard;
            while let Ok(ev) = rx.recv().await {
                let id_clone = exec_id.clone();
                let updated = this.update(cx, |store, cx| {
                    if let Some(exec) = store.executions.iter_mut().find(|e| e.id == id_clone) {
                        match ev {
                            ProcessEvent::Started { pid } => {
                                exec.pid = Some(pid);
                            }
                            ProcessEvent::Line { is_stderr, text } => {
                                exec.lines.push(OutputLine { is_stderr, text });
                            }
                            ProcessEvent::Finished {
                                exit_code,
                                duration_ms,
                                timed_out,
                                stopped,
                                error,
                            } => {
                                exec.exit_code = exit_code;
                                exec.duration_ms = Some(duration_ms);
                                exec.finished_at = Some(Utc::now());
                                exec.status = if stopped {
                                    ExecutionStatus::Stopped
                                } else if timed_out {
                                    ExecutionStatus::Timeout
                                } else if let Some(err_msg) = error {
                                    exec.lines.push(OutputLine {
                                        is_stderr: true,
                                        text: err_msg,
                                    });
                                    ExecutionStatus::Error
                                } else if exit_code == Some(0) {
                                    ExecutionStatus::Success
                                } else {
                                    ExecutionStatus::Failed
                                };
                                store.active_handles.remove(&id_clone);
                            }
                        }
                    }
                    cx.notify();
                });
                if updated.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn stop_execution(&mut self, exec_id: &str, cx: &mut Context<Self>) {
        if let Some(handle) = self.active_handles.get(exec_id) {
            handle.kill();
        }
        cx.notify();
    }

    pub fn clear_execution_history(&mut self, cx: &mut Context<Self>) {
        self.executions.retain(|e| e.status.is_running());
        if let Some(ref active_id) = self.terminal_execution_id {
            if !self.executions.iter().any(|e| &e.id == active_id) {
                self.terminal_execution_id = None;
            }
        }
        cx.notify();
    }

    pub fn clear_execution_output(&mut self, exec_id: &str, cx: &mut Context<Self>) {
        if let Some(exec) = self.executions.iter_mut().find(|e| e.id == exec_id) {
            exec.lines.clear();
            cx.notify();
        }
    }

    pub fn toggle_inline_terminal(&mut self, cmd_id: &str, cx: &mut Context<Self>) {
        if !self.expanded_inline_terminals.remove(cmd_id) {
            self.expanded_inline_terminals.insert(cmd_id.to_string());
        }
        cx.notify();
    }

    pub fn is_inline_terminal_expanded(&self, cmd_id: &str) -> bool {
        self.expanded_inline_terminals.contains(cmd_id)
    }

    pub fn refresh_open_ports(&mut self, cx: &mut Context<Self>) {
        if self.ports_scanning {
            return;
        }
        self.ports_scanning = true;
        let machines_snapshot: Vec<Machine> = self
            .machines
            .iter()
            .filter(|m| m.is_local() || m.status.is_online())
            .cloned()
            .collect();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let scanned = cx
                .background_executor()
                .spawn(async move {
                    let mut all = Vec::new();
                    for m in &machines_snapshot {
                        if let Ok(mut ports) = scan_open_ports(m) {
                            all.append(&mut ports);
                        }
                    }
                    all
                })
                .await;

            let _ = this.update(cx, |store, cx| {
                // Match against registered projects when working dir / command contains project name or path
                let apps = store.applications.clone();
                let mut enriched = scanned;
                for entry in &mut enriched {
                    if let Some(matched_app) = apps.iter().find(|a| {
                        a.machine_id == entry.machine_id
                            && (entry.command_line.contains(&a.path)
                                || entry.command_line.contains(&a.name))
                    }) {
                        entry.tag = Some(matched_app.name.clone());
                    }
                }
                store.open_ports = enriched;
                store.ports_scanned_at = Some(Utc::now());
                store.ports_scanning = false;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn refresh_services(&mut self, cx: &mut Context<Self>) {
        if self.services_scanning {
            return;
        }
        self.services_scanning = true;
        let machines_snapshot: Vec<Machine> = self
            .machines
            .iter()
            .filter(|m| m.is_local() || m.status.is_online())
            .cloned()
            .collect();
        let custom_snapshot = self.custom_services.clone();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let scanned = cx
                .background_executor()
                .spawn(async move {
                    let mut all = Vec::new();
                    for m in &machines_snapshot {
                        let machine_custom: Vec<CustomService> = custom_snapshot
                            .iter()
                            .filter(|s| &s.machine_id == &m.id)
                            .cloned()
                            .collect();
                        if let Ok(mut services) = scan_services_with_custom(m, &machine_custom) {
                            all.append(&mut services);
                        }
                    }
                    all
                })
                .await;

            let _ = this.update(cx, |store, cx| {
                store.services = scanned;
                store.services_scanned_at = Some(Utc::now());
                store.services_scanning = false;
                cx.notify();
            });
        })
        .detach();
    }

    pub fn save_custom_service(
        &mut self,
        service: CustomService,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Err(e) = self.db.upsert_custom_service(&service) {
            Self::toast_error(format!("Failed to save service: {}", e), window, cx);
            return;
        }
        if let Some(existing) = self.custom_services.iter_mut().find(|s| s.id == service.id) {
            *existing = service;
        } else {
            self.custom_services.push(service);
        }
        Self::toast_success("Service saved", window, cx);
        self.refresh_services(cx);
        cx.notify();
    }

    pub fn delete_custom_service(
        &mut self,
        service_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Err(e) = self.db.delete_custom_service(service_id) {
            Self::toast_error(format!("Failed to delete service: {}", e), window, cx);
            return;
        }
        self.custom_services.retain(|s| s.id != service_id);
        self.services
            .retain(|s| s.custom_id.as_deref() != Some(service_id));
        Self::toast_success("Service deleted", window, cx);
        cx.notify();
    }

    pub fn request_delete_custom_service(
        store: Entity<Self>,
        service: CustomService,
        window: &mut Window,
        cx: &mut App,
    ) {
        let machine_name = store
            .read(cx)
            .machines
            .iter()
            .find(|m| m.id == service.machine_id)
            .map(|m| m.name.clone())
            .unwrap_or_else(|| "selected machine".to_string());
        let description = format!(
            "Remove service '{}' from '{}'? This only removes it from Servolio and does not stop or uninstall it on the machine.",
            service.name, machine_name
        );
        open_confirm_dialog(
            format!("Delete Service '{}'?", service.name),
            description,
            "Delete Service",
            true,
            move |_, window, cx| {
                let sid = service.id.clone();
                store.update(cx, |s, cx| {
                    s.delete_custom_service(&sid, window, cx);
                });
            },
            window,
            cx,
        );
    }

    pub fn toggle_service(&mut self, entry: ServiceEntry, cx: &mut Context<Self>) {
        let action = if entry.running {
            ServiceAction::Stop
        } else {
            ServiceAction::Start
        };
        self.run_service_action(entry, action, cx);
    }

    pub fn restart_service(&mut self, entry: ServiceEntry, cx: &mut Context<Self>) {
        self.run_service_action(entry, ServiceAction::Restart, cx);
    }

    fn run_service_action(
        &mut self,
        entry: ServiceEntry,
        action: ServiceAction,
        cx: &mut Context<Self>,
    ) {
        if !entry.can_toggle() {
            return;
        }
        let key = entry.key();
        if self.service_pending.contains_key(&key) {
            return;
        }
        let Some(machine) = self
            .machines
            .iter()
            .find(|m| m.id == entry.machine_id)
            .cloned()
        else {
            return;
        };
        if !machine.is_local() && !machine.status.is_online() {
            self.service_errors.insert(
                key,
                format!("Machine '{}' is offline. Connect first.", machine.name),
            );
            cx.notify();
            return;
        }

        self.service_pending.insert(key.clone(), action);
        self.service_errors.remove(&key);
        let service_name = entry.name.clone();
        let key_for_task = key.clone();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { apply_service_action(&machine, &entry, action) })
                .await;

            let _ = this.update(cx, |store, cx| {
                store.service_pending.remove(&key_for_task);
                match res {
                    Ok(()) => {
                        store.service_errors.remove(&key_for_task);
                    }
                    Err(err) => {
                        store.service_errors.insert(
                            key_for_task.clone(),
                            format!("Failed to {} {}: {}", action.verb(), service_name, err),
                        );
                    }
                }
                store.refresh_services(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn request_kill_port_process(
        store: Entity<Self>,
        entry: OpenPortEntry,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(pid) = entry.pid else {
            Self::toast_error("Process PID unavailable", window, cx);
            return;
        };
        let Some(machine) = store
            .read(cx)
            .machines
            .iter()
            .find(|m| m.id == entry.machine_id)
            .cloned()
        else {
            return;
        };

        let description = format!(
            "Terminate '{}' (PID {}) listening on :{} on '{}'?",
            entry.process_name, pid, entry.port, entry.machine_name
        );

        open_confirm_dialog(
            format!("Terminate Process on :{}?", entry.port),
            description,
            "Terminate Process",
            true,
            move |_, window, cx| match terminate_port_process(&machine, pid) {
                Ok(()) => {
                    Self::toast_success(
                        format!("Terminated PID {} on :{}", pid, entry.port),
                        window,
                        cx,
                    );
                    store.update(cx, |s, cx| {
                        s.refresh_open_ports(cx);
                    });
                }
                Err(e) => Self::toast_error(e, window, cx),
            },
            window,
            cx,
        );
    }

    pub fn restart_execution(
        &mut self,
        exec_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(exec) = self.executions.iter().find(|e| e.id == exec_id).cloned() else {
            return;
        };
        if exec.status.is_running() {
            self.stop_execution(exec_id, cx);
        }
        self.start_execution_internal(
            exec.command_id,
            exec.command_name,
            exec.command_text,
            exec.machine_id,
            exec.application_id,
            exec.working_dir,
            None,
            self.terminal_open,
            window,
            cx,
        );
    }

    pub fn update_theme(
        &mut self,
        pref: ThemePreference,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings.theme = pref;
        let _ = self.db.save_settings(&self.settings);
        apply_theme(pref, Some(window), cx);
        cx.notify();
    }

    pub fn save_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(e) = self.db.save_settings(&self.settings) {
            Self::toast_error(format!("Failed to save settings: {}", e), window, cx);
            return;
        }
        Self::toast_success("Settings saved", window, cx);
        cx.notify();
    }

    pub fn db_stats(&self) -> DbStats {
        self.db.stats()
    }

    pub fn commands_for_machine(&self, machine_id: &str) -> Vec<&CommandItem> {
        self.commands
            .iter()
            .filter(|c| match c.scope {
                CommandScope::Global => true,
                CommandScope::Machine => c.machine_id.as_deref() == Some(machine_id),
                CommandScope::Project => false,
            })
            .collect()
    }

    pub fn commands_for_project(&self, app_id: &str) -> Vec<&CommandItem> {
        self.commands
            .iter()
            .filter(|c| c.application_id.as_deref() == Some(app_id))
            .collect()
    }

    pub fn is_command_pinned(&self, cmd_id: &str) -> bool {
        self.settings
            .pinned_command_ids
            .iter()
            .any(|id| id == cmd_id)
    }

    /// Commands the Overview Quick-Run section draws from, before pin ordering/filtering.
    pub fn quick_run_candidates(&self) -> Vec<CommandItem> {
        let mut base: Vec<&CommandItem> = self
            .commands
            .iter()
            .filter(|c| c.scope == CommandScope::Project)
            .collect();
        if base.is_empty() {
            base = self.commands.iter().collect();
        }
        base.into_iter().cloned().collect()
    }

    /// Overview Quick-Run list: pinned commands first, then the remaining project
    /// commands (falling back to all saved commands when no project commands exist).
    pub fn quick_run_commands(&self) -> Vec<CommandItem> {
        let (pinned, rest): (Vec<CommandItem>, Vec<CommandItem>) = self
            .quick_run_candidates()
            .into_iter()
            .partition(|c| self.is_command_pinned(&c.id));

        let mut ordered: Vec<CommandItem> = pinned;
        if !self.settings.quick_run_pinned_only {
            ordered.extend(rest);
        }
        ordered
    }

    pub fn toggle_pinned_command(&mut self, cmd_id: &str, cx: &mut Context<Self>) {
        match self
            .settings
            .pinned_command_ids
            .iter()
            .position(|id| id == cmd_id)
        {
            Some(pos) => {
                self.settings.pinned_command_ids.remove(pos);
            }
            None => {
                self.settings.pinned_command_ids.push(cmd_id.to_string());
            }
        }
        let _ = self.db.save_settings(&self.settings);
        cx.notify();
    }

    pub fn set_quick_run_pinned_only(&mut self, on: bool, cx: &mut Context<Self>) {
        self.settings.quick_run_pinned_only = on;
        let _ = self.db.save_settings(&self.settings);
        cx.notify();
    }

    pub fn set_quick_run_limit(&mut self, limit: QuickRunLimit, cx: &mut Context<Self>) {
        self.settings.quick_run_limit = limit;
        let _ = self.db.save_settings(&self.settings);
        cx.notify();
    }

    pub fn refresh_workflows(&mut self, cx: &mut Context<Self>) {
        let Some(machine) = self.selected_machine().cloned() else {
            return;
        };
        let machine_id = machine.id.clone();
        let machine_apps: Vec<Application> = self
            .applications
            .iter()
            .filter(|a| a.machine_id == machine_id)
            .cloned()
            .collect();

        self.workflows_loading = true;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let discovered = cx
                .background_executor()
                .spawn(async move { discover_workflows_for_machine(&machine, &machine_apps) })
                .await;

            let _ = this.update(cx, |store, cx| {
                store.workflows.retain(|w| w.machine_id != machine_id);
                store.workflows.extend(discovered);
                store.workflows_loading = false;

                if store.selected_workflow_id.as_ref().is_none_or(|id| {
                    !store
                        .workflows
                        .iter()
                        .any(|w| w.id == *id && w.machine_id == store.selected_machine_id)
                }) {
                    store.selected_workflow_id = store
                        .workflows
                        .iter()
                        .find(|w| w.machine_id == store.selected_machine_id)
                        .map(|w| w.id.clone());
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn workflows_for_machine(&self, machine_id: &str) -> Vec<&WorkflowDefinition> {
        self.workflows
            .iter()
            .filter(|w| w.machine_id == machine_id)
            .collect()
    }

    pub fn workflows_for_project(&self, app_id: &str) -> Vec<&WorkflowDefinition> {
        self.workflows
            .iter()
            .filter(|w| w.application_id.as_deref() == Some(app_id))
            .collect()
    }

    pub fn upsert_workflow_in_memory(&mut self, wf: WorkflowDefinition, cx: &mut Context<Self>) {
        if let Some(existing) = self.workflows.iter_mut().find(|w| w.id == wf.id) {
            *existing = wf.clone();
        } else {
            self.workflows.push(wf.clone());
        }
        self.selected_workflow_id = Some(wf.id);
        cx.notify();
    }

    pub fn save_workflow(
        &mut self,
        wf: WorkflowDefinition,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(machine) = self
            .machines
            .iter()
            .find(|m| m.id == wf.machine_id)
            .cloned()
        else {
            Self::toast_error("Target machine not found", window, cx);
            return;
        };

        match save_workflow_yaml(&machine, &wf) {
            Ok(_) => {
                self.upsert_workflow_in_memory(wf, cx);
                Self::toast_success("Workflow saved to YAML", window, cx);
            }
            Err(e) => {
                Self::toast_error(format!("Failed to save workflow: {}", e), window, cx);
            }
        }
    }

    pub fn delete_workflow(
        &mut self,
        workflow_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(wf) = self.workflows.iter().find(|w| w.id == workflow_id).cloned() else {
            return;
        };
        let Some(machine) = self
            .machines
            .iter()
            .find(|m| m.id == wf.machine_id)
            .cloned()
        else {
            return;
        };

        match delete_workflow_file(&machine, &wf.file_path) {
            Ok(()) => {
                self.workflows.retain(|w| w.id != workflow_id);
                self.workflow_runs.remove(workflow_id);
                if self.selected_workflow_id.as_deref() == Some(workflow_id) {
                    self.selected_workflow_id = self
                        .workflows
                        .iter()
                        .find(|w| w.machine_id == self.selected_machine_id)
                        .map(|w| w.id.clone());
                }
                Self::toast_success("Workflow deleted", window, cx);
                cx.notify();
            }
            Err(e) => {
                Self::toast_error(format!("Failed to delete workflow: {}", e), window, cx);
            }
        }
    }

    pub fn run_workflow(
        &mut self,
        workflow_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(wf) = self.workflows.iter().find(|w| w.id == workflow_id).cloned() else {
            return;
        };
        if wf.steps.is_empty() {
            Self::toast_error("Workflow has no steps to run", window, cx);
            return;
        }
        let Some(machine) = self
            .machines
            .iter()
            .find(|m| m.id == wf.machine_id)
            .cloned()
        else {
            Self::toast_error("Target machine not found", window, cx);
            return;
        };

        let total_steps = wf.steps.len();
        let exec_id = uuid::Uuid::new_v4().to_string();
        let base_dir = wf.working_dir.clone().unwrap_or_else(|| {
            if machine.is_local() {
                dirs::home_dir()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|| "~".to_string())
            } else {
                "~".to_string()
            }
        });

        let exec = Execution {
            id: exec_id.clone(),
            command_id: Some(wf.id.clone()),
            command_name: format!("Workflow: {}", wf.name),
            command_text: format!("{} ({} steps)", wf.display_path, total_steps),
            machine_id: machine.id.clone(),
            machine_name: machine.name.clone(),
            application_id: wf.application_id.clone(),
            working_dir: base_dir.clone(),
            status: ExecutionStatus::Running,
            started_at: Utc::now(),
            finished_at: None,
            exit_code: None,
            duration_ms: None,
            pid: None,
            lines: Vec::new(),
        };

        self.executions.insert(0, exec);
        self.terminal_open = true;
        self.terminal_execution_id = Some(exec_id.clone());

        self.workflow_runs.insert(
            wf.id.clone(),
            WorkflowRunState {
                status: WorkflowRunStatus::Running {
                    current_step: 1,
                    total_steps,
                },
                last_run_at: Some(Utc::now()),
                last_execution_id: Some(exec_id.clone()),
                step_statuses: vec![WorkflowStepRunStatus::Pending; total_steps],
            },
        );
        cx.notify();

        let wf_id = wf.id.clone();
        let exec_id_task = exec_id.clone();

        cx.spawn(async move |this, cx| {
            let mut overall_failed: Option<(usize, String)> = None;

            for (idx, step) in wf.steps.iter().enumerate() {
                let step_num = idx + 1;
                let step_dir = step
                    .working_dir
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| base_dir.clone());

                let _ = this.update(cx, |store, cx| {
                    if let Some(run) = store.workflow_runs.get_mut(&wf_id) {
                        run.status = WorkflowRunStatus::Running {
                            current_step: step_num,
                            total_steps,
                        };
                        if let Some(st) = run.step_statuses.get_mut(idx) {
                            *st = WorkflowStepRunStatus::Running;
                        }
                    }
                    if let Some(e) = store.executions.iter_mut().find(|e| e.id == exec_id_task) {
                        e.lines.push(OutputLine {
                            text: format!("=== Step {}/{}: {} ===", step_num, total_steps, step.name),
                            is_stderr: false,
                        });
                        e.lines.push(OutputLine {
                            text: format!("$ {}", step.run),
                            is_stderr: false,
                        });
                    }
                    cx.notify();
                });

                let started = start_command(&machine, &step_dir, &step.run, step.timeout_secs);
                let started = match started {
                    Ok(s) => s,
                    Err(err) => {
                        let _ = this.update(cx, |store, cx| {
                            if let Some(run) = store.workflow_runs.get_mut(&wf_id) {
                                if let Some(st) = run.step_statuses.get_mut(idx) {
                                    *st = WorkflowStepRunStatus::Failed;
                                }
                            }
                            if let Some(e) =
                                store.executions.iter_mut().find(|e| e.id == exec_id_task)
                            {
                                e.lines.push(OutputLine {
                                    text: format!("Failed to start step: {}", err),
                                    is_stderr: true,
                                });
                            }
                            cx.notify();
                        });
                        overall_failed = Some((step_num, err));
                        if step.on_failure == OnFailurePolicy::Abort {
                            break;
                        } else {
                            continue;
                        }
                    }
                };

                let _ = this.update(cx, |store, _| {
                    store.active_handles.insert(exec_id_task.clone(), started.handle.clone());
                });

                let mut step_ok = false;
                let mut step_err = String::new();

                while let Ok(ev) = started.rx.recv().await {
                    match ev {
                        ProcessEvent::Started { pid } => {
                            let _ = this.update(cx, |store, _| {
                                if let Some(e) =
                                    store.executions.iter_mut().find(|e| e.id == exec_id_task)
                                {
                                    e.pid = Some(pid);
                                }
                            });
                        }
                        ProcessEvent::Line { is_stderr, text } => {
                            let _ = this.update(cx, |store, cx| {
                                if let Some(e) =
                                    store.executions.iter_mut().find(|e| e.id == exec_id_task)
                                {
                                    e.lines.push(OutputLine { text, is_stderr });
                                }
                                cx.notify();
                            });
                        }
                        ProcessEvent::Finished {
                            exit_code,
                            timed_out,
                            stopped,
                            error,
                            ..
                        } => {
                            if let Some(err) = error {
                                step_err = err;
                            } else if timed_out {
                                step_err = "Step timed out".to_string();
                            } else if stopped {
                                step_err = "Step stopped".to_string();
                            } else if exit_code == Some(0) {
                                step_ok = true;
                            } else {
                                step_err = format!(
                                    "Exited with code {}",
                                    exit_code.unwrap_or(-1)
                                );
                            }
                            break;
                        }
                    }
                }

                let _ = this.update(cx, |store, cx| {
                    store.active_handles.remove(&exec_id_task);
                    if let Some(run) = store.workflow_runs.get_mut(&wf_id) {
                        if let Some(st) = run.step_statuses.get_mut(idx) {
                            *st = if step_ok {
                                WorkflowStepRunStatus::Passed
                            } else {
                                WorkflowStepRunStatus::Failed
                            };
                        }
                    }
                    cx.notify();
                });

                if !step_ok {
                    overall_failed = Some((step_num, step_err));
                    if step.on_failure == OnFailurePolicy::Abort {
                        let _ = this.update(cx, |store, cx| {
                            if let Some(run) = store.workflow_runs.get_mut(&wf_id) {
                                for st in run.step_statuses.iter_mut().skip(idx + 1) {
                                    *st = WorkflowStepRunStatus::Skipped;
                                }
                            }
                            cx.notify();
                        });
                        break;
                    }
                }
            }

            let _ = this.update(cx, |store, cx| {
                store.active_handles.remove(&exec_id_task);
                if let Some(run) = store.workflow_runs.get_mut(&wf_id) {
                    run.last_run_at = Some(Utc::now());
                    run.status = match &overall_failed {
                        None => WorkflowRunStatus::Passed,
                        Some((failed_step, err)) => WorkflowRunStatus::Failed {
                            failed_step: *failed_step,
                            error: err.clone(),
                        },
                    };
                }
                if let Some(e) = store.executions.iter_mut().find(|e| e.id == exec_id_task) {
                    e.finished_at = Some(Utc::now());
                    if overall_failed.is_none() {
                        e.status = ExecutionStatus::Success;
                        e.exit_code = Some(0);
                    } else {
                        e.status = ExecutionStatus::Failed;
                        e.exit_code = Some(1);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn toast_success(msg: impl Into<String>, window: &mut Window, cx: &mut App) {
        window.push_notification(Notification::success(msg.into()), cx);
    }

    pub fn toast_error(msg: impl Into<String>, window: &mut Window, cx: &mut App) {
        window.push_notification(Notification::error(msg.into()), cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{AuthType, MachineKind, ProjectType};
    use gpui::{AppContext, IntoElement, Render, TestAppContext, VisualTestContext, div, px, size};
    use gpui_kit::component::dialog::{Cancel, Confirm};
    use gpui_kit::component::{Root, WindowExt};

    struct DummyView;
    impl Render for DummyView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    fn setup_test_window(cx: &mut TestAppContext) -> (Entity<AppStore>, VisualTestContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
        });
        let mut store_opt = None;
        let window = cx.open_window(size(px(900.0), px(640.0)), |window, cx| {
            let store = cx.new(|_| AppStore::with_db(Database::open_in_memory().unwrap()).unwrap());
            store_opt = Some(store);
            let view = cx.new(|_| DummyView);
            Root::new(view, window, cx)
        });
        let vcx = VisualTestContext::from_window(window.into(), cx);
        (store_opt.unwrap(), vcx)
    }

    #[gpui::test]
    fn test_delete_machine_project_and_command_require_confirmation(cx: &mut TestAppContext) {
        let (store, mut vcx) = setup_test_window(cx);

        // Seed a remote machine, a project, and a command
        vcx.update(|window, cx| {
            store.update(cx, |s, cx| {
                s.save_machine(
                    Machine {
                        id: "m-remote-1".into(),
                        name: "Staging Server".into(),
                        kind: MachineKind::Remote,
                        host: "10.0.0.5".into(),
                        port: 22,
                        username: "deploy".into(),
                        auth_type: AuthType::Key,
                        identity_file: None,
                        password: None,
                        status: MachineStatus::Offline,
                        metrics: None,
                        created_at: "2026-01-01T00:00:00Z".into(),
                    },
                    window,
                    cx,
                );
                s.save_application(
                    Application {
                        id: "app-1".into(),
                        machine_id: LOCAL_MACHINE_ID.into(),
                        name: "Billing API".into(),
                        path: "/tmp/billing-api".into(),
                        project_type: ProjectType::Rust,
                        color_index: 2,
                        icon_index: 0,
                        created_at: "2026-01-01T00:00:00Z".into(),
                    },
                    window,
                    cx,
                );
                s.save_command(
                    CommandItem {
                        id: "cmd-1".into(),
                        name: "Drop Cache".into(),
                        command: "echo clear".into(),
                        description: None,
                        scope: CommandScope::Global,
                        machine_id: None,
                        application_id: None,
                        working_dir: None,
                        timeout_secs: None,
                        require_confirmation: false,
                        tags: vec![],
                        from_yaml: false,
                        script_path: None,
                        created_at: "2026-01-01T00:00:00Z".into(),
                    },
                    window,
                    cx,
                );
            });
        });
        vcx.run_until_parked();

        // 1. Command deletion: request -> Cancel keeps it -> request -> Confirm deletes it
        vcx.update(|window, cx| {
            AppStore::request_delete_command(store.clone(), "cmd-1".into(), window, cx);
            assert!(window.has_active_dialog(cx));
        });
        vcx.run_until_parked();
        vcx.update(|_, cx| {
            assert!(store.read(cx).commands.iter().any(|c| c.id == "cmd-1"));
        });
        vcx.dispatch_action(Cancel);
        vcx.run_until_parked();
        vcx.update(|window, cx| {
            assert!(!window.has_active_dialog(cx));
            assert!(store.read(cx).commands.iter().any(|c| c.id == "cmd-1"));
            AppStore::request_delete_command(store.clone(), "cmd-1".into(), window, cx);
        });
        vcx.run_until_parked();
        vcx.dispatch_action(Confirm { secondary: false });
        vcx.run_until_parked();
        vcx.update(|window, cx| {
            assert!(!window.has_active_dialog(cx));
            assert!(!store.read(cx).commands.iter().any(|c| c.id == "cmd-1"));
        });

        // 2. Project deletion: request -> Cancel keeps it -> request -> Confirm deletes it
        vcx.update(|window, cx| {
            AppStore::request_delete_application(store.clone(), "app-1".into(), window, cx);
            assert!(window.has_active_dialog(cx));
        });
        vcx.run_until_parked();
        vcx.update(|_, cx| {
            assert!(store.read(cx).applications.iter().any(|a| a.id == "app-1"));
        });
        vcx.dispatch_action(Cancel);
        vcx.run_until_parked();
        vcx.update(|window, cx| {
            assert!(store.read(cx).applications.iter().any(|a| a.id == "app-1"));
            AppStore::request_delete_application(store.clone(), "app-1".into(), window, cx);
        });
        vcx.run_until_parked();
        vcx.dispatch_action(Confirm { secondary: false });
        vcx.run_until_parked();
        vcx.update(|_, cx| {
            assert!(!store.read(cx).applications.iter().any(|a| a.id == "app-1"));
        });

        // 3. Machine deletion: request -> Cancel keeps it -> request -> Confirm deletes it
        vcx.update(|window, cx| {
            AppStore::request_delete_machine(store.clone(), "m-remote-1".into(), window, cx);
            assert!(window.has_active_dialog(cx));
        });
        vcx.run_until_parked();
        vcx.update(|_, cx| {
            assert!(store.read(cx).machines.iter().any(|m| m.id == "m-remote-1"));
        });
        vcx.dispatch_action(Cancel);
        vcx.run_until_parked();
        vcx.update(|window, cx| {
            assert!(store.read(cx).machines.iter().any(|m| m.id == "m-remote-1"));
            AppStore::request_delete_machine(store.clone(), "m-remote-1".into(), window, cx);
        });
        vcx.run_until_parked();
        vcx.dispatch_action(Confirm { secondary: false });
        vcx.run_until_parked();
        vcx.update(|_, cx| {
            assert!(!store.read(cx).machines.iter().any(|m| m.id == "m-remote-1"));
        });
    }

    #[gpui::test]
    fn test_command_with_require_confirmation_prompts_before_running(cx: &mut TestAppContext) {
        let (store, mut vcx) = setup_test_window(cx);

        // Register an offline remote machine so confirming attempts execution on it
        // (posting an offline-machine notification rather than spawning an OS thread).
        vcx.update(|_, cx| {
            store.update(cx, |s, _| {
                s.machines.push(Machine {
                    id: "m-offline".into(),
                    name: "Prod DB".into(),
                    kind: MachineKind::Remote,
                    host: "10.0.0.9".into(),
                    port: 22,
                    username: "admin".into(),
                    auth_type: AuthType::Key,
                    identity_file: None,
                    password: None,
                    status: MachineStatus::Offline,
                    metrics: None,
                    created_at: "2026-01-01T00:00:00Z".into(),
                });
            });
        });
        vcx.run_until_parked();

        let guarded_cmd = CommandItem {
            id: "cmd-guarded".into(),
            name: "Guarded Echo".into(),
            command: "echo guarded".into(),
            description: None,
            scope: CommandScope::Machine,
            machine_id: Some("m-offline".into()),
            application_id: None,
            working_dir: Some("/tmp".into()),
            timeout_secs: None,
            require_confirmation: true,
            tags: vec![],
            from_yaml: false,
            script_path: None,
            created_at: "2026-01-01T00:00:00Z".into(),
        };

        vcx.update(|window, cx| {
            store.update(cx, |s, cx| {
                s.run_command_item(&guarded_cmd, false, window, cx);
            });
            assert!(window.has_active_dialog(cx));
            // Not executed yet while waiting for confirmation
            assert_eq!(window.notifications(cx).len(), 0);
        });
        vcx.run_until_parked();

        // Cancel prevents execution completely
        vcx.dispatch_action(Cancel);
        vcx.run_until_parked();
        vcx.update(|window, cx| {
            assert!(!window.has_active_dialog(cx));
            assert_eq!(window.notifications(cx).len(), 0);
            store.update(cx, |s, cx| {
                s.run_command_item(&guarded_cmd, false, window, cx);
            });
        });
        vcx.run_until_parked();

        // Confirm invokes execute_command_item_now (which notifies about offline machine)
        vcx.dispatch_action(Confirm { secondary: false });
        vcx.run_until_parked();
        vcx.update(|window, cx| {
            assert!(!window.has_active_dialog(cx));
            assert_eq!(window.notifications(cx).len(), 1);
        });
    }

    #[test]
    fn test_local_metrics_and_open_ports_scan() {
        let metrics = crate::features::machine_ops::fetch_local_metrics();
        assert!(!metrics.hostname.is_empty());
        assert!(metrics.cpu_cores >= 1);

        let local_machine = Machine {
            id: LOCAL_MACHINE_ID.into(),
            name: "Local Machine".into(),
            kind: MachineKind::Local,
            host: "localhost".into(),
            port: 22,
            username: "user".into(),
            auth_type: AuthType::Key,
            identity_file: None,
            password: None,
            status: MachineStatus::Online,
            metrics: Some(metrics),
            created_at: "2026-01-01T00:00:00Z".into(),
        };
        let ports = crate::features::machine_ops::scan_open_ports(&local_machine);
        assert!(ports.is_ok());
    }

    #[gpui::test]
    fn test_quick_run_pinned_only_stays_recoverable(cx: &mut TestAppContext) {
        let (store, mut vcx) = setup_test_window(cx);
        let cmd = |id: &str| CommandItem {
            id: id.into(),
            name: id.into(),
            command: "echo hi".into(),
            description: None,
            scope: CommandScope::Global,
            machine_id: None,
            application_id: None,
            working_dir: None,
            timeout_secs: None,
            require_confirmation: false,
            tags: vec![],
            from_yaml: false,
            script_path: None,
            created_at: "2026-01-01T00:00:00Z".into(),
        };

        vcx.update(|window, cx| {
            store.update(cx, |s, cx| {
                s.save_command(cmd("cmd-a"), window, cx);
                s.save_command(cmd("cmd-b"), window, cx);
            });
        });
        vcx.run_until_parked();

        vcx.update(|_, cx| {
            let state = store.read(cx);
            assert_eq!(state.quick_run_candidates().len(), 2);
            assert_eq!(state.quick_run_commands().len(), 2);
        });

        // Filtering to pinned-only with nothing pinned is the empty case the overview
        // must keep actionable instead of hiding the whole section.
        vcx.update(|_, cx| {
            store.update(cx, |s, cx| s.set_quick_run_pinned_only(true, cx));
            assert!(store.read(cx).quick_run_commands().is_empty());
        });

        // Pinning from the empty state brings the row back and floats it to the top.
        vcx.update(|_, cx| {
            store.update(cx, |s, cx| s.toggle_pinned_command("cmd-b", cx));
            let ids = store
                .read(cx)
                .quick_run_commands()
                .into_iter()
                .map(|c| c.id)
                .collect::<Vec<_>>();
            assert_eq!(ids, vec!["cmd-b".to_string()]);
        });
    }
}
