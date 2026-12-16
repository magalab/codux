<p align="center">
  <img src="docs/images/icon.png" width="128" height="128" alt="Codux">
</p>

<h1 align="center">Codux</h1>

<p align="center">
  <b>A streamlined, high-performance AI coding terminal — desktop, mobile, and headless host in one workspace</b><br/>
  Built with <b>Rust + GPUI</b>, focused on core AI coding CLIs (<b>Codex</b>, <b>Claude Code</b>, <b>OpenCode</b>, <b>Agy</b>) with live agent status, Git worktree workflows, token analytics, local memory, and encrypted P2P/relay device links.
</p>

<p align="center">
  <a href="https://github.com/magalab/codux/releases/latest"><img src="https://img.shields.io/github/v/release/magalab/codux?label=release&color=blue" alt="Latest release"></a>
  <a href="https://github.com/magalab/codux/releases"><img src="https://img.shields.io/github/downloads/magalab/codux/total?label=downloads&color=brightgreen" alt="Total downloads"></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-8250df" alt="Platform">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/magalab/codux?color=orange" alt="License"></a>
  <a href="https://github.com/magalab/codux/stargazers"><img src="https://img.shields.io/github/stars/magalab/codux?color=yellow" alt="GitHub stars"></a>
</p>

<p align="center">
  <a href="https://github.com/magalab/codux">Repository</a> &middot;
  <a href="https://github.com/magalab/codux/releases/latest">Download</a> &middot;
  <a href="CHANGELOG.md">Changelog</a> &middot;
  <a href="https://github.com/magalab/codux/issues">Issues</a>
</p>

<p align="center">
  English | <a href="README.zh-CN.md">简体中文</a>
</p>

---

![Codux](docs/images/screenshot.png)

## Features

Codux is a native control plane for developers who live in AI coding CLIs and run multi-project, long-running agent workflows.

- **Worktree-First Workspace**: Manage multiple projects and Git worktrees in one window — each worktree keeps its own terminals, Git diff/status, files, and AI sessions.
- **Core AI CLI Integration**: Non-invasive wrappers and adapters for **Codex**, **Claude Code**, **OpenCode**, and **Agy** with live run status, session history/restore, and model/permission controls.
- **Token Analytics & Local Memory**: Track token usage by tool, model, project, worktree, and day; store reusable local memory and inject it back into supported CLIs without touching your repo files.
- **Customizable External Apps**: Built-in system Terminal plus user-configurable external editors/terminals via **Settings → General → Open With Applications** or **Add Application…** in the toolbar.
- **Encrypted Multi-Device Handoff**: Powered by [iroh](https://iroh.computer), pair Desktop, Mobile, and Headless Host (`codux-agent`) over end-to-end encrypted P2P/relay links with no public IP required.
- **Windows + WSL Support**: Use an installed WSL distribution as a native runtime so files, Git, worktrees, terminals, and AI sessions stay inside Linux.
- **Local-First**: All projects, sessions, memory, and stats stay on your machines — no cloud account required.

## Quick Start

Install on macOS with [Homebrew](https://brew.sh):

```bash
brew install --cask magalab/tap/codux
```

1. **Open a project** — Git worktrees and per-project sessions are detected automatically.
2. **Launch your AI CLI** (`codex`, `claude`, `opencode`, `agy`) in the built-in terminal — live status, token tracking, and memory injection work out of the box.
3. **Add your favorite external apps** from the toolbar Open menu (**Add Application…**) or **Settings → General**.

For Windows, Linux, or manual downloads, see [Download](#download).

## AI CLI Support

Codux uses non-invasive wrappers and per-tool adapters. It never writes prompt files into your repositories or mutates your global AI CLI configs.

| AI CLI | Live status | Token usage | Model setting | Full-access mode | Memory injection |
| :--- | :---: | :---: | :---: | :---: | :--- |
| Codex | ✓ | ✓ | ✓ | ✓ | ✓ via developer instructions |
| Claude Code | ✓ | ✓ | ✓ | ✓ | ✓ via `--append-system-prompt` |
| OpenCode | ✓ | ✓ | ✓ | ✓ | ✓ via managed plugin config |
| Agy | ✓ | ✓ | ✓ | ✓ | Not injected (no non-invasive channel) |

## Multi-Device & Headless Host

Desktop, mobile, and headless hosts connect as peers over end-to-end encrypted P2P/relay links — work stays on the host machine so switching devices never interrupts a running session.

```mermaid
flowchart LR
    subgraph drivers["Controllers"]
        P["Phone"]
        D["Desktop"]
    end
    subgraph hosts["Hosts (where work runs)"]
        D2["Another Desktop"]
        H["Headless Host (codux-agent)"]
    end
    P -->|"E2E Encrypted P2P / Relay"| D2
    P -->|"E2E Encrypted P2P / Relay"| H
    D -->|"E2E Encrypted P2P / Relay"| D2
    D -->|"E2E Encrypted P2P / Relay"| H
```

## Download

### Desktop App

macOS via [Homebrew](https://brew.sh):

```bash
brew install --cask magalab/tap/codux
```

Or download installers directly from [GitHub Releases](https://github.com/magalab/codux/releases/latest):

| Platform | Download |
| :--- | :--- |
| macOS · Apple Silicon | [`codux-macos-aarch64.dmg`](https://github.com/magalab/codux/releases/latest/download/codux-macos-aarch64.dmg) |
| macOS · Intel | [`codux-macos-x86_64.dmg`](https://github.com/magalab/codux/releases/latest/download/codux-macos-x86_64.dmg) |
| Windows 11 · x64 | [`codux-windows-x86_64-setup.exe`](https://github.com/magalab/codux/releases/latest/download/codux-windows-x86_64-setup.exe) |

### Headless Host (`codux-agent`)

macOS / Linux quick install (installs `codux` on your `PATH`):

```bash
curl -fsSL https://raw.githubusercontent.com/magalab/codux/main/apps/agent/scripts/install.sh | sh
```

| Platform | Download |
| :--- | :--- |
| macOS · Apple Silicon | [`codux-macos-aarch64`](https://github.com/magalab/codux/releases/latest/download/codux-macos-aarch64) |
| macOS · Intel | [`codux-macos-x86_64`](https://github.com/magalab/codux/releases/latest/download/codux-macos-x86_64) |
| Linux · arm64 | [`codux-linux-aarch64`](https://github.com/magalab/codux/releases/latest/download/codux-linux-aarch64) |
| Linux · x64 | [`codux-linux-x86_64`](https://github.com/magalab/codux/releases/latest/download/codux-linux-x86_64) |
| Windows · x64 | [`codux-windows-x86_64.exe`](https://github.com/magalab/codux/releases/latest/download/codux-windows-x86_64.exe) |

Then run `codux config` → `codux install` → `codux qrcode`. See [`apps/agent/README.md`](apps/agent/README.md) for all commands.

### Mobile App

Download Android APKs from [GitHub Releases](https://github.com/magalab/codux/releases) (`mobile-v*` tags), or build from source in [`apps/mobile`](apps/mobile).

## Keyboard Shortcuts

| Action | Shortcut |
| :----- | :------- |
| New Split | `⌘T` |
| Toggle Git Panel | `⌘G` |
| Toggle AI Panel | `⌘Y` |
| Switch Project | `⌘1` – `⌘9` |

All shortcuts can be customized in **Settings → Shortcuts**.

## System Requirements

- **Desktop**: macOS 14.0 (Sonoma)+ or Windows 11
- **Headless Host (`codux-agent`)**: macOS, Linux, or Windows (`x86_64` / `arm64`)

## Building from Source

```bash
# Desktop app
cargo run -p codux

# Headless agent
cargo run -p codux-agent
```

## Feedback & Diagnostics

Report bugs or request features in [GitHub Issues](https://github.com/magalab/codux/issues).

You can export diagnostic logs via **Help → Export Diagnostics**, or inspect runtime logs manually:

- macOS: `~/Library/Application Support/Codux/logs/runtime-rust.log`
- Windows: `%APPDATA%\Codux\logs\runtime-rust.log`

## Upstream & License

This repository is an independently maintained, streamlined continuation originally forked from [duxweb/codux](https://github.com/duxweb/codux). Many thanks to the original authors for creating Codux.

Licensed under the [GPL-3.0 License](LICENSE).
