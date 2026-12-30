use crate::entities::{Machine, MachineMetrics};
use crate::shared::ssh::build_ssh_command;
use std::process::Command;

/// Collects live system telemetry for the local machine (macOS, Linux, Windows).
pub fn fetch_local_metrics() -> MachineMetrics {
    let os = std::env::consts::OS.to_string();
    let arch = std::env::consts::ARCH.to_string();
    let cpu_cores = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1);

    let hostname = run_cmd_trimmed("hostname", &[]).unwrap_or_else(|| "localhost".to_string());

    #[cfg(target_os = "macos")]
    let (uptime_display, total_memory_mb, used_memory_mb) = fetch_macos_stats();

    #[cfg(target_os = "linux")]
    let (uptime_display, total_memory_mb, used_memory_mb) = fetch_linux_stats();

    #[cfg(target_os = "windows")]
    let (uptime_display, total_memory_mb, used_memory_mb) = ("—".to_string(), 0, 0);

    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    let (uptime_display, total_memory_mb, used_memory_mb) = ("—".to_string(), 0, 0);

    MachineMetrics {
        hostname,
        os,
        arch,
        cpu_cores,
        uptime_display,
        total_memory_mb,
        used_memory_mb,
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
fn fetch_macos_stats() -> (String, u64, u64) {
    let total_bytes: u64 = run_cmd_trimmed("sysctl", &["-n", "hw.memsize"])
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let total_mb = total_bytes / (1024 * 1024);

    let mut used_mb = 0;
    if let Some(vm) = run_cmd_trimmed("vm_stat", &[]) {
        let mut page_size: u64 = 4096;
        let mut active: u64 = 0;
        let mut wired: u64 = 0;
        let mut compressed: u64 = 0;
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
            }
        }
        used_mb = ((active + wired + compressed) * page_size) / (1024 * 1024);
    }

    let uptime_display = run_cmd_trimmed("uptime", &[])
        .map(|u| parse_uptime_output(&u))
        .unwrap_or_else(|| "—".to_string());

    (uptime_display, total_mb, used_mb)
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
fn fetch_linux_stats() -> (String, u64, u64) {
    let mut total_mb = 0;
    let mut avail_mb = 0;
    if let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") {
        for line in meminfo.lines() {
            if line.starts_with("MemTotal:") {
                total_mb = parse_proc_kb(line) / 1024;
            } else if line.starts_with("MemAvailable:") {
                avail_mb = parse_proc_kb(line) / 1024;
            }
        }
    }
    let used_mb = total_mb.saturating_sub(avail_mb);
    let uptime_display = run_cmd_trimmed("uptime", &["-p"])
        .unwrap_or_else(|| "—".to_string());
    (uptime_display, total_mb, used_mb)
}

#[cfg(target_os = "linux")]
fn parse_proc_kb(line: &str) -> u64 {
    line.split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0)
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
        if [ -r /proc/meminfo ]; then
            mt=$(awk '/MemTotal/ {printf "%d", $2/1024}' /proc/meminfo)
            ma=$(awk '/MemAvailable/ {printf "%d", $2/1024}' /proc/meminfo)
            mu=$((mt - ma))
        else
            mt=$(sysctl -n hw.memsize 2>/dev/null | awk '{printf "%d", $1/1048576}' || echo 0)
            mu=0
        fi
        printf "%s\n%s\n%s\n%s\n%s\n%s\n%s\n" "$h" "$o" "$a" "$c" "$u" "$mt" "$mu"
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
    let hostname = lines.first().copied().unwrap_or(&machine.host).trim().to_string();
    let os = lines.get(1).copied().unwrap_or("linux").trim().to_lowercase();
    let arch = lines.get(2).copied().unwrap_or("x86_64").trim().to_string();
    let cpu_cores = lines.get(3).and_then(|s| s.trim().parse().ok()).unwrap_or(1);
    let raw_uptime = lines.get(4).copied().unwrap_or("—").trim();
    let uptime_display = if raw_uptime.starts_with("up ") && !raw_uptime.contains("load average") {
        raw_uptime.to_string()
    } else {
        parse_uptime_output(raw_uptime)
    };
    let total_memory_mb = lines.get(5).and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    let used_memory_mb = lines.get(6).and_then(|s| s.trim().parse().ok()).unwrap_or(0);

    Ok(MachineMetrics {
        hostname,
        os,
        arch,
        cpu_cores,
        uptime_display,
        total_memory_mb,
        used_memory_mb,
    })
}
