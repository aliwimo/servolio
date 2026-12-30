# Servolio Features

Servolio is a compact, cross-platform desktop application for managing local and remote machines, projects, commands.

---

## 1. Machine Management (Local & Remote)

- **Automatic Local Machine Registration**: Registers the local host automatically on startup and keeps it permanently available.
- **Remote SSH Machines**: Add, edit, and delete remote servers with configurable:
  - Name, host, port (default `22`), and username
  - **Key-based authentication** (`identity_file` with `~` home directory expansion and `IdentitiesOnly=yes`)
  - **Password authentication** (handled via a temporary `SSH_ASKPASS` helper script with `PubkeyAuthentication=no`)
- **Connection Lifecycle & Status Tracking**:
  - Explicit **Connect** and **Disconnect** actions for remote machines.
  - Real-time status indicators: `online`, `offline`, `connecting`, and `error`.
  - Remote statuses reset to `offline` on app launch; optional **Auto-connect remote machines** setting reconnects them automatically.
  - Disconnecting a remote machine automatically terminates all active command executions running on that machine.
- **System Metrics**:
  - Collects and caches live system telemetry for both local (macOS, Linux, Windows) and remote (Linux/macOS via SSH) machines:
    - Hostname, OS, and CPU architecture
    - CPU core count
    - System uptime
    - Total and used memory (MB)
- **Clear Machine Context**: Top bar machine switcher dropdown, status badge, and active project/directory breadcrumb ensure the user always knows which machine and directory are active.

---

## 2. Applications & Projects

- **Flexible Project Registration**:
  - Pick a folder using the native OS directory dialog.
  - Add a project by entering a path directly or manually specifying name, path, and type.
  - Automatic project inspection (`inspect_project_path`) and batch directory discovery (`discover_applications`).
- **Automatic Project Type Detection**: Identifies project stacks based on marker files:
  - `laravel` (`artisan`)
  - `flutter` (`pubspec.yaml`)
  - `rust` (`Cargo.toml`)
  - `docker` (`docker-compose.yml`, `docker-compose.yaml`, `compose.yml`, `compose.yaml`)
  - `nextjs` (`next.config.js`, `next.config.mjs`, `next.config.ts`)
  - `node` (`package.json`)
  - `generic` (fallback)
- **Visual Customization**:
  - Customize each project card with **18 color presets** and **32 icons**.
  - Project cards display formatted home-relative paths (`~`), detected stack badge, saved command count, and a live `Running` indicator when a project command is active.
- **Search & Management**: Filter projects by name/path, view project details, and remove projects cleanly.

---

## 3. Commands & YAML Registry

- **Scoped Command Organization**:
  - **Global** commands (available across machines)
  - **Machine** commands (scoped to a specific machine)
  - **Project** commands (scoped to a project and its working directory)
- **Full Command CRUD**:
  - Create, edit, copy, and delete commands with name, shell command text, description, working directory, timeout, confirmation flag, and custom tags.
  - Search/filter commands within machine and project views.
- **YAML-Driven Configuration & Sync**:
  - Automatically discovers commands from `.servolio/commands.yaml` (also checks `servolio.yaml` and `.servolio.yaml`).
  - Supports both top-level `{ commands: [...] }` objects and root YAML sequences `[...]`.
  - Supports `shell` commands and `script` references resolved relative to `.servolio/`.
  - **Two-way sync**: Saving or deleting commands in the UI writes updates back to `.servolio/commands.yaml`; editing and saving the YAML file syncs and prunes commands in SQLite.
- **Built-in YAML Editor**:
  - Works seamlessly on both local and remote machines via the machine file provider.

---

## 4. Command Execution & Process Management

- **Real-Time Streaming Execution**:
  - Runs commands asynchronously (`start_command`) on local shells (`sh -c` / `cmd /C`) or over SSH (`cd '<dir>' && <cmd>`).
  - Streams `stdout` and `stderr` line-by-line to the frontend via Tauri events (`execution:output`, `execution:finished`) with auto-scrolling output panels.
- **Process Control**:
  - **Stop** running commands at any time; terminates the entire process tree (Unix process groups via `kill -9 -<pid>` and Windows `taskkill /PID <pid> /T /F`).
  - **Restart** running commands directly from command cards.
  - Optional per-command **timeout** enforcement.
- **Execution Tracking & Inspection**:
  - Displays live running status, final status (`success`, `failed`, `stopped`, `timeout`, `error`), exit code, and execution duration in milliseconds.
  - Dedicated **Running Processes Drawer** accessible from the top bar whenever commands are active.
  - Copy command text or combined `stdout`/`stderr` output with one click.
- **Smart Local `PATH` Resolution**:
  - On Unix/macOS, resolves the user's interactive login shell `PATH` and merges common tool paths (Homebrew, Volta, fnm, nvm, `~/.local/bin`) so developer CLI tools work reliably from the desktop app bundle.

---

## 5. Quick Terminal

- **Sticky Bottom Runner**: Always-accessible one-line command bar scoped to the active machine or selected project directory, showing the exact target label.
- **Collapsible Output Panel**:
  - Toggleable via button or keyboard shortcut (`Mod+J`).
  - Displays status badge, executed command, exit code, duration, `stdout`, and highlighted `stderr`.
  - Includes **Stop**, **Copy**, and **Clear** actions.
  - Configurable **Auto-open terminal** behavior when running ad-hoc commands.

---

## 6. Command Center (Quick Palette)

- **VS Code-Style Searchable Palette** (`Mod+K`):
  - Quickly search and jump across **Navigation**, **Machines**, **Projects**, and **Commands**.
  - Full keyboard navigation (`ArrowUp`, `ArrowDown`, `Enter`, `Escape`) with category labels and badges.

---

## 7. Settings, Shortcuts, Themes & Updates

- **Themes**: Supports **Light**, **Dark**, and **System** (follows OS `prefers-color-scheme` changes automatically).
- **Customizable Keyboard Shortcuts**:
  - Live shortcut recorder with per-action reset and reset-all support, persisted in `localStorage`.
  - Default bindings:
    - `Mod+K` — Command Center
    - `Mod+J` — Toggle Quick Terminal
    - `Mod+,` — Open Settings
    - `Mod+1` — Go to Overview
    - `Mod+Shift+N` — Add Remote Machine
- **SSH & Terminal Preferences**:
  - Configure default SSH port, default SSH identity key path, auto-connect remote machines on startup, and auto-open terminal on run.
- **Local SQLite Storage**:
  - Persists machines, applications, commands, and settings in `servolio.db` under the OS app data directory with idempotent schema migrations.
  - Settings screen displays database path, file size, and record counts (machines, applications, commands).
- **In-App Auto-Updater**:
  - Built-in update checker (`tauri-plugin-updater`) with download progress percentage and one-click app restart (`restart_app`).
- **Toast Notifications**: Non-intrusive feedback for saves, updates, deletions, and errors.
