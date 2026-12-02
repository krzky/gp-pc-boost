# Taskbar Features & Settings

## 1. Apple Dark Liquid Glass Engine & Four Layouts
- **Apple Dark Liquid Glass (Default `glass=liquid_dark`):** Native Rust 80%-transparent dark smoked obsidian glass (`src/taskbar/liquid_glass.rs`) with curved top meniscus reflection, subtle diagonal liquid sheen, and Apple's dual-arc Fresnel specular rim — rendered with **0% flat Windows 11 DWM box, border, or shadow**, **0% idle CPU**, **100% full-opacity icons & labels**, and **full Windows Snipping Tool / PrintScreen screenshot support** across every taskbar island, **App Preview**, **Coucou Hub**, Virtual Desktops flyout, Spotlight Search Bar & Results, System Tray Overflow, Settings Popup, and Tooltips.
  - Switch live to **System**, **Frosted Glass**, or **Solid** anytime under **Glass Style** in Taskbar Settings — or launch with `--liquid`, `--frosted`, or `--solid`.
- Switch layouts live from the right-click **Layout** submenu, the **Settings** gear icon, or CLI (`--split`, `--split-reversed`, `--top`, `--bottom`):
  - **`Win12 Split`** (`--split`) — Floating App Dock on the **Top** edge + floating Status / Search / Calendar / Telemetry / Tray modules on the **Bottom** edge.
  - **`Win12 Split Reversed`** (`--split-reversed` / `Split 12 Rev`) — Floating App Dock on the **Bottom** edge + floating Status / Search / Calendar / Telemetry / Tray modules on the **Top** edge.
  - **`Unified Top`** (`--top`) — Single-edge 3-island bar pinned to the top of each monitor.
  - **`Unified Bottom`** (`--bottom`) — Classic single-edge 3-island bar at the bottom of each monitor.

![Four Fluent 2 Taskbar Layouts](https://raw.githubusercontent.com/krzky/gp-pc-boost/main/assets/preview-layouts.jpg)

## 2. Hardware-VSync Spring Engine
- Driven by `DwmFlush()` at native monitor refresh rates (`60–240 Hz`) with sub-microsecond delta timing and **0% idle CPU** when animations settle.
- Critically-damped smooth hide glide (~600ms) matching native Windows 11 taskbar tuck-away motion.

## 3. Multi-Window Grid & Compact List Picker (No Alt-Tab Needed)
- **All Background Windows Included:** Properly enumerates secondary `WS_EX_APPWINDOW` windows just like Windows Alt-Tab.
- **Adaptive Layout (up to 32 windows per app):**
  - **1–6 windows:** Single row of live 60fps DWM thumbnail cards.
  - **7–12 windows:** Automatic 2-row live DWM thumbnail grid.
  - **>12 windows (or narrow/portrait monitors):** Automatic Windows 11-style compact vertical window list with active accent bar, minimized indicator, and `×` close buttons.
- **Mouse Shortcuts:**
  - **Hover** a running app icon → non-activating live preview.
  - **Left-Click** a multi-window app icon → toggles the **pinned** multi-window picker (`Esc` or click outside to close).
  - **Left-Click** a single-window app icon → focus / minimize toggle.
  - **Ctrl + Left-Click** → cycles straight through MRU windows.
  - **Shift + Left-Click** or **Middle-Click** → opens a new window.
  - **Shift + Ctrl + Left-Click** → launches as Administrator.
  - **Right-Click** → lists up to 32 open windows (active checked), Pin/Unpin, Minimize/Restore, Close All.
  - **Drag icons horizontally** → reorder apps (persisted in `%APPDATA%\gp-pc-boost\taskbar_order.txt`).
  - **Drag & drop `.exe` / `.lnk` files onto the dock** → pin instantly.

## 4. Virtual Desktops Integration (Task View Button)
- **Live Multi-Desktop Awareness:** Reads Windows' live Virtual Desktops (`HKCU\...\VirtualDesktops`) with custom desktop names (`Work`, `Gaming`, or `Desktop 1..N`).
- **Live Visual Indicators:** When multiple desktops are active, the **Task View** icon displays a blue desktop number badge (`1`, `2`, `3`…) and the `TopLeft` workspace pill prefixes your active desktop name (e.g. `Desktop 2 · Editor`).
- **Fluent 2 Desktops Switcher Flyout:**
  - **Left-Click Task View** → opens the smooth VSync Desktops Switcher Flyout showing all parallel desktops (`Active` highlight, 1-click switch, `×` close desktop, `+ New desktop`, and `Task View ↗` button).
  - **Scroll Wheel over Task View** → instantly switches Previous / Next Virtual Desktop (`Win+Ctrl+Left` / `Win+Ctrl+Right`).
  - **Middle-Click Task View** → instantly creates a new Virtual Desktop (`Win+Ctrl+D`).
  - **Right-Click Task View** → opens native Windows Task View (`Win+Tab`).

## 5. Native Search Bar
- Click **Search** (or trigger `WM_APP_OPEN_SEARCH`) for a frameless morphing Fluent 2 search bar supporting **Apps**, **Settings**, **Files**, **Calculator**, shell commands (`> cmd`), and direct web URLs.
- Stays strictly on top (`HWND_TOPMOST`) without stealing or leaving resize/fade artifacts.

## 5. System Tray, Telemetry & Controls
- Native tray icon host with customizable on-bar limit (`Auto 6`, `Compact 3`, `Expanded 10`, `Chevron Only`) + animated `^` overflow flyout.
- Drag tray icons directly between the bar and overflow flyout to pin/unpin or reorder.
- Live **CPU / RAM**, **Battery**, **Network**, **Volume** (scroll to adjust, middle-click to mute, click for Quick Settings), **Keyboard Layout** (`Win+Space`), **Clock & Calendar** (`Win+N`), and **Show Desktop** strip (`Win+D`).

## 6. Configuration (`%APPDATA%\gp-pc-boost\taskbar.ini`)
| Key | Values | Default |
|---|---|---|
| `layout` | `win12_split`, `win12_split_reversed`, `unified_top`, `unified_bottom` | `win12_split` |
| `dock_edge` | `top`, `bottom` | `top` |
| `dock_size` | `compact` (34px), `small` (40px), `standard` (48px), `large` (56px) | `compact` |
| `align` | `system`, `center`, `left` | `system` |
| `multimon` | `system`, `all`, `primary` | `system` |
| `theme` | `system`, `dark`, `light` | `system` |
| `glass` | `liquid_dark` (Apple Dark Liquid Glass), `system`, `frosted`, `solid` | `liquid_dark` |
| `autohide` | `0`, `1` | `0` |
| `status_autohide` | `0`, `1` | `1` |
| `gaming_mode` | `auto` (Fullscreen Only), `off` | `auto` |
| `tray_mode` | `auto6`, `compact3`, `all10`, `chevron` | `auto6` |
| `show_previews`, `show_seconds`, `show_search`, `show_coucou`, `show_taskview`, `show_telemetry`, `show_desktop_btn` | `0`, `1` | all `1` except `show_seconds=0` |
