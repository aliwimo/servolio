use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub enum ProcessEvent {
    Started { pid: u32 },
    Line { is_stderr: bool, text: String },
    Finished {
        exit_code: Option<i32>,
        duration_ms: u64,
        timed_out: bool,
        stopped: bool,
        error: Option<String>,
    },
}

/// Handle to control a running process tree.
#[derive(Clone)]
pub struct ProcessHandle {
    pub pid: Arc<std::sync::Mutex<Option<u32>>>,
    pub stop_flag: Arc<AtomicBool>,
}

impl ProcessHandle {
    pub fn new() -> Self {
        Self {
            pid: Arc::new(std::sync::Mutex::new(None)),
            stop_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn kill(&self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Ok(guard) = self.pid.lock() {
            if let Some(pid) = *guard {
                kill_process_tree(pid);
            }
        }
    }
}

/// Kills an entire process tree: `kill -9 -<pid>` on Unix, `taskkill /PID <pid> /T /F` on Windows.
pub fn kill_process_tree(pid: u32) {
    #[cfg(unix)]
    {
        unsafe {
            libc::kill(-(pid as libc::pid_t), libc::SIGKILL);
        }
        // Fallback single pid kill just in case
        unsafe {
            libc::kill(pid as libc::pid_t, libc::SIGKILL);
        }
    }
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .status();
    }
}

/// Runs a prepared `std::process::Command` in background threads, streaming stdout/stderr
/// line-by-line to `tx` and enforcing an optional timeout.
pub fn spawn_streaming_command(
    mut cmd: Command,
    timeout_secs: Option<u64>,
    handle: ProcessHandle,
    tx: async_channel::Sender<ProcessEvent>,
) {
    std::thread::spawn(move || {
        let start = Instant::now();
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            unsafe {
                cmd.pre_exec(|| {
                    libc::setpgid(0, 0);
                    Ok(())
                });
            }
        }

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let _ = tx.send_blocking(ProcessEvent::Finished {
                    exit_code: None,
                    duration_ms: start.elapsed().as_millis() as u64,
                    timed_out: false,
                    stopped: false,
                    error: Some(format!("Failed to spawn process: {}", e)),
                });
                return;
            }
        };

        let pid = child.id();
        if let Ok(mut guard) = handle.pid.lock() {
            *guard = Some(pid);
        }
        let _ = tx.send_blocking(ProcessEvent::Started { pid });

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let tx_out = tx.clone();
        let out_thread = stdout.map(|out| {
            std::thread::spawn(move || {
                let reader = BufReader::new(out);
                for line in reader.lines().map_while(Result::ok) {
                    if tx_out
                        .send_blocking(ProcessEvent::Line {
                            is_stderr: false,
                            text: line,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
        });

        let tx_err = tx.clone();
        let err_thread = stderr.map(|err| {
            std::thread::spawn(move || {
                let reader = BufReader::new(err);
                for line in reader.lines().map_while(Result::ok) {
                    if tx_err
                        .send_blocking(ProcessEvent::Line {
                            is_stderr: true,
                            text: line,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
        });

        let mut timed_out = false;
        let exit_status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status),
                Ok(None) => {
                    if handle.stop_flag.load(Ordering::SeqCst) {
                        kill_process_tree(pid);
                        break child.wait();
                    }
                    if let Some(limit) = timeout_secs {
                        if start.elapsed() >= Duration::from_secs(limit) {
                            timed_out = true;
                            kill_process_tree(pid);
                            break child.wait();
                        }
                    }
                    std::thread::sleep(Duration::from_millis(40));
                }
                Err(e) => break Err(e),
            }
        };

        if let Some(t) = out_thread {
            let _ = t.join();
        }
        if let Some(t) = err_thread {
            let _ = t.join();
        }

        let stopped = handle.stop_flag.load(Ordering::SeqCst);
        let duration_ms = start.elapsed().as_millis() as u64;

        match exit_status {
            Ok(status) => {
                let _ = tx.send_blocking(ProcessEvent::Finished {
                    exit_code: status.code(),
                    duration_ms,
                    timed_out,
                    stopped,
                    error: None,
                });
            }
            Err(e) => {
                let _ = tx.send_blocking(ProcessEvent::Finished {
                    exit_code: None,
                    duration_ms,
                    timed_out,
                    stopped,
                    error: Some(e.to_string()),
                });
            }
        }
    });
}
