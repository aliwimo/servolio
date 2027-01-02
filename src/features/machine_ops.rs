use crate::entities::{Machine, MachineMetrics, OpenPortEntry};
use crate::shared::ssh::build_ssh_command;
use std::collections::{HashMap, HashSet};
use std::process::Command;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::sync::{Mutex, OnceLock};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::time::Instant;

#[cfg(any(target_os = "macos", target_os = "linux"))]
struct NetSample {
    rx_bytes: u64,
    tx_bytes: u64,
    at: Instant,
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
static LAST_LOCAL_NET: OnceLock<Mutex<Option<NetSample>>> = OnceLock::new();

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn compute_net_rates(rx_total: u64, tx_total: u64) -> (u64, u64) {
    let lock = LAST_LOCAL_NET.get_or_init(|| Mutex::new(None));
    let mut guard = match lock.lock() {
        Ok(g) => g,
        Err(_) => return (0, 0),
    };
    let now = Instant::now();
    let rates = if let Some(prev) = guard.as_ref() {
        let dt = now.duration_since(prev.at).as_secs_f64();
        if dt > 0.25 && rx_total >= prev.rx_bytes && tx_total >= prev.tx_bytes {
            (
                ((rx_total - prev.rx_bytes) as f64 / dt) as u64,
                ((tx_total - prev.tx_bytes) as f64 / dt) as u64,
            )
        } else {
            (0, 0)
        }
    } else {
        (0, 0)
    };
    *guard = Some(NetSample {
        rx_bytes: rx_total,
        tx_bytes: tx_total,
        at: now,
    });
    rates
}

/// Collects live system telemetry for the local machine (macOS, Linux, Windows).
pub fn fetch_local_metrics() -> MachineMetrics {
    #[cfg(not(target_os = "macos"))]
    let os = std::env::consts::OS.to_string();
    let arch = std::env::consts::ARCH.to_string();
    let cpu_cores = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1);

    let hostname = run_cmd_trimmed("hostname", &[]).unwrap_or_else(|| "localhost".to_string());

    #[cfg(target_os = "macos")]
    {
        return fetch_macos_metrics(hostname, arch, cpu_cores);
    }

    #[cfg(target_os = "linux")]
    {
        return fetch_linux_metrics(hostname, os, arch, cpu_cores);
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    MachineMetrics {
        hostname,
        os,
        arch,
        cpu_cores,
        uptime_display: "—".to_string(),
        ..Default::default()
    }
}

fn run_cmd_trimmed(bin: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(bin).args(args).output().ok()?;
    if out.status.success() {
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() { None } else { Some(s) }
    } else {
        None
    }
}

#[cfg(target_os = "macos")]
fn fetch_macos_metrics(hostname: String, arch: String, cpu_cores: u32) -> MachineMetrics {
    let total_bytes: u64 = run_cmd_trimmed("sysctl", &["-n", "hw.memsize"])
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let total_mb = total_bytes / (1024 * 1024);

    let mut used_mb = 0;
    let mut cached_mb = 0;
    if let Some(vm) = run_cmd_trimmed("vm_stat", &[]) {
        let mut page_size: u64 = 4096;
        let mut active: u64 = 0;
        let mut wired: u64 = 0;
        let mut compressed: u64 = 0;
        let mut inactive: u64 = 0;
        let mut speculative: u64 = 0;
        for line in vm.lines() {
            if line.contains("page size of") {
                if let Some(num) = line.split_whitespace().find_map(|w| w.parse::<u64>().ok()) {
                    page_size = num;
                }
            } else if line.starts_with("Pages active:") {
                active = parse_vm_stat_val(line);
            } else if line.starts_with("Pages wired down:") {
                wired = parse_vm_stat_val(line);
            } else if line.starts_with("Pages occupied by compressor:") {
                compressed = parse_vm_stat_val(line);
            } else if line.starts_with("Pages inactive:") {
                inactive = parse_vm_stat_val(line);
            } else if line.starts_with("Pages speculative:") {
                speculative = parse_vm_stat_val(line);
            }
        }
        used_mb = ((active + wired + compressed) * page_size) / (1024 * 1024);
        cached_mb = ((inactive + speculative) * page_size) / (1024 * 1024);
    }

    let uptime_raw = run_cmd_trimmed("uptime", &[]).unwrap_or_default();
    let uptime_display = if uptime_raw.is_empty() {
        "—".to_string()
    } else {
        parse_uptime_output(&uptime_raw)
    };
    let load_avg = parse_load_avg(&uptime_raw).unwrap_or_else(|| "0.00".to_string());

    // Sum per-process %CPU via ps and normalize across logical cores
    let cpu_usage_pct = run_cmd_trimmed("ps", &["-A", "-o", "%cpu"])
        .map(|out| {
            let sum: f64 = out
                .lines()
                .skip(1)
                .filter_map(|l| l.trim().parse::<f64>().ok())
                .sum();
            let pct = (sum / (cpu_cores.max(1) as f64)).round() as u32;
            pct.min(100)
        })
        .unwrap_or(0);

    // Disk usage for root volume `/` (in GiB via 1K blocks)
    let (disk_total_gb, disk_used_gb) = parse_df_gb("/");

    // Primary network interface, IP, and cumulative RX/TX bytes
    let net_iface = run_cmd_trimmed("route", &["-n", "get", "default"])
        .and_then(|s| {
            s.lines()
                .find(|l| l.trim_start().starts_with("interface:"))
                .and_then(|l| l.split(':').nth(1))
                .map(|v| v.trim().to_string())
        })
        .unwrap_or_else(|| "en0".to_string());

    let net_ip = run_cmd_trimmed("ipconfig", &["getifaddr", &net_iface])
        .unwrap_or_else(|| "127.0.0.1".to_string());

    let (rx_total, tx_total) = run_cmd_trimmed("netstat", &["-ibn"])
        .and_then(|s| {
            for line in s.lines().skip(1) {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 10
                    && cols[0] == net_iface
                    && cols[2].starts_with("<Link#")
                {
                    let ibytes = cols[6].parse::<u64>().ok()?;
                    let obytes = cols[9].parse::<u64>().ok()?;
                    return Some((ibytes, obytes));
                }
            }
            None
        })
        .unwrap_or((0, 0));

    let (net_rx_bytes_per_sec, net_tx_bytes_per_sec) = compute_net_rates(rx_total, tx_total);

    MachineMetrics {
        hostname,
        os: "macOS".to_string(),
        arch,
        cpu_cores,
        uptime_display,
        total_memory_mb: total_mb,
        used_memory_mb: used_mb,
        cached_memory_mb: cached_mb,
        cpu_usage_pct,
        load_avg,
        disk_total_gb,
        disk_used_gb,
        disk_fs_label: "APFS SSD".to_string(),
        net_rx_bytes_per_sec,
        net_tx_bytes_per_sec,
        net_iface,
        net_ip,
    }
}

#[cfg(target_os = "macos")]
fn parse_vm_stat_val(line: &str) -> u64 {
    line.split(':')
        .nth(1)
        .map(|s| s.trim().trim_end_matches('.'))
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0)
}

#[cfg(target_os = "linux")]
fn fetch_linux_metrics(
    hostname: String,
    os: String,
    arch: String,
    cpu_cores: u32,
) -> MachineMetrics {
    let mut total_mb = 0;
    let mut avail_mb = 0;
    let mut cached_mb = 0;
    if let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") {
        for line in meminfo.lines() {
            if line.starts_with("MemTotal:") {
                total_mb = parse_proc_kb(line) / 1024;
            } else if line.starts_with("MemAvailable:") {
                avail_mb = parse_proc_kb(line) / 1024;
            } else if line.starts_with("Cached:") {
                cached_mb = parse_proc_kb(line) / 1024;
            }
        }
    }
    let used_mb = total_mb.saturating_sub(avail_mb);
    let uptime_display = run_cmd_trimmed("uptime", &["-p"]).unwrap_or_else(|| "—".to_string());
    let load_avg = std::fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| s.split_whitespace().next().map(|v| v.to_string()))
        .unwrap_or_else(|| "0.00".to_string());

    let cpu_usage_pct = run_cmd_trimmed("ps", &["-A", "-o", "%cpu"])
        .map(|out| {
            let sum: f64 = out
                .lines()
                .skip(1)
                .filter_map(|l| l.trim().parse::<f64>().ok())
                .sum();
            ((sum / (cpu_cores.max(1) as f64)).round() as u32).min(100)
        })
        .unwrap_or(0);

    let (disk_total_gb, disk_used_gb) = parse_df_gb("/");

    let mut rx_total = 0u64;
    let mut tx_total = 0u64;
    let mut net_iface = "eth0".to_string();
    if let Ok(dev) = std::fs::read_to_string("/proc/net/dev") {
        for line in dev.lines().skip(2) {
            if let Some((iface, rest)) = line.split_once(':') {
                let name = iface.trim();
                if name == "lo" {
                    continue;
                }
                let cols: Vec<&str> = rest.split_whitespace().collect();
                if cols.len() >= 9 {
                    let rx = cols[0].parse::<u64>().unwrap_or(0);
                    let tx = cols[8].parse::<u64>().unwrap_or(0);
                    if rx > 0 || tx > 0 {
                        net_iface = name.to_string();
                        rx_total = rx;
                        tx_total = tx;
                        break;
                    }
                }
            }
        }
    }
    let net_ip = run_cmd_trimmed("hostname", &["-I"])
        .and_then(|s| s.split_whitespace().next().map(|v| v.to_string()))
        .unwrap_or_else(|| "127.0.0.1".to_string());

    let (net_rx_bytes_per_sec, net_tx_bytes_per_sec) = compute_net_rates(rx_total, tx_total);

    MachineMetrics {
        hostname,
        os,
        arch,
        cpu_cores,
        uptime_display,
        total_memory_mb: total_mb,
        used_memory_mb: used_mb,
        cached_memory_mb: cached_mb,
        cpu_usage_pct,
        load_avg,
        disk_total_gb,
        disk_used_gb,
        disk_fs_label: "Linux FS".to_string(),
        net_rx_bytes_per_sec,
        net_tx_bytes_per_sec,
        net_iface,
        net_ip,
    }
}

#[cfg(target_os = "linux")]
fn parse_proc_kb(line: &str) -> u64 {
    line.split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0)
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn parse_df_gb(mount: &str) -> (u64, u64) {
    let Some(df) = run_cmd_trimmed("df", &["-Pk", mount]) else {
        return (0, 0);
    };
    let Some(line) = df.lines().nth(1) else {
        return (0, 0);
    };
    let cols: Vec<&str> = line.split_whitespace().collect();
    if cols.len() >= 4 {
        let total_kb = cols[1].parse::<u64>().unwrap_or(0);
        let avail_kb = cols[3].parse::<u64>().unwrap_or(0);
        let used_kb = total_kb.saturating_sub(avail_kb);
        (total_kb / (1024 * 1024), used_kb / (1024 * 1024))
    } else {
        (0, 0)
    }
}

fn parse_load_avg(raw: &str) -> Option<String> {
    let marker = if raw.contains("load averages:") {
        "load averages:"
    } else if raw.contains("load average:") {
        "load average:"
    } else {
        return None;
    };
    let after = raw.split(marker).nth(1)?.trim();
    let first = after
        .split(|c: char| c.is_whitespace() || c == ',')
        .find(|s| !s.is_empty())?;
    Some(first.to_string())
}

fn parse_uptime_output(raw: &str) -> String {
    if let Some(idx) = raw.find("up ") {
        let after = &raw[idx + 3..];
        if let Some(end) = after.find(",  ") {
            return after[..end].trim().trim_end_matches(',').to_string();
        }
        if let Some(end) = after.find(" user") {
            let slice = &after[..end];
            if let Some(comma) = slice.rfind(',') {
                return slice[..comma].trim().to_string();
            }
        }
    }
    raw.to_string()
}

/// Connects to a remote machine via SSH and gathers system telemetry.
pub fn connect_remote_and_fetch_metrics(machine: &Machine) -> Result<MachineMetrics, String> {
    let probe = r#"
        h=$(hostname 2>/dev/null || echo unknown)
        o=$(uname -s 2>/dev/null || echo unknown)
        a=$(uname -m 2>/dev/null || echo unknown)
        c=$(nproc 2>/dev/null || sysctl -n hw.ncpu 2>/dev/null || echo 1)
        u=$(uptime -p 2>/dev/null || uptime 2>/dev/null || echo "-")
        la=$(cat /proc/loadavg 2>/dev/null | awk '{print $1}' || uptime 2>/dev/null | awk -F'load average[s]*:' '{print $2}' | awk '{print $1}' | tr -d ',')
        if [ -r /proc/meminfo ]; then
            mt=$(awk '/MemTotal/ {printf "%d", $2/1024}' /proc/meminfo)
            ma=$(awk '/MemAvailable/ {printf "%d", $2/1024}' /proc/meminfo)
            mc=$(awk '/^Cached:/ {printf "%d", $2/1024}' /proc/meminfo)
            mu=$((mt - ma))
        else
            mt=$(sysctl -n hw.memsize 2>/dev/null | awk '{printf "%d", $1/1048576}' || echo 0)
            mu=0
            mc=0
        fi
        cpu=$(ps -A -o %cpu 2>/dev/null | awk -v cores="$c" 'NR>1 {s+=$1} END {if (cores<1) cores=1; pct=int(s/cores + 0.5); if (pct>100) pct=100; print pct}' || echo 0)
        dfline=$(df -Pk / 2>/dev/null | awk 'NR==2 {printf "%d %d", $2/1048576, ($2-$4)/1048576}')
        dt=$(echo "$dfline" | awk '{print $1+0}')
        du=$(echo "$dfline" | awk '{print $2+0}')
        ip=$(hostname -I 2>/dev/null | awk '{print $1}')
        printf "%s\n%s\n%s\n%s\n%s\n%s\n%s\n%s\n%s\n%s\n%s\n%s\n%s\n" "$h" "$o" "$a" "$c" "$u" "$mt" "$mu" "$mc" "$cpu" "$la" "$dt" "$du" "$ip"
    "#;

    let (mut cmd, _guard) = build_ssh_command(machine, probe)?;
    let out = cmd
        .output()
        .map_err(|e| format!("Failed to execute ssh: {}", e))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            format!("SSH exited with status {}", out.status)
        } else {
            err
        });
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    let hostname = lines
        .first()
        .copied()
        .unwrap_or(&machine.host)
        .trim()
        .to_string();
    let os = lines.get(1).copied().unwrap_or("Linux").trim().to_string();
    let arch = lines.get(2).copied().unwrap_or("x86_64").trim().to_string();
    let cpu_cores = lines
        .get(3)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(1);
    let raw_uptime = lines.get(4).copied().unwrap_or("—").trim();
    let uptime_display = if raw_uptime.starts_with("up ") && !raw_uptime.contains("load average") {
        raw_uptime.trim_start_matches("up ").to_string()
    } else {
        parse_uptime_output(raw_uptime)
    };
    let total_memory_mb = lines
        .get(5)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    let used_memory_mb = lines
        .get(6)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    let cached_memory_mb = lines
        .get(7)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    let cpu_usage_pct = lines
        .get(8)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    let load_avg = lines
        .get(9)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "0.00".to_string());
    let disk_total_gb = lines
        .get(10)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    let disk_used_gb = lines
        .get(11)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    let net_ip = lines
        .get(12)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| machine.host.clone());

    Ok(MachineMetrics {
        hostname,
        os,
        arch,
        cpu_cores,
        uptime_display,
        total_memory_mb,
        used_memory_mb,
        cached_memory_mb,
        cpu_usage_pct,
        load_avg,
        disk_total_gb,
        disk_used_gb,
        disk_fs_label: "Remote SSD".to_string(),
        net_rx_bytes_per_sec: 0,
        net_tx_bytes_per_sec: 0,
        net_iface: "eth0".to_string(),
        net_ip,
    })
}

/// Scans listening TCP ports on a local or remote machine (`lsof` / `ss`) and enriches with PID + command line.
pub fn scan_open_ports(machine: &Machine) -> Result<Vec<OpenPortEntry>, String> {
    if machine.is_local() {
        Ok(scan_local_open_ports(machine))
    } else if machine.status.is_online() {
        scan_remote_open_ports(machine)
    } else {
        Ok(Vec::new())
    }
}

fn scan_local_open_ports(machine: &Machine) -> Vec<OpenPortEntry> {
    let ps_map = fetch_local_ps_commands();
    if let Some(lsof_out) = run_cmd_trimmed("lsof", &["-iTCP", "-sTCP:LISTEN", "-P", "-n"]) {
        return parse_lsof_ports(&lsof_out, &machine.id, &machine.name, &ps_map);
    }
    if let Some(ss_out) = run_cmd_trimmed("ss", &["-tlnp"]) {
        return parse_ss_ports(&ss_out, &machine.id, &machine.name, &ps_map);
    }
    Vec::new()
}

fn fetch_local_ps_commands() -> HashMap<u32, String> {
    let mut map = HashMap::new();
    if let Some(out) = run_cmd_trimmed("ps", &["-ax", "-o", "pid=,command="]) {
        for line in out.lines() {
            let trimmed = line.trim();
            if let Some((pid_str, cmd)) = trimmed.split_once(char::is_whitespace) {
                if let Ok(pid) = pid_str.trim().parse::<u32>() {
                    map.insert(pid, cmd.trim().to_string());
                }
            }
        }
    }
    map
}

fn scan_remote_open_ports(machine: &Machine) -> Result<Vec<OpenPortEntry>, String> {
    let probe = r#"
        if command -v lsof >/dev/null 2>&1; then
            echo "__MODE__:LSOF"
            lsof -iTCP -sTCP:LISTEN -P -n 2>/dev/null
        elif command -v ss >/dev/null 2>&1; then
            echo "__MODE__:SS"
            ss -tlnp 2>/dev/null
        fi
        echo "__PS__"
        ps -ax -o pid=,command= 2>/dev/null
    "#;
    let (mut cmd, _guard) = build_ssh_command(machine, probe)?;
    let out = cmd.output().map_err(|e| format!("SSH error: {}", e))?;
    if !out.status.success() {
        return Ok(Vec::new());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let (ports_part, ps_part) = text.split_once("__PS__\n").unwrap_or((&text, ""));

    let mut ps_map = HashMap::new();
    for line in ps_part.lines() {
        let trimmed = line.trim();
        if let Some((pid_str, cmd_str)) = trimmed.split_once(char::is_whitespace) {
            if let Ok(pid) = pid_str.trim().parse::<u32>() {
                ps_map.insert(pid, cmd_str.trim().to_string());
            }
        }
    }

    if let Some(rest) = ports_part.strip_prefix("__MODE__:LSOF\n") {
        Ok(parse_lsof_ports(rest, &machine.id, &machine.name, &ps_map))
    } else if let Some(rest) = ports_part.strip_prefix("__MODE__:SS\n") {
        Ok(parse_ss_ports(rest, &machine.id, &machine.name, &ps_map))
    } else {
        Ok(Vec::new())
    }
}

fn parse_lsof_ports(
    raw: &str,
    machine_id: &str,
    machine_name: &str,
    ps_map: &HashMap<u32, String>,
) -> Vec<OpenPortEntry> {
    let mut entries = Vec::new();
    let mut seen = HashSet::new();

    for line in raw.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 9 {
            continue;
        }
        let proc_raw = cols[0].replace("\\x20", " ");
        let pid = cols[1].parse::<u32>().ok();
        // Address token sits right before `(LISTEN)` or at last column
        let addr_token = if cols[cols.len() - 1] == "(LISTEN)" && cols.len() >= 2 {
            cols[cols.len() - 2]
        } else {
            cols[cols.len() - 1]
        };

        let Some((bind_raw, port_str)) = addr_token.rsplit_once(':') else {
            continue;
        };
        let Ok(port) = port_str.parse::<u16>() else {
            continue;
        };

        let bind_address = normalize_bind_addr(bind_raw);
        let dedup_key = (port, pid.unwrap_or(0));
        if !seen.insert(dedup_key) {
            continue;
        }

        let command_line = pid
            .and_then(|p| ps_map.get(&p).cloned())
            .unwrap_or_else(|| proc_raw.clone());
        let is_public = bind_address == "0.0.0.0" || bind_address == "::";
        let tag = infer_port_tag(&proc_raw, &command_line, port, is_public);

        entries.push(OpenPortEntry {
            machine_id: machine_id.to_string(),
            machine_name: machine_name.to_string(),
            port,
            protocol: "TCP".to_string(),
            bind_address,
            process_name: proc_raw,
            pid,
            command_line,
            tag,
            is_public,
        });
    }

    entries.sort_by_key(|e| e.port);
    entries
}

fn parse_ss_ports(
    raw: &str,
    machine_id: &str,
    machine_name: &str,
    ps_map: &HashMap<u32, String>,
) -> Vec<OpenPortEntry> {
    let mut entries = Vec::new();
    let mut seen = HashSet::new();

    for line in raw.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4 {
            continue;
        }
        let local_addr = cols[3];
        let Some((bind_raw, port_str)) = local_addr.rsplit_once(':') else {
            continue;
        };
        let Ok(port) = port_str.parse::<u16>() else {
            continue;
        };
        let bind_address = normalize_bind_addr(bind_raw);

        let mut proc_name = "service".to_string();
        let mut pid = None;
        if let Some(users_col) = cols.iter().find(|c| c.starts_with("users:")) {
            if let Some(first_q) = users_col.find('"') {
                let rest = &users_col[first_q + 1..];
                if let Some(end_q) = rest.find('"') {
                    proc_name = rest[..end_q].to_string();
                }
            }
            if let Some(pid_idx) = users_col.find("pid=") {
                let after = &users_col[pid_idx + 4..];
                let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
                pid = digits.parse::<u32>().ok();
            }
        }

        let dedup_key = (port, pid.unwrap_or(0));
        if !seen.insert(dedup_key) {
            continue;
        }

        let command_line = pid
            .and_then(|p| ps_map.get(&p).cloned())
            .unwrap_or_else(|| proc_name.clone());
        let is_public = bind_address == "0.0.0.0" || bind_address == "::";
        let tag = infer_port_tag(&proc_name, &command_line, port, is_public);

        entries.push(OpenPortEntry {
            machine_id: machine_id.to_string(),
            machine_name: machine_name.to_string(),
            port,
            protocol: "TCP".to_string(),
            bind_address,
            process_name: proc_name,
            pid,
            command_line,
            tag,
            is_public,
        });
    }

    entries.sort_by_key(|e| e.port);
    entries
}

fn normalize_bind_addr(raw: &str) -> String {
    let trimmed = raw.trim_matches(|c| c == '[' || c == ']');
    if trimmed == "*" {
        "0.0.0.0".to_string()
    } else if let Some(base) = trimmed.split('%').next() {
        base.to_string()
    } else {
        trimmed.to_string()
    }
}

fn infer_port_tag(proc_name: &str, cmd: &str, port: u16, is_public: bool) -> Option<String> {
    let lower = format!("{} {}", proc_name.to_lowercase(), cmd.to_lowercase());
    if lower.contains("postgres") || port == 5432 {
        Some("PostgreSQL".to_string())
    } else if lower.contains("redis") || port == 6379 {
        Some("Redis".to_string())
    } else if lower.contains("mysql") || lower.contains("mariadbd") || port == 3306 {
        Some("MySQL".to_string())
    } else if lower.contains("caddy") || lower.contains("nginx") || lower.contains("traefik") {
        Some("Reverse Proxy".to_string())
    } else if lower.contains("next") {
        Some("Next.js".to_string())
    } else if lower.contains("vite") {
        Some("Vite".to_string())
    } else if lower.contains("docker") || lower.contains("orbstack") {
        Some("Container".to_string())
    } else if is_public {
        Some("Public".to_string())
    } else {
        None
    }
}

/// Terminates a process by PID on a local or remote machine.
pub fn terminate_port_process(machine: &Machine, pid: u32) -> Result<(), String> {
    if machine.is_local() {
        #[cfg(unix)]
        {
            let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
            if rc == 0 {
                Ok(())
            } else {
                Err(format!("Failed to terminate PID {}", pid))
            }
        }
        #[cfg(windows)]
        {
            let st = Command::new("taskkill")
                .args(["/PID", &pid.to_string(), "/F"])
                .status()
                .map_err(|e| e.to_string())?;
            if st.success() {
                Ok(())
            } else {
                Err(format!("Failed to terminate PID {}", pid))
            }
        }
    } else {
        let remote_cmd = format!("kill -TERM {}", pid);
        let (mut cmd, _guard) = build_ssh_command(machine, &remote_cmd)?;
        let out = cmd.output().map_err(|e| format!("SSH error: {}", e))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
        }
    }
}

/// Opens a URL in the system browser (`open` on macOS, `xdg-open` on Linux, `cmd /C start` on Windows).
pub fn open_external_url(url: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}
