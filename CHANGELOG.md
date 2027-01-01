# Changelog

All notable changes to **Servolio** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2027-01-02

Initial release of **Servolio** — a native desktop workspace built with Rust and GPUI for managing local and remote SSH machines, projects, commands, workflows, `.env` files, open ports, and system services.

### Added

- **Local & Remote SSH Machine Management**
  - Automatic local host registration and remote SSH server management with key-based (`IdentitiesOnly=yes`) and password (`SSH_ASKPASS`) authentication.
  - Explicit connect/disconnect lifecycle and live 2-second system telemetry (CPU, memory, disk, uptime, load average, and network RX/TX).
- **Projects & Stack Detection**
  - Register or batch-discover projects locally and over SSH with automatic stack detection (`Laravel`, `Flutter`, `Rust`, `Docker`, `Next.js`, `Node`, and `Generic`).
  - Customizable project colors and icons, plus dedicated project detail views.
- **Commands & Two-Way YAML Sync**
  - Global, Machine, and Project command scopes with pinned Quick-Run favorites on the Overview page.
  - Two-way sync with `.servolio/commands.yaml` (`servolio.yaml` / `.servolio.yaml`) and a built-in Tree-sitter syntax-highlighted YAML editor.
  - Real-time `stdout`/`stderr` streaming, per-command timeouts, optional confirmation prompts, interactive login shell `PATH` resolution, and clean process-tree termination.
- **Multi-Step Workflows**
  - Discover, run, and edit project and machine workflows stored in `.servolio/workflows/*.yaml`.
  - Step dependencies (`needs`), failure policies (`abort` / `continue`), live step status tracking, and a dual-mode GUI + raw YAML workflow editor.
- **`.env` File Manager**
  - Inspect, create, and edit `.env` and `.env.*` files locally or over SSH in Key-Value or Raw mode.
  - Automatic Git status badges (`Gitignored`, `Committed`, `Template`, `Untracked`) and secret key highlighting.
- **Open Ports & System Services**
  - Listening TCP/UDP port scanner (`lsof` / `ss`) per machine with process details, auto-detected service tags, browser launch, and process termination.
  - Built-in service discovery and controls (PostgreSQL, MySQL, MariaDB, Redis, MongoDB, Memcached, RabbitMQ, Nginx, Apache) via Homebrew or `systemd`, plus custom user-defined services.
- **Command Palette & Quick Terminal**
  - Searchable Command Palette (`⌘K` / `Mod+K`) with grouped `Commands`, `Workflows`, and `Go to` sections, multi-token ranking, live machine/project status indicators, and `⌘1`–`⌘9` quick-run shortcuts.
  - Context-aware bottom Quick Terminal (`⌘J` / `Mod+J`) bound to the active machine and working directory.
- **Design System, Themes & Packaging**
  - **Servolio Studio** UI with Light, Dark, and System themes, customizable keyboard shortcuts, and SQLite persistence.
  - macOS `.app` & `.dmg` packaging script (`scripts/build-dmg.sh`) and GitHub Actions release workflow for macOS (`arm64`, `x86_64`), Windows (`x86_64`), and Linux (`x86_64`).
