use std::path::{Path, PathBuf};

// Historical profile resolution fixtures for compatibility tests.
fn config_dir_from(given: Option<&Path>, exe_dir: Option<&Path>, var: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    match given {
        Some(dir) if dir.to_str().is_some_and(|d| d.trim().is_empty()) => None,
        Some(dir) => Some(dir.to_path_buf()),
        None => match exe_dir.filter(|d| d.join("portable.txt").is_file()) {
            Some(exe) => Some(exe.join("CADCraftData")),
            None => cadcraft_engine::settings_dir::platform(var),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    /// The CLI looks for the connection where the app publishes it: `--config-dir` (or its
    /// variable), a portable copy's folder beside it, or the platform's.
    #[test]
    fn the_settings_folder_is_the_apps() {
        let exe = std::env::temp_dir().join(format!("cadcraft-cli-portable-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&exe);
        std::fs::create_dir_all(&exe).unwrap();
        let none = |_: &str| None::<OsString>;
        let given = Path::new("/private/cc");
        assert_eq!(config_dir_from(Some(given), Some(&exe), none), Some(given.to_path_buf()));
        assert_eq!(config_dir_from(Some(Path::new(" ")), Some(&exe), none), None);
        assert_eq!(config_dir_from(None, Some(&exe), none), cadcraft_engine::settings_dir::platform(none));
        std::fs::write(exe.join("portable.txt"), b"").unwrap();
        assert_eq!(config_dir_from(None, Some(&exe), none), Some(exe.join("CADCraftData")));
        assert_eq!(config_dir_from(Some(given), Some(&exe), none), Some(given.to_path_buf()), "the folder given wins");
        std::fs::remove_dir_all(exe).unwrap();
    }
}
