# Native Windows Fullscreen Gaming Mode & Windows Key Reveal

## Per-Monitor Fullscreen Gaming Mode (`gaming_mode=auto`, On by Default)
When a game or video runs in **exclusive DirectX/Vulkan fullscreen** (`QUNS_RUNNING_D3D_FULL_SCREEN` / `QUNS_PRESENTATION_MODE`) or **borderless fullscreen** (captionless `WS_POPUP` / F11 video covering the monitor):

1. **Instant Suppression (<1ms):** Triggered immediately on `EVENT_SYSTEM_FOREGROUND` and `HSHELL_RUDEAPPACTIVATED`.
2. **Zero Pops & Zero Edge Triggers:** Immediately hides ALL taskbar surfaces (`Dock`, `TopLeft`, `TopCenter`, `TopRight`) **and BOTH edge sensors** on that monitor — hovering or slamming the cursor to the top/bottom screen edge while gaming will **never** pop up the bar or steal clicks.
3. **Zero Repaint Overhead:** Skips GDI/DWM bar repaints on fullscreen monitors so gameplay stays stutter-free.
4. **Zero False Positives on Desktop Apps:** Ignores ordinary maximized windows (browsers, IDEs, Discord, File Explorer, frameless Electron windows keeping `WS_THICKFRAME`), windowed games, cloaked virtual-desktop windows, and Windows shell flyouts.
5. **Per-Monitor Aware:** Gaming fullscreen on Monitor 1 suppresses **only Monitor 1** — Monitor 2's taskbar continues working normally.

Toggle anytime via Settings → **Gaming Mode** (`Fullscreen` / `Off`) or right-click → **Gaming Mode (Hide in Fullscreen)**.

## Instant Windows Key Reveal ("Appears No Matter What")
- A lightweight `WH_KEYBOARD_LL` observer detects solo `VK_LWIN` / `VK_RWIN` taps (never blocks keys and ignores `Win+<key>` chords like `Win+Shift+S` or `Win+G`).
- Pressing **`Win`** immediately overrides Gaming Mode and auto-hide, slides out both the App Dock and Status Strip on top (`HWND_TOPMOST`), and keeps them pinned visible for the entire time **Start Menu**, **Search**, **Calendar / Notification Center**, or **Quick Settings** is open.
- Tapping `Win` again or clicking back into your fullscreen game immediately dismisses the override and re-engages Gaming Mode or auto-hide cleanly.
