# Servolio

A compact, native desktop workspace built with **Rust** and **GPUI** for managing local and remote SSH machines, projects, commands, multi-step workflows, `.env` files, open ports, and system services.

[![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)](https://www.rust-lang.org/)
[![UI](https://img.shields.io/badge/UI-GPUI-0F766E)](https://www.gpui.rs/)
[![Storage](https://img.shields.io/badge/Storage-SQLite-blue?logo=sqlite)](https://www.sqlite.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

---

## Why Servolio?

Servolio is designed around a simple principle: when managing local repositories and remote servers, you should **always know**:

- **Which machine** is selected.
- **Which project or directory** is active.
- **Where** a command will run.
- **Whether** an operation is running, completed, or failed.

---

## Key Features

- **Local & Remote SSH Machines**: Automatic local host registration plus remote SSH servers with key-based (`IdentitiesOnly=yes`) and password (`SSH_ASKPASS`) authentication, explicit connect/disconnect lifecycle, and live 2-second system telemetry (CPU, memory, disk, uptime, load average, network RX/TX).
- **Projects & Stack Detection**: Register or batch-discover projects locally and over SSH with automatic detection for `Laravel`, `Flutter`, `Rust`, `Docker`, `Next.js`, `Node`, and `Generic` stacks, plus 18 color presets and 32 icons.
- **Commands & Two-Way YAML Sync**: Organize Global, Machine, and Project commands, pin favorites to Quick-Run, and sync two-way with `.servolio/commands.yaml` (`servolio.yaml` / `.servolio.yaml`) using a built-in syntax-highlighted YAML editor.
- **Real-Time Execution & Process Control**: Stream `stdout`/`stderr` line-by-line, enforce per-command timeouts, and cleanly terminate entire process trees (`setpgid` / `kill -9 -<pid>` on Unix, `taskkill /T /F` on Windows). Automatically resolves your interactive login shell `PATH` so Homebrew, nvm, fnm, Volta, and Cargo tools work out of the box.
- **Multi-Step Workflows**: Define sequential project or machine workflows in `.servolio/workflows/*.yaml` with step dependencies (`needs`), failure policies (`abort` / `continue`), and a dual-mode **GUI + Raw YAML** editor.
- **`.env` File Manager**: Inspect and edit `.env` and `.env.*` files locally or remotely in Key-Value or Raw mode, with automatic Git status detection (`Gitignored`, `Committed`, `Template`, `Untracked`) and secret key highlighting.
- **Open Ports Inspector**: Scan listening TCP ports (`lsof` / `ss`) with full process command lines, auto-detected service tags (`PostgreSQL`, `Redis`, `Next.js`, `Vite`, etc.), browser launch, and one-click process termination.
- **System & Custom Services**: Manage built-in services (`PostgreSQL`, `MySQL`, `MariaDB`, `Redis`, `MongoDB`, `Memcached`, `RabbitMQ`, `Nginx`, `Apache`) via Homebrew or `systemd`, or define custom services with custom `start`/`stop`/`restart` shell commands.
- **Quick Terminal & Command Center**: Always-accessible bottom Quick Terminal (`Mod+J`) and searchable Command Center palette (`Mod+K`).
- **Themes & Customizable Shortcuts**: Light, Dark, and System themes with a live keyboard shortcut recorder.

For the full, detailed feature breakdown, see [features.md](features.md).

---

## Getting Started

### Prerequisites

- **Rust** (Edition 2024 toolchain — install via [rustup.rs](https://rustup.rs/))
- **OpenSSH** (`ssh`) available in `PATH` for remote machine features
- **macOS 12+** or **Linux** (Wayland / X11)

### Run from Source

```bash
git clone https://github.com/aliwimo/servolio.git
cd servolio
cargo run
```

### Run Tests

```bash
cargo test
```

### Build macOS `.app` & `.dmg`

```bash
./scripts/build-dmg.sh
```

This builds the release binary, generates `AppIcon.icns`, packages and ad-hoc signs `ServolioRust.app`, and outputs a compressed `.dmg` and `.sha256` checksum into `dist/`.

---

## YAML Configuration

### Project Commands (`.servolio/commands.yaml`)

Servolio automatically discovers `.servolio/commands.yaml`, `servolio.yaml`, or `.servolio.yaml` in registered projects and keeps them in two-way sync with SQLite:

```yaml
commands:
  - name: Dev Server
    shell: npm run dev
    tags: [dev, web]

  - name: Deploy
    script: deploy.sh
    require_confirmation: true
    timeout_secs: 120
```

### Workflows (`.servolio/workflows/<name>.yaml`)

Workflows can be scoped to a project (`<project>/.servolio/workflows/*.yaml`) or a machine (`~/.servolio/workflows/*.yaml`):

```yaml
name: Build & Verify
description: Run checks and build release artifacts
env_file: .env.local
steps:
  - id: test
    name: Run Tests
    run: cargo test
    on-failure: abort

  - id: build
    name: Build Release
    run: cargo build --release
    needs: [test]
    timeout_secs: 300
```

---

## Default Keyboard Shortcuts

All shortcuts can be customized or reset in **Settings**.

| Shortcut (macOS / Linux) | Action |
| --- | --- |
| `⌘K` / `Ctrl+K` | Open Command Center |
| `⌘J` / `Ctrl+J` | Focus Quick Terminal |
| `⌘,` / `Ctrl+,` | Open Settings |
| `⌘1` / `Ctrl+1` | Go to Overview |
| `⌘⇧N` / `Ctrl+Shift+N` | Add Remote Machine |

---

## Architecture

The codebase follows **Feature-Sliced Design (FSD)**:

```text
src/
├── app/        # Application shell, global state store, keyboard shortcuts
├── pages/      # Top-level views (Overview, MachineOverview, Projects, Workflows, Ports, Services, etc.)
├── widgets/    # Composite UI panels and dialogs (Sidebar, QuickTerminal, CommandCenter, EnvManager, etc.)
├── features/   # Domain operations (machine_ops, project_ops, command_ops, yaml_sync, workflow_ops, env_ops, service_ops)
├── entities/   # Core domain models (Machine, Application, CommandItem, Execution, Workflow, Service, EnvFile, Settings)
├── shared/     # Infrastructure (SQLite db, SSH helpers, streaming process runner, shell PATH resolver, theme, assets)
└── ui/         # Reusable base UI primitives (buttons, cards, badges, inputs, dropdowns, confirm dialog)
```

### Local Data Storage

All persistent state (`machines`, `applications`, `commands`, `custom_services`, and `settings`) is stored locally in a bundled SQLite database at:

- **macOS**: `~/Library/Application Support/servolio/servolio.db`
- **Linux**: `~/.local/share/servolio/servolio.db`

---

## License

This project is licensed under the **MIT License** — see the [LICENSE](LICENSE) file for details.
