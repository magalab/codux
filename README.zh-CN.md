<p align="center">
  <img src="docs/images/icon.png" width="128" height="128" alt="Codux">
</p>

<h1 align="center">Codux</h1>

<p align="center">
  <b>精简高性能的 AI 编程终端 —— 桌面、手机、主机端一套工作区</b><br/>
  基于 <b>Rust + GPUI</b> 原生打造，聚焦核心 AI 编程 CLI（<b>Codex</b>、<b>Claude Code</b>、<b>OpenCode</b>、<b>Agy</b>），整合实时运行状态、Git Worktree 工作流、Token 统计、本地记忆与端到端加密多端互联。
</p>

<p align="center">
  <a href="https://github.com/magalab/codux/releases/latest"><img src="https://img.shields.io/github/v/release/magalab/codux?label=release&color=blue" alt="最新版本"></a>
  <a href="https://github.com/magalab/codux/releases"><img src="https://img.shields.io/github/downloads/magalab/codux/total?label=downloads&color=brightgreen" alt="总下载量"></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-8250df" alt="支持平台">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/magalab/codux?color=orange" alt="开源协议"></a>
  <a href="https://github.com/magalab/codux/stargazers"><img src="https://img.shields.io/github/stars/magalab/codux?color=yellow" alt="GitHub stars"></a>
</p>

<p align="center">
  <a href="https://github.com/magalab/codux">项目仓库</a> &middot;
  <a href="https://github.com/magalab/codux/releases/latest">下载</a> &middot;
  <a href="CHANGELOG.zh-CN.md">更新日志</a> &middot;
  <a href="https://github.com/magalab/codux/issues">反馈</a>
</p>

<p align="center">
  <a href="README.md">English</a> | 简体中文
</p>

---

![Codux](docs/images/screenshot.png)

## 核心特性

Codux 是面向重度 AI 编程 CLI 开发者的原生控制台，专注于多项目、多 worktree 与长会话 Agent 任务的稳定运行。

- **以 Worktree 为中心的工作区**：在同一窗口管理多个项目与 Git worktree，每个任务独立保留终端、Git diff/状态、文件与 AI 会话。
- **核心 AI CLI 集成**：通过非侵入式 wrapper 与适配器支持 **Codex**、**Claude Code**、**OpenCode**、**Agy**，提供实时状态、历史会话恢复与模型/权限控制。
- **Token 统计与本地记忆**：按工具、模型、项目、worktree 与日期统计 Token 用量；本地保存项目画像与偏好记忆，并自动注入支持的 CLI，不污染仓库文件。
- **自定义外部打开应用**：内置系统 Terminal，同时支持在「设置 → 通用 → 外部打开应用」或工具栏「添加应用…」中自由添加常用编辑器和终端。
- **端到端加密多端互联**：基于 [iroh](https://iroh.computer)，桌面端、手机端与无头主机端（`codux-agent`）经加密 P2P / 中继直连，无需公网 IP。
- **Windows + WSL 原生集成**：将已安装的 WSL 发行版作为原生运行环境，文件、Git、worktree、终端和 AI 会话全部留在 Linux 中运行。
- **本地优先**：项目、会话、记忆与统计数据全部留在本地，无云端依赖、无需注册账号。

## 快速上手

macOS 使用 [Homebrew](https://brew.sh) 安装：

```bash
brew install --cask magalab/tap/codux
```

1. **打开项目**：自动识别 Git worktree 与项目会话。
2. **在内置终端启动 AI CLI**（`codex`、`claude`、`opencode`、`agy`）：零配置开启实时状态、Token 统计与本地记忆注入。
3. **按需添加外部应用**：通过工具栏打开菜单的「添加应用…」或「设置 → 通用」添加常用编辑器 / 终端。

Windows、Linux 或手动下载见下方[下载](#下载)。

## AI CLI 支持

Codux 坚持非侵入原则：不会向仓库写入提示词文件，也不会修改全局 AI CLI 配置。

| AI CLI | 实时状态 | Token 用量 | 模型设置 | 完全权限模式 | 本地记忆注入 |
| :--- | :---: | :---: | :---: | :---: | :--- |
| Codex | ✓ | ✓ | ✓ | ✓ | ✓（via developer instructions） |
| Claude Code | ✓ | ✓ | ✓ | ✓ | ✓（via `--append-system-prompt`） |
| OpenCode | ✓ | ✓ | ✓ | ✓ | ✓（via Codux 托管 plugin 配置） |
| Agy | ✓ | ✓ | ✓ | ✓ | 不注入（暂无非侵入通道） |

## 多端互联与主机端

桌面端、手机端和主机端作为对等节点通过端到端加密 P2P / 中继互联，实际任务始终留在主机上运行，切换设备不中断会话。

```mermaid
flowchart LR
    subgraph drivers["操控端"]
        P["手机"]
        D["桌面端"]
    end
    subgraph hosts["主机（任务运行位置）"]
        D2["另一台桌面端"]
        H["无头主机端（codux-agent）"]
    end
    P -->|"端到端加密 P2P / 中继"| D2
    P -->|"端到端加密 P2P / 中继"| H
    D -->|"端到端加密 P2P / 中继"| D2
    D -->|"端到端加密 P2P / 中继"| H
```

## 下载

### 桌面端

macOS 使用 [Homebrew](https://brew.sh) 安装：

```bash
brew install --cask magalab/tap/codux
```

或从 [GitHub Releases](https://github.com/magalab/codux/releases/latest) 直接下载安装包：

| 平台 | 下载 |
| :--- | :--- |
| macOS · Apple 芯片 | [`codux-macos-aarch64.dmg`](https://github.com/magalab/codux/releases/latest/download/codux-macos-aarch64.dmg) |
| macOS · Intel | [`codux-macos-x86_64.dmg`](https://github.com/magalab/codux/releases/latest/download/codux-macos-x86_64.dmg) |
| Windows 11 · x64 | [`codux-windows-x86_64-setup.exe`](https://github.com/magalab/codux/releases/latest/download/codux-windows-x86_64-setup.exe) |

### 主机端（`codux-agent`）

macOS / Linux 一键安装（自动识别架构并安装为 `codux`）：

```bash
curl -fsSL https://raw.githubusercontent.com/magalab/codux/main/apps/agent/scripts/install.sh | sh
```

| 平台 | 下载 |
| :--- | :--- |
| macOS · Apple 芯片 | [`codux-macos-aarch64`](https://github.com/magalab/codux/releases/latest/download/codux-macos-aarch64) |
| macOS · Intel | [`codux-macos-x86_64`](https://github.com/magalab/codux/releases/latest/download/codux-macos-x86_64) |
| Linux · arm64 | [`codux-linux-aarch64`](https://github.com/magalab/codux/releases/latest/download/codux-linux-aarch64) |
| Linux · x64 | [`codux-linux-x86_64`](https://github.com/magalab/codux/releases/latest/download/codux-linux-x86_64) |
| Windows · x64 | [`codux-windows-x86_64.exe`](https://github.com/magalab/codux/releases/latest/download/codux-windows-x86_64.exe) |

安装后依次执行 `codux config` → `codux install` → `codux qrcode`，完整命令说明见 [`apps/agent/README.md`](apps/agent/README.md)。

### 移动端

可从 [GitHub Releases](https://github.com/magalab/codux/releases)（`mobile-v*` 标签）下载 Android APK，或基于 [`apps/mobile`](apps/mobile) 源码自行构建。

## 快捷键

| 操作 | 快捷键 |
| :--- | :----- |
| 新建分屏 | `⌘T` |
| 切换 Git 面板 | `⌘G` |
| 切换 AI 面板 | `⌘Y` |
| 切换项目 | `⌘1` – `⌘9` |

所有快捷键均可在 **设置 → 快捷键** 中自定义。

## 系统要求

- **桌面端**：macOS 14.0 (Sonoma)+ 或 Windows 11
- **主机端（`codux-agent`）**：macOS、Linux 或 Windows（`x86_64` / `arm64`）

## 从源码构建

```bash
# 桌面端
cargo run -p codux

# 主机端
cargo run -p codux-agent
```

## 反馈与日志

欢迎在 [GitHub Issues](https://github.com/magalab/codux/issues) 提交 Bug 或建议。

可通过 **帮助 → 导出诊断包** 生成日志压缩包，或手动查看运行日志：

- macOS：`~/Library/Application Support/Codux/logs/runtime-rust.log`
- Windows：`%APPDATA%\Codux\logs\runtime-rust.log`

## 上游致谢与协议

本仓库最初派生自 [duxweb/codux](https://github.com/duxweb/codux)，现已独立精简并持续维护。衷心感谢原作者对 Codux 的开创性工作。

本项目基于 [GPL-3.0 协议](LICENSE) 开源。
