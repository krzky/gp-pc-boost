# <img src="assets/gp-pc-boost.png" width="36" align="absmiddle" alt="GP PC Boost" /> gp-pc-boost

[![License: All Rights Reserved](https://img.shields.io/badge/License-All%20Rights%20Reserved-red.svg)](LICENSE)
[![Wiki](https://img.shields.io/badge/Docs-GitHub%20Wiki-blueviolet.svg)](https://github.com/krzky/gp-pc-boost/wiki)
[![Latest Release](https://img.shields.io/github/v/release/krzky/gp-pc-boost)](https://github.com/krzky/gp-pc-boost/releases/latest)

Native **Windows 12 Fluent 2 multi-monitor taskbar (`gp-taskbar`)** and Windows PC performance/audit toolkit written in Rust & Win32/DWM — zero Electron/WebView runtime overhead, single standalone native executable.

> Full documentation, step-by-step Coucou installation & AI import guide, and every feature walkthrough live in the **[GitHub Wiki](https://github.com/krzky/gp-pc-boost/wiki)** and [`docs/COUCOU_INTEGRATION.md`](docs/COUCOU_INTEGRATION.md).

<p align="center">
  <img src="assets/preview-hero-liquid-glass.jpg" alt="gp-taskbar — Apple Dark Liquid Glass Win12 Split with App Preview" width="100%" />
</p>

## Visual Overview

| Four Fluent 2 Layouts (`Win12 Split`, `Reversed`, `Unified Top / Bottom`) | GP PC Boost Desktop UI (`gp-pc-boost-ui.exe`) |
| :---: | :---: |
| <img src="assets/preview-layouts.jpg" alt="Four Fluent 2 Taskbar Layouts" width="100%" /> | <img src="assets/preview-desktop-ui.jpg" alt="GP PC Boost Native Dark Fluent Desktop UI" width="100%" /> |

## Features (`gp-taskbar`)

- **Apple Dark Liquid Glass Engine (Default)**: Native Rust 80%-transparent dark glass (`WS_EX_LAYERED` per-pixel alpha with smoked obsidian tint, curved top meniscus highlight, subtle diagonal sheen, and Apple dual-arc Fresnel specular rim) across every taskbar island, **App Preview**, **Coucou Hub**, Virtual Desktops flyout, Search Bar/Results, Tray Overflow, Settings Popup, and Tooltips — with **0% flat Windows 11 DWM box artifacts**, **0% idle CPU**, **100% crisp opaque icons & labels**, and **full Snipping Tool / PrintScreen screenshot support** (no capture exclusion). Switchable live to **System**, **Frosted Glass**, or **Solid** anytime.
- **Four Fluent 2 Layouts**: `Win12 Split` (App Dock Top · Info/Status Bottom), `Win12 Split Reversed` (`--split-reversed` — App Dock Bottom · Info/Status Top), `Unified Top`, and `Unified Bottom`.
- **Hardware-VSync Spring Animations**: 60–240 Hz `DwmFlush()`-paced critically-damped springs for bar reveals, auto-hide glides, flyouts, and search morphing (0% idle CPU).
- **Native Windows Fullscreen Gaming Mode**: Automatically suppresses all taskbar bars, popups, tooltips, and edge sensors per-monitor during exclusive or borderless fullscreen games (while ignoring normal maximized desktop windows). Pressing the **Windows key** immediately reveals the taskbar over anything.
- **Built-in Native Search**: Instant app/settings/calculator/web search bar with smooth pill morph and zero focus-steal issues.
- **Multi-Monitor & Live DWM Previews**: Per-monitor filtering, live thumbnail hover previews, drag-to-reorder pinned apps, system tray overflow flyout, CPU/RAM/battery telemetry, and system accent/dark/light/glass theming.
- **100% Reversible**: Right-click → **Restore Stock Taskbar** or run `Uninstall-Taskbar.bat` to restore the default Windows taskbar cleanly at any time.

## Install (Windows 10 / 11 x64)

### Option 1 — Quick Install from Releases (Recommended)
1. Download **`gp-pc-boost-v0.1.4-windows-x64.zip`** from the [Releases](https://github.com/krzky/gp-pc-boost/releases) page.
2. Extract the zip anywhere and double-click **`Install-Taskbar.bat`**.
   - Installs `gp-taskbar.exe` (plus `gp-pc-boost-ui.exe` and `gp-pc-boost.exe`) into `%LOCALAPPDATA%\gp-pc-boost\bin`.
   - Registers automatic startup on login (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run\gp-taskbar`) — no administrator rights required.
   - Launches `gp-taskbar.exe` immediately.

### Option 2 — Portable Zero-Install
- Download **`gp-taskbar-v0.1.4-windows-x64.exe`** from [Releases](https://github.com/krzky/gp-pc-boost/releases) and double-click it directly.

### Uninstall / Restore Stock Windows Taskbar
- Double-click **`Uninstall-Taskbar.bat`** (or run `gp-taskbar.exe --restore` to restore the stock Windows taskbar without uninstalling).

## Configuration

Settings are stored in `%APPDATA%\gp-pc-boost\taskbar.ini` and can be toggled live from the taskbar's **Settings** gear button or right-click menu:
- Taskbar Size (`Compact`, `Small`, `Standard`, `Large`)
- Layout (`Win12 Split`, `Split 12 Rev` [Dock Bottom · Info Top], `Unified Top`, `Unified Bottom`) & Dock Edge (`Top`, `Bottom`) — also available directly from the right-click **Layout** submenu or CLI (`--split`, `--split-reversed`, `--top`, `--bottom`)
- Theme (`System`, `Dark`, `Light`) & Glass Style (`Liquid Glass` [Apple Dark Refractive], `System`, `Frosted Glass`, `Solid`)
- Auto-Hide Dock, Status Strip (`Hover Edge` / `Always On`), and **Gaming Mode** (`Fullscreen` / `Off`)
- Tray icon density, hover previews, clock seconds, Search, Task View, CPU/RAM telemetry, Show Desktop strip

## Build from Source

Requires Rust (2024 edition) on Windows x64:

```powershell
cargo test --lib
cargo build --release --bin gp-taskbar
# Optional full suite (requires local winrust-common workspace):
cargo build --release
```

## Desktop Boost UI & CLI

```powershell
# Launch native dark-mode Win32 desktop UI:
.\gp-pc-boost-ui.exe

# Read-only CLI system inspection:
.\gp-pc-boost.exe audit
.\gp-pc-boost.exe report
.\gp-pc-boost.exe disk clean-preview
.\gp-pc-boost.exe tune preview
```

## Optional Coucou Companion Integration

`gp-taskbar` supports live docked integration with **[Coucou](https://github.com/Louis-CFM/coucou)** by **Louis Raillé** (MIT source; brand, Mochi character, icons, and sounds reserved under upstream `LICENSE-ASSETS.md`).

Because upstream forbids redistributing Coucou binaries or Mochi artwork, `gp-pc-boost` does not ship any Coucou package or signing keys. Instead, see:
- **[`docs/COUCOU_INTEGRATION.md`](docs/COUCOU_INTEGRATION.md)** — full IPC spec + copy-paste prompt so you (or your AI coding assistant) can apply the exact taskbar integration to your own local clone of `Louis-CFM/coucou`.
- **[`scripts/setup-coucou-self-signed.ps1`](scripts/setup-coucou-self-signed.ps1)** — generates a fresh local per-PC self-signed certificate on the fly at install time, signs your locally built `.msix` with an ephemeral random password (immediately wiped), and installs it cleanly.

## Credits & Upstream Projects

This project would not exist without the work of these open-source authors:

- **[WinRust](https://github.com/Lemxy/WinRust)** by **Lemxy** (MIT / Apache-2.0) — foundational `winrust-common` crate and native Windows component replacement architecture.
- **[rust-anything](https://github.com/erkamyaman/rust-anything)** by **Erkam Yaman (`erkamyaman`)** (MIT) — fast local NTFS file indexing & search inspiration.
- **[Coucou](https://github.com/Louis-CFM/coucou)** by **Louis Raillé (`Louis-CFM`)** (MIT source; brand/character assets reserved) — optional assistant island integration and spring motion inspiration.
- **[Goose](https://github.com/aardappel/goose)** by **Wouter van Oortmerssen (`aardappel`)** (Apache-2.0) — benchmark script language (`bench/speed_bench.goose`).
- **[windows-rs / windows-sys](https://github.com/microsoft/windows-rs)** by **Microsoft** (MIT / Apache-2.0) — Rust Win32 & DWM bindings.

## License

- **All Rights Reserved (Source-Available):** Copyright © 2026 `krzky`. Source code is publicly viewable for **personal, non-commercial use** only. **Commercial use, resale, redistribution, and publishing forks or derivative works are prohibited** without prior written permission. See [LICENSE](LICENSE) and [LICENSE-ASSETS.md](LICENSE-ASSETS.md).
- **Contributing:** Bug reports, ideas, and code improvements are welcome via **GitHub Issues** and **Pull Requests** at [`krzky/gp-pc-boost`](https://github.com/krzky/gp-pc-boost) (GitHub forks are permitted solely to prepare and submit Pull Requests back to this repository).
- **Upstream attribution:** Full upstream open-source license texts and copyright notices (`WinRust`, `rust-anything`, `Coucou`, `Goose`, `windows-rs`) are preserved in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
