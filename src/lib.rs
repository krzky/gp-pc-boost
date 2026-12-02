pub mod audit;
pub mod backup;
pub mod bench;
pub mod bloat;
pub mod disk;
pub mod gui;
pub mod journal;
pub mod mem;
pub mod power;
pub mod profile;
pub mod replace;
pub mod report;
pub mod startup;
#[allow(unsafe_op_in_unsafe_fn)]
pub mod taskbar;
pub mod tools;
pub mod tune;

pub const PROJECT_LICENSE: &str = include_str!("../LICENSE");
pub const THIRD_PARTY_LICENSES: &str = include_str!("../THIRD_PARTY_LICENSES.md");

/// Writes the embedded project license and complete verbatim third-party MIT / Apache-2.0 notices
/// to a UTF-8 file in `%TEMP%` and opens it in Notepad (works even for standalone `.exe` downloads).
pub fn open_embedded_licenses_viewer() -> std::io::Result<std::path::PathBuf> {
    let path = std::env::temp_dir().join("gp-pc-boost-LICENSES.txt");
    let combined = format!(
        "{}\r\n\r\n================================================================================\r\n\r\n{}",
        PROJECT_LICENSE.replace("\r\n", "\n").replace('\n', "\r\n"),
        THIRD_PARTY_LICENSES.replace("\r\n", "\n").replace('\n', "\r\n"),
    );
    std::fs::write(&path, combined)?;
    let _ = std::process::Command::new("notepad.exe").arg(&path).spawn();
    Ok(path)
}

#[cfg(test)]
mod license_tests {
    use super::*;

    #[test]
    fn embedded_notices_contain_project_and_all_upstream_mit_texts() {
        assert!(PROJECT_LICENSE.contains("ALL RIGHTS RESERVED"));
        assert!(PROJECT_LICENSE.contains("Copyright (c) 2026 krzky"));
        for required in [
            "Copyright (c) 2026 Lemxy",
            "Copyright (c) 2026 Erkam Yaman",
            "Copyright (c) 2026 Louis Raillé",
            "Copyright (c) Microsoft Corporation.",
            "Permission is hereby granted, free of charge",
            "Apache License 2.0",
        ] {
            assert!(
                THIRD_PARTY_LICENSES.contains(required),
                "missing required upstream notice: {required}"
            );
        }
    }
}
