# Coucou Companion — Complete Installation, Self-Signing & AI Feature Import Guide

> **Upstream Credits & License Respect**
>
> **[Coucou](https://github.com/Louis-CFM/coucou)** is created by **Louis Raillé (`Louis-CFM`)**.
> - **Source Code:** Licensed under the **MIT License** (`Copyright (c) 2026 Louis Raillé`).
> - **Brand, Character & Assets:** Per Coucou's [`LICENSE-ASSETS.md`](https://github.com/Louis-CFM/coucou/blob/main/LICENSE-ASSETS.md), the names **"Coucou"** and **"Mochi"**, the Mochi character/expressions, app icons, and sounds remain **All Rights Reserved** to Louis Raillé and **must not be redistributed** as binaries or forks on GitHub Releases without written permission.
> - **Personal Local Build Allowed:** `LICENSE-ASSETS.md` explicitly allows you to *"Build and run Coucou from this repository, for yourself, as it is."*
>
> Because we respect Louis Raillé's license 100%, `gp-pc-boost` ships **zero Coucou binaries, artwork, or signing keys**. Instead, this document gives you:
> 1. Step-by-step instructions to install or build Coucou locally from upstream.
> 2. A complete blueprint + **copy-paste AI prompt** to import **every single custom ability** into your own local clone.
> 3. One-command **local self-signed certificate generation & MSIX installation** (zero shared keys or passwords).

---

## Part 1 — Installing Coucou on Windows

### Option A: Official Upstream Pre-Built Installer (Fastest)
1. Go to **[Louis-CFM/coucou Releases](https://github.com/Louis-CFM/coucou/releases)** and download `Coucou-Windows-setup.exe`.
2. Run the installer (per-user install, no admin required). If Windows SmartScreen appears, click **More info → Run anyway**.
3. Launch `gp-taskbar.exe` — it detects Coucou automatically when running.

### Option B: Clone & Build Locally (Required to Add Custom Features Below)
#### Prerequisites
- **Git** (`winget install Git.Git`)
- **Rust toolchain** (`winget install Rustlang.Rustup`, MSVC `x86_64-pc-windows-msvc`)
- **Node.js 20+** (`winget install OpenJS.NodeJS.LTS`)
- **Visual Studio Build Tools 2022** (Desktop development with C++ + Windows 10/11 SDK for `makeappx.exe` & `signtool.exe`)

#### Clone & Verify Baseline Build
```powershell
git clone https://github.com/Louis-CFM/coucou.git
cd coucou\windows
npm install
npm run tauri build
```

---

## Part 2 — Complete Catalog of Custom Abilities to Import

Every custom ability built for the `gp-taskbar` + Coucou Windows setup is documented below so you (or your AI coding assistant) can recreate any or all of them cleanly on top of your local `Louis-CFM/coucou` clone:

### 1. Native `gp-taskbar` Fused Capsule Integration (`island.rs`, `pipe.rs`, `island.ts`, `style.css`)
- **Host Detection:** Find `gp-taskbar`'s message window via `FindWindowW("gp_taskbar_host", NULL)` (`gp_taskbar_active()`).
- **Live Bounds Streaming (`WM_APP_COUCOU_RECT = WM_APP + 16`):**
  - `wp = ((state as usize) << 32) | ((phys_h & 0xFFFF) << 16) | (phys_w & 0xFFFF)`
  - `lp = ((phys_right as u32 as u64) << 32) | (phys_left as u32 as u64)`
  - `state = 0` (collapsed/hidden) → `gp-taskbar` restores centered `[Search | Calendar | Mochi]`.
  - `state = 1` (live horizontal pill, `h <= 68` logical px) → `gp-taskbar` wraps `[Search | <Live Coucou> | Calendar]` into ONE continuous rounded glass bar positioned strictly behind Coucou in Z-order.
  - `state = 2` (full interactive panel, `h > 68` logical px) → `gp-taskbar` steps `TopCenter` aside cleanly.
  - Deduplicate sends when `state` is unchanged and left/right moved `< 2px`.
- **Named-Pipe Dock Commands (`pipe.rs`):** Handle newline-delimited JSON `{"taskbar_cmd": ...}` before hook dispatch:
  - `dock_sync` / `dock_expand` / `dock_toggle` / `dock_show` with `edge: "bottom" | "top"`, `margin: 8`, `own_wake: bool` → emit `"taskbar-dock"` to webview (`Win12Split` uses `own_wake: false`; `UnifiedTop` docks bottom-center with `own_wake: true`; `UnifiedBottom` docks top-center with `own_wake: true`).
  - `dock_hide` → emit `"taskbar-dock-hide"` (tucks pill when `gp-taskbar` Search or Gaming Mode activates).
  - `dock_detach` → restore standalone island mode when `gp-taskbar` exits.
- **Universal Pill Shape (`style.css`):** Keep the floating `8px` edge gap and all-4-corners-rounded glass pill shape across all 3 `gp-taskbar` layouts.

### 2. Fullscreen Gaming Mode Guard (`gaming.rs`)
- When `gp_taskbar_active()` is `true` and `SHQueryUserNotificationState()` returns `QUNS_BUSY`: verify the foreground window is genuinely borderless fullscreen (NOT `IsZoomed(fg)` and NOT `WS_CAPTION`, and covers `mi.rcMonitor`).
- Prevents normal maximized desktop windows from falsely triggering Gaming Mode when `gp-taskbar` hides Explorer's `Shell_TrayWnd`, while keeping `QUNS_RUNNING_D3D_FULL_SCREEN` and `QUNS_PRESENTATION_MODE` instant and accurate.

### 3. Multi-Agent Hook & Plugin Installer (`agents.rs`, `config_file.rs`, `settings/agents.ts`)
- One-click safe hook installers for Claude Code, Antigravity, Codex, OpenCode, Cursor, Gemini CLI, etc.
- Uses strict JSON/config reading, pre-write diff preview, fingerprint verification, dated backups, and atomic write (`config_file.rs`) so user configs are never corrupted.

### 4. Antigravity Command Approval Gate (`agy_approvals.rs`, `agy_rules.rs`, `hook/src/main.rs`)
- Reads Antigravity's own `command(...)` permission rules (`agy_rules.rs`).
- When Antigravity's `PreToolUse` hook fires for a shell command with no rule (`Unknown`), relays `coucou_kind: "agy_pre_tool"` over the pipe and displays an **Allow / Deny / Reply in Terminal** card in the island.
- Fail-safe: only an explicit click on **Allow** executes the command.

### 5. Live Diff Viewer (`live_diff.rs`, `hook/src/diffcap.rs`, `src/core/diff.ts`, `src/views/diff.ts`)
- Captures AI file edits in real time and renders syntax-clean inline diffs inside the island.
- Clicking the jump icon opens the edited file directly in VS Code (or reveals it selected in File Explorer — never executing scripts directly).

### 6. Claude Plan Usage Gauges (`plan_usage.rs`, `hook/src/statusline.rs`, `src/core/plan.ts`, `src/views/usage.ts`)
- Installs `coucou-hook --statusline` to relay live Pro/Max `rate_limits` into island usage gauges while chaining cleanly with any previously configured status line (saved in `%USERPROFILE%\.coucou\statusline-previous.json`).

### 7. Session Launcher (`launch.rs`, `src/core/launch.ts`, `src/views/launch.ts`)
- Launch new Claude Code / AI sessions directly from the island.
- Passes prompts safely via temporary prompt files in `%USERPROFILE%\.coucou\launch` (outside MSIX AppData virtualization) instead of fragile shell argument escaping.

### 8. Universal Now-Playing Media Ticker & Cover Art (`media.rs`)
- Event-driven Windows `GlobalSystemMediaTransportControls` (SMTC) listener on a dedicated `coucou-media` thread (zero polling timers).
- Streams track title, artist, playback state, and base64 cover art to the island ticker for Spotify, YouTube Music, browsers, and any SMTC media player.

### 9. Productivity Widgets (`widgets.rs`)
- Built-in **Focus Timer (Pomodoro)**, **Water Reminder**, and persistent **To-Do List** (`todos.json`) with optional custom chimes and gentle island peeks.

### 10. System Indicators (`indicators.rs`)
- Live **Battery %**, **Caps Lock**, **Keyboard Layout**, **Volume HUD** (rate-limited), and **Audio Output Device** indicator/switcher.

### 11. Universal File Shelf & Explorer Drag-Drop (`shelf.rs`, `webview_drop.rs`, `src/views/session-drop.ts`)
- Uses WebView2 native drop handling so files can be dragged from **every** Windows Explorer view (classic Downloads/Documents folders as well as WinUI Home/Recent).
- Stores shelf items under `%USERPROFILE%\.coucou\shelf` (`shelf.json` + `files/<id>/<original-filename>`) so files keep their real names when dragged back out to Explorer, browsers, or AI chats. Folders are linked without copying.

### 12. Opt-In Global Keyboard Shortcuts (`shortcuts.rs`, `src/island/shortcuts.ts`)
- Dedicated `RegisterHotKey` thread supporting configurable `Ctrl+Alt+*` actions (off by default so it never conflicts with IDEs).

### 13. Custom Sound Packs & Runtime Efficiency (`sounds.rs`, `reactions.rs`, `lib.rs`)
- Drop custom `.wav`/`.mp3`/`.m4a` files into `%USERPROFILE%\.coucou\sounds` (or pick via Settings) to override built-in chimes.
- Interactive Mochi reactions & widget cheers (`reactions.rs`).
- Cap Tokio async runtime to `4` worker threads (instead of spawning 1 thread per logical CPU core) for minimal RAM & idle overhead.

### 14. Apple Dark Liquid Glass Engine (`glass.rs`, `glass.ts`, `theme.ts`, `style.css`)
- Replaces Windows 11's broken `ACCENT_ENABLE_BLURBEHIND` + stepped `SetWindowRgn` pane with a custom `WS_EX_LAYERED` per-pixel alpha dark glass pane (`DWMNCRP_DISABLED`, `DWMWCP_DONOTROUND`, `DWMWA_BORDER_COLOR = NONE`, `WDA_NONE`):
  - **80% transparent** smoked obsidian rounded box (~20% alpha), curved top meniscus reflection, subtle diagonal sheen, and Apple dual-arc Fresnel specular rim — with **0% flat Windows 11 DWM box**, **0% idle CPU**, **100% opaque icons/Mochi/labels**, and **full Snipping Tool / PrintScreen screenshot support**.
  - Tracks the island live on every animation frame (instead of hiding and flashing black on open/close/resize) and strips WebView2 opaque `backdrop-filter` stacking.
  - Includes complete `.launch-*` CSS styling with `96px` left gutter padding for the **New Claude Code session** view so Mochi never overlaps the prompt bar.

---

## Part 3 — Copy-Paste Prompt for Any AI Coding Assistant

Open your local clone of `https://github.com/Louis-CFM/coucou` in Claude Code, Antigravity, Cursor, or Codex and paste:

```text
Read docs/COUCOU_INTEGRATION.md from https://github.com/krzky/gp-pc-boost and apply
the requested Windows integration features to this local clone of Louis-CFM/coucou:

1. Mandatory for gp-taskbar docking:
   - Implement gp_taskbar_host detection + WM_APP_COUCOU_RECT (WM_APP + 16) bounds streaming in windows/src-tauri/src/island.rs.
   - Handle taskbar_cmd JSON commands (dock_sync, dock_expand, dock_toggle, dock_show, dock_hide, dock_detach) in windows/src-tauri/src/pipe.rs.
   - Keep the floating 8px all-4-corners-rounded pill shape across Win12Split (own_wake=false), UnifiedTop (bottom-center, own_wake=true), and UnifiedBottom (top-center, own_wake=true).
   - Add the maximized-desktop-window guard for QUNS_BUSY in windows/src-tauri/src/gaming.rs when gp_taskbar_active() is true.

2. Optional abilities to also port/enable (pick all or only the ones you want):
   - Multi-agent hook installers (agents.rs, config_file.rs)
   - Antigravity PreToolUse command approval gate (agy_approvals.rs, agy_rules.rs)
   - Live diff viewer (live_diff.rs, diffcap.rs)
   - Claude plan usage gauges (plan_usage.rs, statusline.rs)
   - Session launcher (launch.rs)
   - Universal SMTC Now-Playing media ticker (media.rs)
   - Focus timer, water reminder & to-do widgets (widgets.rs)
   - System indicators: battery, Caps Lock, keyboard layout, volume, audio device (indicators.rs)
   - Universal WebView2 file shelf drag-drop (shelf.rs, webview_drop.rs)
   - Opt-in Ctrl+Alt global shortcuts (shortcuts.rs) & custom sounds folder (sounds.rs)
   - Cap Tokio async runtime worker threads to 4.

Security & license rules:
- Never create or commit any .pfx, .cer, or signing password files inside the repo.
- Keep all upstream MIT and LICENSE-ASSETS.md notices intact.
- Verify with cargo test and npm run tauri build.
```

---

## Part 4 — Auto-Generate Your Own Certificate & Install Locally (MSIX)

If you package your local build as an `.msix`, **never use someone else's certificate or store a `.pfx` in Git**. Run our zero-credentials installer script from `gp-pc-boost`:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\setup-coucou-self-signed.ps1 `
    -MsixPath "C:\path\to\your\built\Coucou.msix"
```

What happens automatically on your PC:
1. Reads `Identity.Publisher` directly from your `.msix`'s `AppxManifest.xml`.
2. Generates a fresh local per-PC `CodeSigningCert` in `Cert:\CurrentUser\My` (valid 3 years; reused automatically on future local rebuilds).
3. Trusts the public `.cer` in `Cert:\LocalMachine\TrustedPeople` (prompts UAC once if not already trusted).
4. Signs the `.msix` with SHA-256 via Windows SDK `signtool.exe` using a **one-time CSPRNG random password** and **immediately deletes the temporary `.pfx`**.
5. Installs the package with `Add-AppxPackage -ForceApplicationShutdown`.
