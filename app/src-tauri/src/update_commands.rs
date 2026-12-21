//! Whether this install can replace itself (spec 008).
use std::ffi::OsStr;

/// The Windows installers and the AppImage can; a package the system installed (deb, rpm, Arch)
/// belongs to its package manager.
fn replaces_itself(os: &str, appimage: Option<&OsStr>) -> bool {
    os == "windows" || (os == "linux" && appimage.is_some_and(|path| !path.is_empty()))
}

#[tauri::command]
pub fn can_self_update() -> bool {
    replaces_itself(
        std::env::consts::OS,
        std::env::var_os("APPIMAGE").as_deref(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_windows_and_the_appimage_replace_themselves() {
        let appimage = Some(OsStr::new("/home/leo/MamuteSQL.AppImage"));
        assert!(replaces_itself("windows", None));
        assert!(replaces_itself("linux", appimage));
        assert!(!replaces_itself("linux", None));
        assert!(!replaces_itself("linux", Some(OsStr::new(""))));
        assert!(!replaces_itself("macos", appimage));
    }
}
