# Coucou Companion — Installation & AI Feature Import Guide

> **Upstream Credits & License Policy**
>
> **[Coucou](https://github.com/Louis-CFM/coucou)** is created by **Louis Raillé (`Louis-CFM`)** (MIT source code; names **"Coucou"/"Mochi"**, Mochi character, icons, and sounds reserved under [`LICENSE-ASSETS.md`](https://github.com/Louis-CFM/coucou/blob/main/LICENSE-ASSETS.md)).
>
> Because upstream prohibits redistributing Coucou binaries or Mochi artwork, `gp-pc-boost` does **not** ship any Coucou package or signing keys. Instead, follow the steps below to install Coucou from upstream, import every custom ability via your AI coding assistant (or manually), and sign your local build with a freshly generated per-PC certificate.

---

## Step 1 — Install Coucou on Windows

### Option A: Official Upstream Pre-Built Installer (Standard Coucou)
1. Download `Coucou-Windows-setup.exe` from **[Louis-CFM/coucou Releases](https://github.com/Louis-CFM/coucou/releases)**.
2. Run it (per-user install, no admin needed; click **More info → Run anyway** on SmartScreen if prompted).
3. Launch `gp-taskbar.exe` — it detects Coucou automatically.

### Option B: Clone & Build Locally (To Import All 14 Custom Abilities Below)
Install prerequisites first:
- Git (`winget install Git.Git`)
- Rust MSVC toolchain (`winget install Rustlang.Rustup`)
- Node.js 20+ (`winget install OpenJS.NodeJS.LTS`)
- Visual Studio 2022 Build Tools (Desktop C++ + Windows 10/11 SDK for `makeappx.exe` & `signtool.exe`)

```powershell
git clone https://github.com/Louis-CFM/coucou.git
cd coucou\windows
npm install
npm run tauri build
```

---

## Step 2 — All 14 Custom Abilities You Can Import

| # | Ability | Modules | What It Does |
|---|---|---|---|
| 1 | **`gp-taskbar` Fused Capsule IPC** | `island.rs`, `pipe.rs`, `island.ts`, `style.css` | Detects `gp_taskbar_host`, streams live bounds via `WM_APP + 16` (`mode 0/1/2`), handles `taskbar_cmd` (`dock_sync`, `dock_expand`, `dock_toggle`, `dock_hide`, `dock_detach`), and keeps the floating 8px all-4-corners-rounded pill shape across `Win12Split`, `UnifiedTop`, and `UnifiedBottom`. |
| 2 | **Gaming Mode `QUNS_BUSY` Guard** | `gaming.rs` | Prevents ordinary maximized desktop windows from falsely triggering Gaming Mode when `gp-taskbar` hides `Shell_TrayWnd`, while keeping exclusive/borderless fullscreen detection accurate. |
| 3 | **Multi-Agent Hook Installers** | `agents.rs`, `config_file.rs`, `settings/agents.ts` | Safe one-click hook installation for Claude Code, Antigravity, Codex, OpenCode, Cursor, Gemini CLI with diff preview, fingerprint check, dated backup, and atomic write. |
| 4 | **Antigravity Command Approval Gate** | `agy_approvals.rs`, `agy_rules.rs` | Intercepts Antigravity `PreToolUse` shell commands that have no explicit rule and shows a fail-safe **Allow / Deny** card in the island. |
| 5 | **Live Diff Viewer** | `live_diff.rs`, `hook/src/diffcap.rs`, `diff.ts` | Streams AI file edits live into the island with 1-click jump to VS Code or Explorer. |
| 6 | **Claude Plan Usage Gauges** | `plan_usage.rs`, `hook/src/statusline.rs`, `usage.ts` | Displays live Pro/Max rate-limit gauges via `coucou-hook --statusline` while chaining cleanly with any existing status line. |
| 7 | **Session Launcher** | `launch.rs`, `launch.ts` | Starts new AI agent sessions directly from the island using safe temp prompt files in `%USERPROFILE%\.coucou\launch`. |
| 8 | **Universal SMTC Media Ticker** | `media.rs` | Event-driven Windows SMTC listener (zero timers) showing live Now-Playing ticker, album art, and playback controls for Spotify, YouTube Music, browsers, etc. |
| 9 | **Productivity Widgets** | `widgets.rs` | Focus timer (Pomodoro), Water reminder, and persistent To-Do list (`todos.json`) with custom chimes. |
| 10 | **System Indicators** | `indicators.rs` | Live Battery %, Caps Lock, Keyboard language, rate-limited Volume HUD, and Audio output switcher. |
| 11 | **Universal File Shelf & Drag-Drop** | `shelf.rs`, `webview_drop.rs`, `session-drop.ts` | WebView2 native drag-drop from ALL Explorer views into `%USERPROFILE%\.coucou\shelf`, preserving original filenames on drag-out. |
| 12 | **Global Shortcuts & Custom Sounds** | `shortcuts.rs`, `sounds.rs` | Opt-in `Ctrl+Alt+*` hotkeys (`RegisterHotKey`) and `%USERPROFILE%\.coucou\sounds` custom chime overrides. |
| 13 | **Reactions & 4-Worker Runtime Cap** | `reactions.rs`, `lib.rs` | Interactive cheers/expressions + capped 4-worker Tokio runtime for minimal RAM on high-core CPUs. |
| 14 | **Apple Dark Liquid Glass Engine** | `glass.rs`, `glass.ts`, `theme.ts`, `style.css` | 80%-transparent smoked obsidian `WS_EX_LAYERED` pane with dual-arc Fresnel rim, 0% flat Win11 DWM box, 0% idle CPU, live animation tracking, 100% Snipping Tool / PrintScreen screenshot support, and clean 96px left-gutter `.launch-card` styling. |

---

## Step 3 — Import via Any AI Coding Assistant (Copy-Paste Prompt)

Open your local clone of `https://github.com/Louis-CFM/coucou` in Antigravity, Claude Code, Cursor, or Codex and paste:

```text
Follow docs/COUCOU_INTEGRATION.md in https://github.com/krzky/gp-pc-boost and implement
the gp-taskbar Windows integration on top of this local clone of Louis-CFM/coucou:
1. gp_taskbar_host detection + WM_APP_COUCOU_RECT (WM_APP + 16) in windows/src-tauri/src/island.rs.
2. taskbar_cmd JSON pipe commands (dock_sync, dock_expand, dock_toggle, dock_show, dock_hide, dock_detach) in windows/src-tauri/src/pipe.rs.
3. Universal floating 8px all-4-corners-rounded pill style across Win12Split (own_wake=false), UnifiedTop (bottom-center, own_wake=true), and UnifiedBottom (top-center, own_wake=true).
4. Maximized-desktop-window guard for QUNS_BUSY in windows/src-tauri/src/gaming.rs.
5. Also enable the optional abilities listed in Part 2 of docs/COUCOU_INTEGRATION.md that I want (multi-agent hooks, Antigravity approval gate, live diff viewer, plan usage gauges, session launcher, SMTC media ticker, widgets, system indicators, WebView2 file shelf, shortcuts, custom sounds, 4-worker Tokio cap).
Never create or commit any .pfx, .cer, or signing passwords. Preserve all upstream MIT and LICENSE-ASSETS.md notices.
```

For exact wire-level structs and bit-packing details, see [`docs/COUCOU_INTEGRATION.md`](https://github.com/krzky/gp-pc-boost/blob/main/docs/COUCOU_INTEGRATION.md).

---

## Step 4 — Generate Your Own Local Self-Signed Certificate & Install (MSIX)

If you package your local Coucou build as an `.msix`, run [`scripts/setup-coucou-self-signed.ps1`](https://github.com/krzky/gp-pc-boost/blob/main/scripts/setup-coucou-self-signed.ps1) from `gp-pc-boost`:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\setup-coucou-self-signed.ps1 `
    -MsixPath "C:\path\to\your\built\Coucou.msix"
```

This automatically generates a **fresh local per-PC CodeSigning certificate** in `Cert:\CurrentUser\My`, trusts its public `.cer` locally (`Cert:\LocalMachine\TrustedPeople`), signs your `.msix` using a one-time random CSPRNG password, **immediately wipes the temporary `.pfx`**, and installs via `Add-AppxPackage`. Zero keys or passwords are ever saved to disk or Git.
