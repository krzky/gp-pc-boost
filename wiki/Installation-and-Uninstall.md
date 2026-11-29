# Installation & Uninstall

## Option 1 — Quick Installer Zip (Recommended)
1. Download **`gp-pc-boost-vX.Y.Z-windows-x64.zip`** from [GitHub Releases](https://github.com/krzky/gp-pc-boost/releases/latest).
2. Extract the zip to any folder.
3. Double-click **`Install-Taskbar.bat`**.
   - Installs `gp-taskbar.exe`, `gp-pc-boost-ui.exe`, and `gp-pc-boost.exe` into `%LOCALAPPDATA%\gp-pc-boost\bin`.
   - Registers automatic login startup (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run\gp-taskbar`) — **no Administrator rights required**.
   - Launches `gp-taskbar.exe` immediately.

> Optional flags for `scripts\install-taskbar.ps1`:
> - `-NoStartup` — install without registering Windows login auto-start.
> - `-NoLaunch` — install files without launching immediately.

## Option 2 — Portable Zero-Install
1. Download **`gp-taskbar-vX.Y.Z-windows-x64.exe`** from [GitHub Releases](https://github.com/krzky/gp-pc-boost/releases/latest).
2. Double-click it directly — no installation or registry writes required.

## Option 3 — Build from Source
Requires Rust (2024 edition) on Windows x64:
```powershell
git clone https://github.com/krzky/gp-pc-boost.git
cd gp-pc-boost
cargo test --lib
cargo build --release --bin gp-taskbar
```

## Uninstall or Restore Stock Windows Taskbar
`gp-taskbar` is **100% reversible**:
- **Temporary exit:** Right-click the taskbar → **Restore Stock Taskbar** (or run `gp-taskbar.exe --restore`).
- **Full uninstall:** Double-click **`Uninstall-Taskbar.bat`** (stops `gp-taskbar`, restores Explorer's stock taskbar, removes startup entry, and deletes `%LOCALAPPDATA%\gp-pc-boost\bin`). Pass `-RemoveConfig` to `scripts\uninstall-taskbar.ps1` if you also want to delete `%APPDATA%\gp-pc-boost\taskbar.ini`.
