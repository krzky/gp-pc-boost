//! Live Windows 10/11 Virtual Desktops reader & switcher (HKCU registry + native hotkeys, zero extra crates).

use crate::taskbar::windows::send_chord;
use std::{
    collections::HashMap,
    ptr::null_mut,
    thread,
    time::Duration,
};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegGetValueW,
};

const VD_ROOT: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DesktopInfo {
    pub index: usize,
    pub guid: String,
    pub name: String,
    pub active: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct VirtualDesktopState {
    pub desktops: Vec<DesktopInfo>,
    pub current_index: usize,
}

impl Default for VirtualDesktopState {
    fn default() -> Self {
        Self {
            desktops: vec![DesktopInfo {
                index: 0,
                guid: String::new(),
                name: "Desktop 1".into(),
                active: true,
            }],
            current_index: 0,
        }
    }
}

impl VirtualDesktopState {
    pub fn count(&self) -> usize {
        self.desktops.len().max(1)
    }

    pub fn active_name(&self) -> &str {
        self.desktops
            .get(self.current_index)
            .map(|d| d.name.as_str())
            .unwrap_or("Desktop 1")
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Formats a 16-byte Windows little-endian GUID as `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}`.
pub fn format_guid_le(b: &[u8]) -> Option<String> {
    if b.len() < 16 {
        return None;
    }
    let d1 = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let d2 = u16::from_le_bytes([b[4], b[5]]);
    let d3 = u16::from_le_bytes([b[6], b[7]]);
    Some(format!(
        "{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
        d1, d2, d3, b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
    ))
}

/// Pure parser for Windows `VirtualDesktopIDs` + `CurrentVirtualDesktop` + optional custom names.
pub fn parse_virtual_desktops(
    ids_bytes: &[u8],
    cur_bytes: &[u8],
    custom_names: &HashMap<String, String>,
) -> VirtualDesktopState {
    let cur_guid = format_guid_le(cur_bytes);
    let mut desktops = Vec::new();
    let mut current_index = 0usize;

    for (idx, chunk) in ids_bytes.chunks_exact(16).enumerate() {
        let Some(guid) = format_guid_le(chunk) else { continue };
        let active = cur_guid.as_deref() == Some(guid.as_str());
        if active {
            current_index = idx;
        }
        let name = custom_names
            .get(&guid)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("Desktop {}", idx + 1));
        desktops.push(DesktopInfo { index: idx, guid, name, active });
    }

    if desktops.is_empty() {
        return VirtualDesktopState::default();
    }
    if !desktops.iter().any(|d| d.active) {
        desktops[0].active = true;
        current_index = 0;
    }
    VirtualDesktopState { desktops, current_index }
}

unsafe fn read_hkcu_binary(subkey: &str, value: &str) -> Option<Vec<u8>> {
    let wk = wide(subkey);
    let wv = wide(value);
    let mut size: u32 = 0;
    let st = RegGetValueW(
        HKEY_CURRENT_USER as HKEY,
        wk.as_ptr(),
        wv.as_ptr(),
        RRF_RT_REG_BINARY,
        null_mut(),
        null_mut(),
        &mut size,
    );
    if st != 0 || size == 0 || size > 16384 {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    let st2 = RegGetValueW(
        HKEY_CURRENT_USER as HKEY,
        wk.as_ptr(),
        wv.as_ptr(),
        RRF_RT_REG_BINARY,
        null_mut(),
        buf.as_mut_ptr() as *mut _,
        &mut size,
    );
    if st2 == 0 {
        buf.truncate(size as usize);
        Some(buf)
    } else {
        None
    }
}

unsafe fn read_hkcu_string(subkey: &str, value: &str) -> Option<String> {
    let wk = wide(subkey);
    let wv = wide(value);
    let mut size: u32 = 0;
    let st = RegGetValueW(
        HKEY_CURRENT_USER as HKEY,
        wk.as_ptr(),
        wv.as_ptr(),
        RRF_RT_REG_SZ,
        null_mut(),
        null_mut(),
        &mut size,
    );
    if st != 0 || size < 2 || size > 4096 {
        return None;
    }
    let mut buf = vec![0u16; (size as usize).div_ceil(2)];
    let st2 = RegGetValueW(
        HKEY_CURRENT_USER as HKEY,
        wk.as_ptr(),
        wv.as_ptr(),
        RRF_RT_REG_SZ,
        null_mut(),
        buf.as_mut_ptr() as *mut _,
        &mut size,
    );
    if st2 != 0 {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]))
}

/// Reads the live list of Windows Virtual Desktops from HKCU (< 40 us).
pub fn read_virtual_desktops() -> VirtualDesktopState {
    unsafe {
        let Some(ids) = read_hkcu_binary(VD_ROOT, "VirtualDesktopIDs") else {
            return VirtualDesktopState::default();
        };
        let cur = read_hkcu_binary(VD_ROOT, "CurrentVirtualDesktop").unwrap_or_default();
        let mut names = HashMap::new();
        for chunk in ids.chunks_exact(16) {
            if let Some(guid) = format_guid_le(chunk) {
                let sub = format!(r"{VD_ROOT}\Desktops\{guid}");
                if let Some(n) = read_hkcu_string(&sub, "Name")
                    && !n.trim().is_empty()
                {
                    names.insert(guid, n);
                }
            }
        }
        parse_virtual_desktops(&ids, &cur, &names)
    }
}

/// Switches Virtual Desktops relatively (`+1` = right, `-1` = left) using Windows' native `Win+Ctrl+Arrow` shortcut.
pub unsafe fn switch_desktop_relative(delta: i32) {
    if delta == 0 {
        return;
    }
    let arrow = if delta > 0 { 0x27u16 } else { 0x25u16 }; // VK_RIGHT / VK_LEFT
    let steps = delta.unsigned_abs().min(16);
    for step in 0..steps {
        send_chord(&[0x5B, 0x11, arrow]); // Win + Ctrl + Left/Right
        if step + 1 < steps {
            thread::sleep(Duration::from_millis(35));
        }
    }
}

/// Creates a new Windows Virtual Desktop (`Win+Ctrl+D`).
pub unsafe fn create_new_desktop() {
    send_chord(&[0x5B, 0x11, b'D' as u16]);
}

/// Closes the Virtual Desktop at `target_idx` (switching to it first if needed, then `Win+Ctrl+F4`).
pub unsafe fn close_desktop_at(current_idx: usize, target_idx: usize) {
    let delta = target_idx as i32 - current_idx as i32;
    if delta != 0 {
        switch_desktop_relative(delta);
        thread::sleep(Duration::from_millis(75));
    }
    send_chord(&[0x5B, 0x11, 0x73]); // Win + Ctrl + F4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multi_desktop_guids_and_custom_names() {
        let g1: [u8; 16] = [
            0x1A, 0xB2, 0xBD, 0x53, 0xAD, 0xE8, 0xE9, 0x41, 0xAB, 0x4F, 0xE3, 0xB7, 0x72, 0x59, 0x38, 0xD0,
        ];
        let g2: [u8; 16] = [
            0x38, 0xE2, 0x18, 0x63, 0x3C, 0xDB, 0xD6, 0x40, 0x96, 0x16, 0xC4, 0xEB, 0x39, 0x12, 0x3F, 0x85,
        ];
        let mut ids = Vec::new();
        ids.extend_from_slice(&g1);
        ids.extend_from_slice(&g2);

        let mut names = HashMap::new();
        names.insert(format_guid_le(&g2).unwrap(), "Gaming".into());

        let st = parse_virtual_desktops(&ids, &g2, &names);
        assert_eq!(st.count(), 2);
        assert_eq!(st.current_index, 1);
        assert_eq!(st.desktops[0].name, "Desktop 1");
        assert!(!st.desktops[0].active);
        assert_eq!(st.desktops[1].name, "Gaming");
        assert!(st.desktops[1].active);
        assert_eq!(st.active_name(), "Gaming");
        assert_eq!(st.desktops[0].guid, "{53BDB21A-E8AD-41E9-AB4F-E3B7725938D0}");
    }

    #[test]
    fn empty_registry_falls_back_to_single_desktop() {
        let st = parse_virtual_desktops(&[], &[], &HashMap::new());
        assert_eq!(st.count(), 1);
        assert_eq!(st.current_index, 0);
        assert_eq!(st.active_name(), "Desktop 1");
    }
}
