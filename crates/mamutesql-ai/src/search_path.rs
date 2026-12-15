//! Where to look for agent CLIs. A desktop-launched app inherits the session PATH
//! (`/usr/local/bin:/usr/bin:/bin`), which lacks the per-user install dirs that `claude`,
//! `codex`, `node` and friends live in, so we append the usual ones.
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// Per-user install locations relative to $HOME, in the order they are tried.
const HOME_DIRS: [&str; 6] = [
    ".local/bin",
    ".claude/local",
    ".npm-global/bin",
    ".bun/bin",
    ".volta/bin",
    ".cargo/bin",
];
const SYSTEM_DIRS: [&str; 2] = ["/usr/local/bin", "/opt/homebrew/bin"];

/// `current` PATH entries first (the user's own choices win), then the usual user and system
/// dirs that are missing from it, plus every installed nvm node `bin`. No duplicates.
///
/// ```
/// use mamutesql_ai::extended_path;
/// let path = extended_path(Some(std::path::Path::new("/home/ana")), Some("/usr/bin".as_ref()));
/// assert!(path.to_string_lossy().starts_with("/usr/bin:"));
/// assert!(path.to_string_lossy().contains("/home/ana/.local/bin"));
/// ```
pub fn extended_path(home: Option<&Path>, current: Option<&OsStr>) -> OsString {
    let mut dirs: Vec<PathBuf> = current
        .map(|p| std::env::split_paths(p).collect())
        .unwrap_or_default();
    let extras = home.map(user_dirs).unwrap_or_default();
    let system = SYSTEM_DIRS.iter().map(PathBuf::from);
    for dir in extras.into_iter().chain(system) {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    std::env::join_paths(dirs).unwrap_or_else(|_| current.unwrap_or_default().to_os_string())
}

fn user_dirs(home: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = HOME_DIRS.iter().map(|rel| home.join(rel)).collect();
    dirs.extend(nvm_bins(&home.join(".nvm/versions/node")));
    dirs
}

/// `<nvm>/<version>/bin` for each installed version, newest name last so the sort is stable.
fn nvm_bins(versions: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(versions) else {
        return Vec::new();
    };
    let mut bins: Vec<PathBuf> = entries.flatten().map(|e| e.path().join("bin")).collect();
    bins.sort();
    bins
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dirs(path: &OsStr) -> Vec<String> {
        std::env::split_paths(path)
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn keeps_the_current_order_and_appends_the_missing_user_dirs() {
        let path = extended_path(Some(Path::new("/h")), Some("/usr/bin:/bin".as_ref()));
        let listed = dirs(&path);
        assert_eq!(&listed[..2], ["/usr/bin", "/bin"]);
        assert!(listed.contains(&"/h/.local/bin".to_string()));
        assert!(listed.contains(&"/usr/local/bin".to_string()));
    }

    #[test]
    fn never_lists_a_directory_twice() {
        let path = extended_path(
            Some(Path::new("/h")),
            Some("/h/.local/bin:/usr/local/bin".as_ref()),
        );
        let listed = dirs(&path);
        let count = |d: &str| listed.iter().filter(|x| x.as_str() == d).count();
        assert_eq!((count("/h/.local/bin"), count("/usr/local/bin")), (1, 1));
    }

    #[test]
    fn works_without_a_home_or_a_path() {
        let listed = dirs(&extended_path(None, None));
        assert_eq!(listed, ["/usr/local/bin", "/opt/homebrew/bin"]);
    }

    #[test]
    fn includes_each_installed_nvm_node_bin() {
        let home = std::env::temp_dir().join(format!("mamutesql-nvm-{}", std::process::id()));
        std::fs::create_dir_all(home.join(".nvm/versions/node/v20.1.0/bin")).unwrap();
        let listed = dirs(&extended_path(Some(&home), None));
        let wanted = home
            .join(".nvm/versions/node/v20.1.0/bin")
            .to_string_lossy()
            .into_owned();
        assert!(listed.contains(&wanted), "{listed:?}");
        std::fs::remove_dir_all(home).unwrap();
    }
}
