use crate::entities::{
    AppSettings, Application, AuthType, CommandItem, CommandScope, CustomService, Machine,
    MachineKind, MachineStatus, ProjectType, ServiceManager,
};
use chrono::Utc;
use rusqlite::{Connection, params};
use std::path::PathBuf;

pub const LOCAL_MACHINE_ID: &str = "local-host";

#[derive(Debug, Clone)]
pub struct DbStats {
    pub path: String,
    pub size_bytes: u64,
    pub machine_count: usize,
    pub application_count: usize,
    pub command_count: usize,
}

pub struct Database {
    conn: Connection,
    path: PathBuf,
}

impl Database {
    pub fn open() -> Result<Self, String> {
        let base_dir = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("servolio");
        std::fs::create_dir_all(&base_dir)
            .map_err(|e| format!("Failed to create app data directory: {}", e))?;
        let db_path = base_dir.join("servolio.db");
        let conn = Connection::open(&db_path)
            .map_err(|e| format!("Failed to open SQLite database: {}", e))?;

        let db = Self {
            conn,
            path: db_path,
        };
        db.migrate()?;
        db.ensure_local_machine()?;
        Ok(db)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory()
            .map_err(|e| format!("Failed to open in-memory SQLite database: {}", e))?;
        let db = Self {
            conn,
            path: PathBuf::from(":memory:"),
        };
        db.migrate()?;
        db.ensure_local_machine()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<(), String> {
        self.conn
            .execute_batch(
                "
                PRAGMA foreign_keys = ON;

                CREATE TABLE IF NOT EXISTS machines (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    kind TEXT NOT NULL,
                    host TEXT NOT NULL,
                    port INTEGER NOT NULL DEFAULT 22,
                    username TEXT NOT NULL,
                    auth_type TEXT NOT NULL DEFAULT 'key',
                    identity_file TEXT,
                    password TEXT,
                    created_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS applications (
                    id TEXT PRIMARY KEY,
                    machine_id TEXT NOT NULL,
                    name TEXT NOT NULL,
                    path TEXT NOT NULL,
                    project_type TEXT NOT NULL DEFAULT 'generic',
                    color_index INTEGER NOT NULL DEFAULT 12,
                    icon_index INTEGER NOT NULL DEFAULT 0,
                    created_at TEXT NOT NULL,
                    FOREIGN KEY (machine_id) REFERENCES machines(id) ON DELETE CASCADE
                );

                CREATE TABLE IF NOT EXISTS commands (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    command TEXT NOT NULL,
                    description TEXT,
                    scope TEXT NOT NULL DEFAULT 'global',
                    machine_id TEXT,
                    application_id TEXT,
                    working_dir TEXT,
                    timeout_secs INTEGER,
                    require_confirmation INTEGER NOT NULL DEFAULT 0,
                    tags_json TEXT NOT NULL DEFAULT '[]',
                    from_yaml INTEGER NOT NULL DEFAULT 0,
                    script_path TEXT,
                    created_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS custom_services (
                    id TEXT PRIMARY KEY,
                    machine_id TEXT NOT NULL,
                    name TEXT NOT NULL,
                    description TEXT NOT NULL DEFAULT '',
                    port INTEGER,
                    manager TEXT NOT NULL DEFAULT 'custom',
                    unit TEXT NOT NULL DEFAULT '',
                    start_command TEXT,
                    stop_command TEXT,
                    restart_command TEXT,
                    created_at TEXT NOT NULL,
                    FOREIGN KEY (machine_id) REFERENCES machines(id) ON DELETE CASCADE
                );

                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );
                ",
            )
            .map_err(|e| format!("Migration failed: {}", e))
    }

    fn ensure_local_machine(&self) -> Result<(), String> {
        let hostname = std::env::var("HOSTNAME")
            .or_else(|_| std::env::var("COMPUTERNAME"))
            .unwrap_or_else(|_| "Local Machine".to_string());
        let username = std::env::var("USER")
            .or_else(|_| std::env::var("USERNAME"))
            .unwrap_or_else(|_| "user".to_string());

        let exists: bool = self
            .conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM machines WHERE id = ?1)",
                params![LOCAL_MACHINE_ID],
                |row| row.get(0),
            )
            .unwrap_or(false);

        if !exists {
            self.conn
                .execute(
                    "INSERT INTO machines (id, name, kind, host, port, username, auth_type, created_at)
                     VALUES (?1, ?2, 'local', 'localhost', 22, ?3, 'key', ?4)",
                    params![LOCAL_MACHINE_ID, hostname, username, Utc::now().to_rfc3339()],
                )
                .map_err(|e| format!("Failed to register local machine: {}", e))?;
        }
        Ok(())
    }

    pub fn list_machines(&self) -> Result<Vec<Machine>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, name, kind, host, port, username, auth_type, identity_file, password, created_at
                 FROM machines ORDER BY CASE WHEN kind = 'local' THEN 0 ELSE 1 END, name ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map([], |row| {
                let kind_str: String = row.get(2)?;
                let kind = if kind_str == "local" {
                    MachineKind::Local
                } else {
                    MachineKind::Remote
                };
                let auth_str: String = row.get(6)?;
                let status = if kind == MachineKind::Local {
                    MachineStatus::Online
                } else {
                    MachineStatus::Offline
                };
                Ok(Machine {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    kind,
                    host: row.get(3)?,
                    port: row.get::<_, i64>(4)? as u16,
                    username: row.get(5)?,
                    auth_type: AuthType::from_str(&auth_str),
                    identity_file: row.get(7)?,
                    password: row.get(8)?,
                    status,
                    metrics: None,
                    created_at: row.get(9)?,
                })
            })
            .map_err(|e| e.to_string())?;

        let mut list = Vec::new();
        for r in rows {
            list.push(r.map_err(|e| e.to_string())?);
        }
        Ok(list)
    }

    pub fn upsert_machine(&self, m: &Machine) -> Result<(), String> {
        let kind_str = if m.is_local() { "local" } else { "remote" };
        self.conn
            .execute(
                "INSERT INTO machines (id, name, kind, host, port, username, auth_type, identity_file, password, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(id) DO UPDATE SET
                    name = excluded.name,
                    host = excluded.host,
                    port = excluded.port,
                    username = excluded.username,
                    auth_type = excluded.auth_type,
                    identity_file = excluded.identity_file,
                    password = excluded.password",
                params![
                    m.id,
                    m.name,
                    kind_str,
                    m.host,
                    m.port as i64,
                    m.username,
                    m.auth_type.as_str(),
                    m.identity_file,
                    m.password,
                    m.created_at,
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_machine(&self, id: &str) -> Result<(), String> {
        if id == LOCAL_MACHINE_ID {
            return Err("Cannot delete the local machine".to_string());
        }
        self.conn
            .execute(
                "DELETE FROM custom_services WHERE machine_id = ?1",
                params![id],
            )
            .map_err(|e| e.to_string())?;
        self.conn
            .execute("DELETE FROM machines WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list_custom_services(&self) -> Result<Vec<CustomService>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, machine_id, name, description, port, manager, unit,
                        start_command, stop_command, restart_command, created_at
                 FROM custom_services ORDER BY name ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map([], |row| {
                let manager_str: String = row.get(5)?;
                let port: Option<i64> = row.get(4)?;
                Ok(CustomService {
                    id: row.get(0)?,
                    machine_id: row.get(1)?,
                    name: row.get(2)?,
                    description: row.get(3)?,
                    port: port.map(|p| p as u16),
                    manager: ServiceManager::from_str(&manager_str),
                    unit: row.get(6)?,
                    start_command: row.get(7)?,
                    stop_command: row.get(8)?,
                    restart_command: row.get(9)?,
                    created_at: row.get(10)?,
                })
            })
            .map_err(|e| e.to_string())?;

        let mut list = Vec::new();
        for r in rows {
            list.push(r.map_err(|e| e.to_string())?);
        }
        Ok(list)
    }

    pub fn upsert_custom_service(&self, s: &CustomService) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO custom_services (
                    id, machine_id, name, description, port, manager, unit,
                    start_command, stop_command, restart_command, created_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                 ON CONFLICT(id) DO UPDATE SET
                    machine_id = excluded.machine_id,
                    name = excluded.name,
                    description = excluded.description,
                    port = excluded.port,
                    manager = excluded.manager,
                    unit = excluded.unit,
                    start_command = excluded.start_command,
                    stop_command = excluded.stop_command,
                    restart_command = excluded.restart_command",
                params![
                    s.id,
                    s.machine_id,
                    s.name,
                    s.description,
                    s.port.map(|p| p as i64),
                    s.manager.as_str(),
                    s.unit,
                    s.start_command,
                    s.stop_command,
                    s.restart_command,
                    s.created_at,
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_custom_service(&self, id: &str) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM custom_services WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list_applications(&self) -> Result<Vec<Application>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, machine_id, name, path, project_type, color_index, icon_index, created_at
                 FROM applications ORDER BY name ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map([], |row| {
                let pt: String = row.get(4)?;
                Ok(Application {
                    id: row.get(0)?,
                    machine_id: row.get(1)?,
                    name: row.get(2)?,
                    path: row.get(3)?,
                    project_type: ProjectType::from_str(&pt),
                    color_index: row.get::<_, i64>(5)? as usize,
                    icon_index: row.get::<_, i64>(6)? as usize,
                    created_at: row.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;

        let mut list = Vec::new();
        for r in rows {
            list.push(r.map_err(|e| e.to_string())?);
        }
        Ok(list)
    }

    pub fn upsert_application(&self, app: &Application) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO applications (id, machine_id, name, path, project_type, color_index, icon_index, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(id) DO UPDATE SET
                    machine_id = excluded.machine_id,
                    name = excluded.name,
                    path = excluded.path,
                    project_type = excluded.project_type,
                    color_index = excluded.color_index,
                    icon_index = excluded.icon_index",
                params![
                    app.id,
                    app.machine_id,
                    app.name,
                    app.path,
                    app.project_type.label(),
                    app.color_index as i64,
                    app.icon_index as i64,
                    app.created_at,
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_application(&self, id: &str) -> Result<(), String> {
        self.conn
            .execute(
                "DELETE FROM commands WHERE application_id = ?1",
                params![id],
            )
            .map_err(|e| e.to_string())?;
        self.conn
            .execute("DELETE FROM applications WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list_commands(&self) -> Result<Vec<CommandItem>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, name, command, description, scope, machine_id, application_id,
                        working_dir, timeout_secs, require_confirmation, tags_json, from_yaml,
                        script_path, created_at
                 FROM commands ORDER BY name ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map([], |row| {
                let scope_str: String = row.get(4)?;
                let tags_json: String = row.get(10)?;
                let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
                let timeout: Option<i64> = row.get(8)?;
                Ok(CommandItem {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    command: row.get(2)?,
                    description: row.get(3)?,
                    scope: CommandScope::from_str(&scope_str),
                    machine_id: row.get(5)?,
                    application_id: row.get(6)?,
                    working_dir: row.get(7)?,
                    timeout_secs: timeout.map(|v| v as u64),
                    require_confirmation: row.get::<_, i64>(9)? != 0,
                    tags,
                    from_yaml: row.get::<_, i64>(11)? != 0,
                    script_path: row.get(12)?,
                    created_at: row.get(13)?,
                })
            })
            .map_err(|e| e.to_string())?;

        let mut list = Vec::new();
        for r in rows {
            list.push(r.map_err(|e| e.to_string())?);
        }
        Ok(list)
    }

    pub fn upsert_command(&self, c: &CommandItem) -> Result<(), String> {
        let tags_json = serde_json::to_string(&c.tags).unwrap_or_else(|_| "[]".to_string());
        self.conn
            .execute(
                "INSERT INTO commands (
                    id, name, command, description, scope, machine_id, application_id,
                    working_dir, timeout_secs, require_confirmation, tags_json, from_yaml,
                    script_path, created_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
                 ON CONFLICT(id) DO UPDATE SET
                    name = excluded.name,
                    command = excluded.command,
                    description = excluded.description,
                    scope = excluded.scope,
                    machine_id = excluded.machine_id,
                    application_id = excluded.application_id,
                    working_dir = excluded.working_dir,
                    timeout_secs = excluded.timeout_secs,
                    require_confirmation = excluded.require_confirmation,
                    tags_json = excluded.tags_json,
                    from_yaml = excluded.from_yaml,
                    script_path = excluded.script_path",
                params![
                    c.id,
                    c.name,
                    c.command,
                    c.description,
                    c.scope.label(),
                    c.machine_id,
                    c.application_id,
                    c.working_dir,
                    c.timeout_secs.map(|v| v as i64),
                    if c.require_confirmation { 1 } else { 0 },
                    tags_json,
                    if c.from_yaml { 1 } else { 0 },
                    c.script_path,
                    c.created_at,
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_command(&self, id: &str) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM commands WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn load_settings(&self) -> AppSettings {
        let result: Result<String, _> = self.conn.query_row(
            "SELECT value FROM settings WHERE key = 'app_settings'",
            [],
            |row| row.get(0),
        );
        match result {
            Ok(json) => serde_json::from_str(&json).unwrap_or_default(),
            Err(_) => AppSettings::default(),
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), String> {
        let json = serde_json::to_string(settings).map_err(|e| e.to_string())?;
        self.conn
            .execute(
                "INSERT INTO settings (key, value) VALUES ('app_settings', ?1)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![json],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn stats(&self) -> DbStats {
        let size_bytes = std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0);
        let machine_count: usize = self
            .conn
            .query_row("SELECT COUNT(*) FROM machines", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0) as usize;
        let application_count: usize = self
            .conn
            .query_row("SELECT COUNT(*) FROM applications", [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap_or(0) as usize;
        let command_count: usize = self
            .conn
            .query_row("SELECT COUNT(*) FROM commands", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0) as usize;

        DbStats {
            path: self.path.to_string_lossy().to_string(),
            size_bytes,
            machine_count,
            application_count,
            command_count,
        }
    }
}
