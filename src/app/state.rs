use crate::entities::{
    AppSettings, Application, CommandItem, CommandScope, Execution, ExecutionStatus, Machine,
    MachineStatus, OutputLine, ShortcutAction, ThemePreference,
};
use crate::features::{
    command_ops::start_command,
    machine_ops::{connect_remote_and_fetch_metrics, fetch_local_metrics},
    yaml_sync::{parse_yaml_commands, resolve_yaml_path, write_project_yaml},
};
use crate::shared::db::{Database, DbStats, LOCAL_MACHINE_ID};
use crate::shared::process::{ProcessEvent, ProcessHandle};
use crate::shared::theme::apply_theme;
use gpui::{App, Context, Window};
use gpui_kit::component::WindowExt;
use gpui_kit::component::notification::Notification;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppRoute {
    Overview,
    MachineOverview,
    Projects,
    ProjectDetail(String),
    Commands,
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

    pub terminal_open: bool,
    pub terminal_execution_id: Option<String>,
    pub command_center_open: bool,
    pub recording_shortcut: Option<ShortcutAction>,
}

impl AppStore {
    pub fn new() -> Result<Self, String> {
        let db = Database::open()?;
        let machines = db.list_machines()?;
        let applications = db.list_applications()?;
        let commands = db.list_commands()?;
        let settings = db.load_settings();

        let selected_machine_id = machines
            .first()
            .map(|m| m.id.clone())
            .unwrap_or_else(|| LOCAL_MACHINE_ID.to_string());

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
            terminal_open: false,
            terminal_execution_id: None,
            command_center_open: false,
            recording_shortcut: None,
        })
    }

    pub fn init_startup(&mut self, cx: &mut Context<Self>) {
        // Refresh local machine metrics
        self.refresh_local_metrics(cx);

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
        self.selected_machine_id = machine_id;
        self.selected_application_id = None;
        if matches!(self.route, AppRoute::Overview | AppRoute::ProjectDetail(_)) {
            self.route = AppRoute::MachineOverview;
        }
        cx.notify();
    }

    pub fn select_application(&mut self, app_id: Option<String>, open_detail: bool, cx: &mut Context<Self>) {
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

    pub fn navigate(&mut self, route: AppRoute, cx: &mut Context<Self>) {
        if let AppRoute::ProjectDetail(ref id) = route {
            self.selected_application_id = Some(id.clone());
        } else if !matches!(route, AppRoute::Commands) {
            if matches!(route, AppRoute::Overview | AppRoute::MachineOverview) {
                self.selected_application_id = None;
            }
        }
        self.route = route;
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
                if let Some(m) = store
                    .machines
                    .iter_mut()
                    .find(|m| m.id == LOCAL_MACHINE_ID)
                {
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

    pub fn delete_machine(&mut self, machine_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.disconnect_machine(machine_id, cx);
        if let Err(e) = self.db.delete_machine(machine_id) {
            Self::toast_error(e, window, cx);
            return;
        }
        self.machines.retain(|m| m.id != machine_id);
        self.applications.retain(|a| a.machine_id != machine_id);
        if self.selected_machine_id == machine_id {
            self.selected_machine_id = LOCAL_MACHINE_ID.to_string();
        }
        Self::toast_success("Machine deleted", window, cx);
        cx.notify();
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

    pub fn sync_yaml_from_disk_for_app(&mut self, app: &Application, cx: &mut Context<Self>) {
        let Some(machine) = self.machines.iter().find(|m| m.id == app.machine_id).cloned() else {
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

    pub fn save_command(
        &mut self,
        cmd: CommandItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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

    pub fn delete_command(
        &mut self,
        cmd_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
        if let Some(aid) = app_id {
            self.write_back_project_yaml(&aid);
        }
        Self::toast_success("Command deleted", window, cx);
        cx.notify();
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
        };

        self.executions.insert(0, exec);
        self.active_handles.insert(exec_id.clone(), started.handle);
        if open_in_terminal {
            self.terminal_open = true;
        }
        self.terminal_execution_id = Some(exec_id.clone());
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

    pub fn toast_success(msg: impl Into<String>, window: &mut Window, cx: &mut App) {
        window.push_notification(Notification::success(msg.into()), cx);
    }

    pub fn toast_error(msg: impl Into<String>, window: &mut Window, cx: &mut App) {
        window.push_notification(Notification::error(msg.into()), cx);
    }
}
