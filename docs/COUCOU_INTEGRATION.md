# Coucou Companion Integration Guide (Self-Build & AI Prompt)

> **Upstream Credits & License Respect**
>
> **[Coucou](https://github.com/Louis-CFM/coucou)** is created by **Louis Raillé (`Louis-CFM`)**.
> - Coucou's **source code** is licensed under the **MIT License** (`Copyright (c) 2026 Louis Raillé`).
> - Per Coucou's [`LICENSE-ASSETS.md`](https://github.com/Louis-CFM/coucou/blob/main/LICENSE-ASSETS.md), the names **"Coucou"** and **"Mochi"**, the Mochi character/animations, app icons, and sounds remain **All Rights Reserved** to Louis Raillé and **may not be redistributed** as binaries or forks on GitHub Releases without written permission.
> - However, `LICENSE-ASSETS.md` explicitly allows you to **"Build and run Coucou from this repository, for yourself, as it is."**
>
> Accordingly, `gp-pc-boost` ships **zero Coucou binaries, assets, or signing keys**. Instead, this guide documents the exact IPC protocol so **you (or any AI coding assistant)** can cleanly add `gp-taskbar` integration to your own local clone of `Louis-CFM/coucou` and sign it with a freshly generated local certificate on your PC.

---

## Quick Copy-Paste Prompt for AI Coding Assistants

Clone `https://github.com/Louis-CFM/coucou` locally, open it with your AI coding assistant, and paste:

```text
Apply the gp-taskbar Windows 12 integration spec from docs/COUCOU_INTEGRATION.md
in https://github.com/krzky/gp-pc-boost to this local Coucou Windows codebase:
1. Add gp_taskbar_host detection + WM_APP_COUCOU_RECT (WM_APP + 16) rect reporting in windows/src-tauri/src/island.rs.
2. Handle taskbar_cmd JSON messages (dock_sync, dock_expand, dock_toggle, dock_show, dock_hide, dock_detach) in windows/src-tauri/src/pipe.rs.
3. Keep the floating 8px all-4-corners-rounded pill style across all 3 gp-taskbar layouts (Win12Split fused own_wake=false; UnifiedTop bottom-center own_wake=true; UnifiedBottom top-center own_wake=true).
4. Add the maximized-desktop-window guard in windows/src-tauri/src/gaming.rs so hiding Explorer's Shell_TrayWnd does not falsely trigger QUNS_BUSY gaming mode on normal maximized apps.
Do NOT commit any .pfx, .cer, or signing passwords.
```

---

## 1. Exact IPC Specification (`gp-taskbar` ↔ Coucou)

### A. Detecting `gp-taskbar` (`windows/src-tauri/src/island.rs`)
Find `gp-taskbar`'s hidden message host window by class name `"gp_taskbar_host"`:

```rust
pub fn gp_taskbar_active() -> bool {
    !gp_taskbar_host_hwnd().0.is_null()
}

fn gp_taskbar_host_hwnd() -> HWND {
    const CLS: &[u16] = &[
        b'g' as u16, b'p' as u16, b'_' as u16, b't' as u16, b'a' as u16, b's' as u16,
        b'k' as u16, b'b' as u16, b'a' as u16, b'r' as u16, b'_' as u16, b'h' as u16,
        b'o' as u16, b's' as u16, b't' as u16, 0,
    ];
    unsafe { FindWindowW(PCWSTR(CLS.as_ptr()), PCWSTR::null()).unwrap_or(HWND(std::ptr::null_mut())) }
}
```

### B. Streaming Live Bounds to `gp-taskbar` (`WM_APP + 16`)
Whenever Coucou's island geometry or collapsed state changes, post `WM_APP_COUCOU_RECT = 0x8000 + 16` (`WM_APP + 16`) to `gp_taskbar_host`:

| Field | Packing | Meaning |
|---|---|---|
| `state` | `wp >> 32` (`u8`) | `0` = hidden/collapsed (`gp-taskbar` restores `[Search \| Calendar \| Mochi]`)<br>`1` = live horizontal pill (`h <= 68` logical px — `gp-taskbar` fuses `[Search \| <Live Coucou> \| Calendar]` into one continuous rounded capsule behind Coucou)<br>`2` = full interactive panel (`h > 68` logical px — `gp-taskbar` steps `TopCenter` aside) |
| `phys_w` | `wp & 0xFFFF` | Physical pixel width |
| `phys_h` | `(wp >> 16) & 0xFFFF` | Physical pixel height |
| `phys_left` | `(lp as u64 & 0xFFFF_FFFF) as u32 as i32` | Physical screen X left |
| `phys_right` | `((lp as u64 >> 32) & 0xFFFF_FFFF) as u32 as i32` | Physical screen X right |

Deduplicate consecutive sends when `state` is unchanged and both `phys_left` and `phys_right` moved `< 2px`.

### C. Receiving Dock Commands over the Named Pipe (`windows/src-tauri/src/pipe.rs`)
`gp-taskbar` sends newline-delimited JSON objects containing `"taskbar_cmd"` over Coucou's per-user named pipe:

- `{"taskbar_cmd":"dock_sync","edge":"bottom"|"top","margin":8,"own_wake":false|true}`
  - Sets docked mode (`1` = bottom-center floating 8px above monitor bottom; `2` = top-center floating 8px below monitor top).
  - Emits `"taskbar-dock"` to the webview with `{ docked: true, edge, action: "sync", ownWake }`.
  - When `own_wake == false` (`Win12Split`), `gp-taskbar` owns the edge hover strip and wakes the fused bar together; when `own_wake == true` (`UnifiedTop` / `UnifiedBottom`), Coucou sits on the free opposite edge and wakes itself on hover while keeping the same universal floating 8px all-4-corners-rounded pill shape.
- `{"taskbar_cmd":"dock_expand","edge":...,"margin":8,"own_wake":...}` → opens/expands the docked pill.
- `{"taskbar_cmd":"dock_toggle","edge":...,"margin":8,"own_wake":...}` → toggles the docked pill.
- `{"taskbar_cmd":"dock_hide"}` → emits `"taskbar-dock-hide"` so Coucou tucks away cleanly (e.g. when `gp-taskbar` Search opens or fullscreen Gaming Mode engages).
- `{"taskbar_cmd":"dock_detach"}` → resets `dock_mode = 0` and restores standalone island behavior when `gp-taskbar` exits.

### D. Fullscreen Gaming Mode Guard (`windows/src-tauri/src/gaming.rs`)
Because `gp-taskbar` hides Explorer's `Shell_TrayWnd`, Windows' `SHQueryUserNotificationState()` can return `QUNS_BUSY` for ordinary maximized desktop apps (browsers, IDEs). When `gp_taskbar_active()` is `true` and `state == QUNS_BUSY`, ignore `QUNS_BUSY` if the foreground window is maximized (`IsZoomed(fg)`) or has `WS_CAPTION`, or does not cover `mi.rcMonitor`. Keep `QUNS_RUNNING_D3D_FULL_SCREEN` and `QUNS_PRESENTATION_MODE` always active.

---

## 2. Local Self-Signed Certificate & MSIX Install (Zero Shared Keys)

Never commit or share `.pfx` private keys or passwords. Instead, generate a **fresh, local per-PC self-signed certificate** automatically when you install your locally built `.msix`:

```powershell
# 1. Build your local Coucou Windows MSIX package inside your local clone, then run:
powershell -ExecutionPolicy Bypass -File .\scripts\setup-coucou-self-signed.ps1 `
    -MsixPath "C:\path\to\your\built\Coucou.msix"
```

What [`scripts/setup-coucou-self-signed.ps1`](../scripts/setup-coucou-self-signed.ps1) does:
1. Reads the `Publisher` identity directly from your local `.msix`'s `AppxManifest.xml` (or accepts `-Publisher "CN=..."`).
2. Generates (or reuses on your machine only) a local `CodeSigningCert` in `Cert:\CurrentUser\My`.
3. Trusts the public `.cer` locally (`Cert:\LocalMachine\TrustedPeople`) so Windows allows local MSIX sideloading.
4. Signs the `.msix` using Windows SDK `signtool.exe` with an ephemeral random in-memory password and **deletes any temporary `.pfx` immediately after signing**.
5. Installs the signed package via `Add-AppxPackage -ForceApplicationShutdown`.
