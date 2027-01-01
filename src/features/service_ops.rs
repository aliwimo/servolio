use crate::entities::{CustomService, Machine, ServiceAction, ServiceEntry, ServiceManager};
use crate::shared::ssh::{build_ssh_command, shell_escape};
use std::collections::HashMap;
use std::process::Command;

struct ServiceDef {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    port: Option<u16>,
    brew: &'static [&'static str],
    systemd: &'static [&'static str],
    bins: &'static [&'static str],
    procs: &'static [&'static str],
}

const SERVICE_CATALOG: &[ServiceDef] = &[
    ServiceDef {
        id: "postgresql",
        name: "PostgreSQL",
        description: "Relational database",
        port: Some(5432),
        brew: &[
            "postgresql@17",
            "postgresql@16",
            "postgresql@15",
            "postgresql@14",
            "postgresql@13",
            "postgresql",
        ],
        systemd: &["postgresql"],
        bins: &["postgres", "psql"],
        procs: &["postgres"],
    },
    ServiceDef {
        id: "mysql",
        name: "MySQL",
        description: "Relational database",
        port: Some(3306),
        brew: &["mysql"],
        systemd: &["mysql", "mysqld"],
        bins: &["mysqld", "mysql"],
        procs: &["mysqld"],
    },
    ServiceDef {
        id: "mariadb",
        name: "MariaDB",
        description: "Relational database",
        port: Some(3306),
        brew: &["mariadb"],
        systemd: &["mariadb"],
        bins: &["mariadbd"],
        procs: &["mariadbd"],
    },
    ServiceDef {
        id: "redis",
        name: "Redis",
        description: "In-memory key-value store",
        port: Some(6379),
        brew: &["redis"],
        systemd: &["redis-server", "redis"],
        bins: &["redis-server"],
        procs: &["redis-server"],
    },
    ServiceDef {
        id: "mongodb",
        name: "MongoDB",
        description: "Document database",
        port: Some(27017),
        brew: &[
            "mongodb-community@8.0",
            "mongodb-community@7.0",
            "mongodb-community@6.0",
            "mongodb-community",
        ],
        systemd: &["mongod"],
        bins: &["mongod"],
        procs: &["mongod"],
    },
    ServiceDef {
        id: "memcached",
        name: "Memcached",
        description: "Distributed memory cache",
        port: Some(11211),
        brew: &["memcached"],
        systemd: &["memcached"],
        bins: &["memcached"],
        procs: &["memcached"],
    },
    ServiceDef {
        id: "rabbitmq",
        name: "RabbitMQ",
        description: "Message broker",
        port: Some(5672),
        brew: &["rabbitmq"],
        systemd: &["rabbitmq-server"],
        bins: &["rabbitmq-server", "rabbitmqctl"],
        procs: &["rabbitmq"],
    },
    ServiceDef {
        id: "nginx",
        name: "Nginx",
        description: "Web server and reverse proxy",
        port: Some(80),
        brew: &["nginx"],
        systemd: &["nginx"],
        bins: &["nginx"],
        procs: &["nginx"],
    },
    ServiceDef {
        id: "apache",
        name: "Apache HTTP Server",
        description: "Web server",
        port: Some(80),
        brew: &["httpd"],
        systemd: &["apache2", "httpd"],
        bins: &["httpd", "apache2"],
        procs: &["httpd", "apache2"],
    },
];

/// Builds a POSIX shell probe covering the catalog plus user-defined custom services.
fn build_probe_script_with(custom: &[CustomService]) -> String {
    let mut script = String::from(
        r#"LC_ALL=C
brew_out=""
if command -v brew >/dev/null 2>&1; then
  brew_out=$(brew services list 2>/dev/null)
fi
has_systemctl=0
if command -v systemctl >/dev/null 2>&1; then
  has_systemctl=1
fi
unit_file_exists() {
  for d in /etc/systemd/system /lib/systemd/system /usr/lib/systemd/system; do
    if [ -f "$d/$1.service" ]; then
      return 0
    fi
  done
  return 1
}
check() {
  id="$1"; brew_formulas="$2"; sys_units="$3"; bins="$4"; procs="$5"
  installed=0; running=0; manager="none"; unit=""
  if [ -n "$brew_out" ]; then
    for f in $brew_formulas; do
      st=$(printf '%s\n' "$brew_out" | awk -v n="$f" 'NR>1 && $1==n {print $2; exit}')
      if [ -n "$st" ]; then
        installed=1; manager="brew"; unit="$f"
        case "$st" in started|running) running=1 ;; esac
        break
      fi
    done
  fi
  if [ "$installed" = 0 ] && [ "$has_systemctl" = 1 ]; then
    for u in $sys_units; do
      ls=$(systemctl show -p LoadState --value "$u" 2>/dev/null)
      if [ "$ls" = "loaded" ] || { [ -z "$ls" ] && unit_file_exists "$u"; }; then
        installed=1; manager="systemd"; unit="$u"
        ast=$(systemctl is-active "$u" 2>/dev/null)
        if [ "$ast" = "active" ]; then running=1; fi
        break
      fi
    done
  fi
  if [ "$installed" = 0 ]; then
    for b in $bins; do
      if command -v "$b" >/dev/null 2>&1; then
        installed=1; manager="manual"; unit=""; break
      fi
    done
  fi
  if [ "$installed" = 1 ] && [ "$running" = 0 ]; then
    for p in $procs; do
      if pgrep -f "$p" >/dev/null 2>&1; then
        running=1; break
      fi
    done
  fi
  printf '%s|%s|%s|%s|%s\n' "$id" "$installed" "$running" "$manager" "$unit"
}
check_custom() {
  id="$1"; manager="$2"; unit="$3"; pattern="$4"
  installed=1; running=0
  if [ "$manager" = "brew" ]; then
    if [ -n "$brew_out" ]; then
      st=$(printf '%s\n' "$brew_out" | awk -v n="$unit" 'NR>1 && $1==n {print $2; exit}')
      if [ -n "$st" ]; then
        case "$st" in started|running) running=1 ;; esac
      else
        installed=0
      fi
    else
      installed=0
    fi
  elif [ "$manager" = "systemd" ]; then
    if [ "$has_systemctl" = 1 ]; then
      ls=$(systemctl show -p LoadState --value "$unit" 2>/dev/null)
      if [ "$ls" = "loaded" ] || { [ -z "$ls" ] && unit_file_exists "$unit"; }; then
        ast=$(systemctl is-active "$unit" 2>/dev/null)
        if [ "$ast" = "active" ]; then running=1; fi
      else
        installed=0
      fi
    else
      installed=0
    fi
  else
    if [ -n "$pattern" ] && pgrep -f "$pattern" >/dev/null 2>&1; then
      running=1
    fi
  fi
  printf '%s|%s|%s|%s|%s\n' "$id" "$installed" "$running" "$manager" "$unit"
}
"#,
    );

    for def in SERVICE_CATALOG {
        script.push_str(&format!(
            "check {} {} {} {} {}\n",
            shell_escape(def.id),
            shell_escape(&def.brew.join(" ")),
            shell_escape(&def.systemd.join(" ")),
            shell_escape(&def.bins.join(" ")),
            shell_escape(&def.procs.join(" ")),
        ));
    }
    for svc in custom {
        let manager = match svc.manager {
            ServiceManager::Brew => "brew",
            ServiceManager::Systemd => "systemd",
            _ => "custom",
        };
        let pattern = svc.unit.clone();
        script.push_str(&format!(
            "check_custom {} {} {} {}\n",
            shell_escape(&svc.id),
            shell_escape(manager),
            shell_escape(&svc.unit),
            shell_escape(&pattern),
        ));
    }
    script
}

type ProbeMap = HashMap<String, (bool, bool, ServiceManager, String)>;

fn parse_probe_map(raw: &str) -> ProbeMap {
    let mut parsed: ProbeMap = HashMap::new();
    for line in raw.lines() {
        let parts: Vec<&str> = line.trim().split('|').collect();
        if parts.len() < 5 {
            continue;
        }
        let id = parts[0].trim();
        if id.is_empty() {
            continue;
        }
        parsed.insert(
            id.to_string(),
            (
                parts[1].trim() == "1",
                parts[2].trim() == "1",
                ServiceManager::from_str(parts[3].trim()),
                parts[4].trim().to_string(),
            ),
        );
    }
    parsed
}

pub fn parse_probe_output(raw: &str, machine: &Machine) -> Vec<ServiceEntry> {
    let parsed = parse_probe_map(raw);

    SERVICE_CATALOG
        .iter()
        .map(|def| {
            let (installed, running, manager, unit) = parsed.get(def.id).cloned().unwrap_or((
                false,
                false,
                ServiceManager::Unknown,
                String::new(),
            ));
            ServiceEntry {
                machine_id: machine.id.clone(),
                machine_name: machine.name.clone(),
                id: def.id.to_string(),
                name: def.name.to_string(),
                description: def.description.to_string(),
                port: def.port,
                installed,
                running,
                manager,
                unit,
                custom_id: None,
                start_command: None,
                stop_command: None,
                restart_command: None,
            }
        })
        .collect()
}

pub fn parse_custom_probe_output(
    raw: &str,
    machine: &Machine,
    custom: &[CustomService],
) -> Vec<ServiceEntry> {
    let parsed = parse_probe_map(raw);
    custom
        .iter()
        .map(|svc| {
            let default_installed = svc.manager == ServiceManager::Custom;
            let (installed, running, manager, unit) = parsed.get(&svc.id).cloned().unwrap_or((
                default_installed,
                false,
                svc.manager,
                svc.unit.clone(),
            ));
            ServiceEntry {
                machine_id: machine.id.clone(),
                machine_name: machine.name.clone(),
                id: svc.id.clone(),
                name: svc.name.clone(),
                description: svc.description.clone(),
                port: svc.port,
                installed,
                running,
                manager,
                unit,
                custom_id: Some(svc.id.clone()),
                start_command: svc.start_command.clone(),
                stop_command: svc.stop_command.clone(),
                restart_command: svc.restart_command.clone(),
            }
        })
        .collect()
}

fn run_machine_shell(machine: &Machine, script: &str) -> Result<String, String> {
    if machine.is_local() {
        let out = Command::new("sh")
            .arg("-c")
            .arg(script)
            .output()
            .map_err(|e| format!("Failed to run shell: {}", e))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).to_string())
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() {
                format!("Command exited with status {}", out.status)
            } else {
                err
            })
        }
    } else {
        let (mut cmd, _guard) = build_ssh_command(machine, script)?;
        let out = cmd.output().map_err(|e| format!("SSH error: {}", e))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).to_string())
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() {
                format!("SSH exited with status {}", out.status)
            } else {
                err
            })
        }
    }
}

/// Discovers catalog services plus user-defined custom services for a machine.
pub fn scan_services_with_custom(
    machine: &Machine,
    custom: &[CustomService],
) -> Result<Vec<ServiceEntry>, String> {
    if !machine.is_local() && !machine.status.is_online() {
        return Ok(Vec::new());
    }
    let script = build_probe_script_with(custom);
    let output = run_machine_shell(machine, &script)?;
    let mut entries = parse_probe_output(&output, machine);
    entries.extend(parse_custom_probe_output(&output, machine, custom));
    Ok(entries)
}

fn custom_action_command(entry: &ServiceEntry, action: ServiceAction) -> Result<String, String> {
    let clean = |opt: &Option<String>| {
        opt.as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    let start = clean(&entry.start_command);
    let stop = clean(&entry.stop_command);
    let restart = clean(&entry.restart_command);

    match action {
        ServiceAction::Start => {
            start.ok_or_else(|| format!("No start command configured for {}", entry.name))
        }
        ServiceAction::Stop => {
            stop.ok_or_else(|| format!("No stop command configured for {}", entry.name))
        }
        ServiceAction::Restart => match restart {
            Some(cmd) => Ok(cmd),
            None => match (stop, start) {
                (Some(s), Some(st)) => Ok(format!("({}) && ({})", s, st)),
                (None, Some(st)) => Ok(st),
                (Some(_), None) => Err(format!("No start command configured for {}", entry.name)),
                (None, None) => Err(format!("No restart command configured for {}", entry.name)),
            },
        },
    }
}

/// Starts, stops, or restarts a managed service on the machine
/// (`brew services`, `systemctl`, or custom shell commands).
pub fn apply_service_action(
    machine: &Machine,
    entry: &ServiceEntry,
    action: ServiceAction,
) -> Result<(), String> {
    if !machine.is_local() && !machine.status.is_online() {
        return Err(format!("Machine '{}' is offline", machine.name));
    }
    let verb = action.verb();
    let unit = shell_escape(&entry.unit);
    let script = match entry.manager {
        ServiceManager::Brew => format!("brew services {} {}", verb, unit),
        ServiceManager::Systemd => format!(
            "if systemctl {action} {unit} >/dev/null 2>&1; then \
               echo ok; \
             elif sudo -n systemctl {action} {unit} >/dev/null 2>&1; then \
               echo ok; \
             else \
               systemctl {action} {unit} >&2; exit 1; \
             fi",
            action = verb,
            unit = unit
        ),
        ServiceManager::Custom => {
            let cmd = custom_action_command(entry, action)?;
            format!("{}\n", cmd)
        }
        _ => {
            return Err(format!(
                "{} is not managed by Homebrew, systemd, or custom commands",
                entry.name
            ));
        }
    };
    let output = run_machine_shell(machine, &script)?;
    if entry.manager == ServiceManager::Systemd
        && !output.trim().is_empty()
        && output.trim() != "ok"
    {
        return Err(output.trim().to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{AuthType, MachineKind, MachineStatus};

    fn test_machine() -> Machine {
        Machine {
            id: "local-host".into(),
            name: "Local Machine".into(),
            kind: MachineKind::Local,
            host: "localhost".into(),
            port: 22,
            username: "user".into(),
            auth_type: AuthType::Key,
            identity_file: None,
            password: None,
            status: MachineStatus::Online,
            metrics: None,
            created_at: "2026-01-01T00:00:00Z".into(),
        }
    }

    #[test]
    fn parse_probe_output_builds_full_catalog() {
        let machine = test_machine();
        let raw = "postgresql|1|1|brew|postgresql@16\nredis|1|0|systemd|redis-server\n";
        let entries = parse_probe_output(raw, &machine);
        assert_eq!(entries.len(), SERVICE_CATALOG.len());

        let pg = entries.iter().find(|e| e.id == "postgresql").unwrap();
        assert!(pg.installed && pg.running);
        assert_eq!(pg.manager, ServiceManager::Brew);
        assert_eq!(pg.unit, "postgresql@16");
        assert!(pg.can_toggle());
        assert!(pg.can_restart());
        assert!(!pg.is_custom());

        let redis = entries.iter().find(|e| e.id == "redis").unwrap();
        assert!(redis.installed && !redis.running);
        assert_eq!(redis.manager, ServiceManager::Systemd);
        assert_eq!(redis.unit, "redis-server");

        let mysql = entries.iter().find(|e| e.id == "mysql").unwrap();
        assert!(!mysql.installed && !mysql.running);
        assert!(!mysql.can_toggle());
    }

    #[test]
    fn parse_custom_probe_output_builds_entries() {
        let machine = test_machine();
        let custom = vec![
            CustomService {
                id: "svc-1".into(),
                machine_id: machine.id.clone(),
                name: "API Worker".into(),
                description: "Background jobs".into(),
                port: Some(8080),
                manager: ServiceManager::Custom,
                unit: "api-worker".into(),
                start_command: Some("run-worker".into()),
                stop_command: Some("kill-worker".into()),
                restart_command: None,
                created_at: "2026-01-01T00:00:00Z".into(),
            },
            CustomService {
                id: "svc-2".into(),
                machine_id: machine.id.clone(),
                name: "Queue".into(),
                description: String::new(),
                port: None,
                manager: ServiceManager::Systemd,
                unit: "queue".into(),
                start_command: None,
                stop_command: None,
                restart_command: None,
                created_at: "2026-01-01T00:00:00Z".into(),
            },
        ];
        let raw = "svc-1|1|1|custom|api-worker\nsvc-2|1|0|systemd|queue\n";
        let entries = parse_custom_probe_output(raw, &machine, &custom);
        assert_eq!(entries.len(), 2);
        let api = &entries[0];
        assert!(api.is_custom());
        assert_eq!(api.custom_id.as_deref(), Some("svc-1"));
        assert!(api.installed && api.running);
        assert!(api.can_toggle());
        assert!(api.can_restart());
        assert_eq!(api.port, Some(8080));
        assert_eq!(api.start_command.as_deref(), Some("run-worker"));

        let queue = &entries[1];
        assert!(queue.installed && !queue.running);
        assert_eq!(queue.manager, ServiceManager::Systemd);
    }

    #[test]
    fn custom_action_command_prefers_restart_then_stop_and_start() {
        let mut entry = ServiceEntry {
            machine_id: "local-host".into(),
            machine_name: "Local".into(),
            id: "svc-1".into(),
            name: "API".into(),
            description: String::new(),
            port: None,
            installed: true,
            running: true,
            manager: ServiceManager::Custom,
            unit: "api".into(),
            custom_id: Some("svc-1".into()),
            start_command: Some("start.sh".into()),
            stop_command: Some("stop.sh".into()),
            restart_command: None,
        };
        assert_eq!(
            custom_action_command(&entry, ServiceAction::Restart).unwrap(),
            "(stop.sh) && (start.sh)"
        );
        entry.restart_command = Some("reload.sh".into());
        assert_eq!(
            custom_action_command(&entry, ServiceAction::Restart).unwrap(),
            "reload.sh"
        );
        entry.start_command = None;
        assert!(custom_action_command(&entry, ServiceAction::Start).is_err());
    }

    #[test]
    fn probe_script_contains_all_catalog_commands() {
        let script = build_probe_script_with(&[]);
        for def in SERVICE_CATALOG {
            assert!(script.contains(&format!("check '{}'", def.id)));
        }
    }

    #[test]
    fn probe_script_includes_custom_services() {
        let custom = vec![CustomService {
            id: "svc-1".into(),
            machine_id: "local-host".into(),
            name: "Worker".into(),
            description: String::new(),
            port: None,
            manager: ServiceManager::Custom,
            unit: "worker".into(),
            start_command: Some("true".into()),
            stop_command: Some("true".into()),
            restart_command: None,
            created_at: "2026-01-01T00:00:00Z".into(),
        }];
        let script = build_probe_script_with(&custom);
        assert!(script.contains("check_custom 'svc-1' 'custom' 'worker' 'worker'"));
    }

    #[test]
    fn local_service_scan_returns_catalog() {
        let machine = test_machine();
        let entries =
            scan_services_with_custom(&machine, &[]).expect("local service scan should succeed");
        assert_eq!(entries.len(), SERVICE_CATALOG.len());
        assert!(
            entries
                .iter()
                .all(|e| e.machine_id == machine.id && !e.id.is_empty())
        );
    }
}
