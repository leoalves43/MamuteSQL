//! Where MamuteSQL keeps its files. Environment access is injected so it is testable.
use std::path::PathBuf;

const APP_DIR: &str = "mamutesql";
const BOOK_FILE: &str = "connections.toml";

/// `$XDG_CONFIG_HOME/mamutesql/connections.toml`, else `$HOME/.config/...`, else `%APPDATA%\...`.
///
/// ```
/// use mamutesql_store::paths::book_path_from;
/// let path = book_path_from(|key| (key == "HOME").then(|| "/home/leo".to_string()));
/// // Compared as paths, not text: Windows joins with `\`.
/// let expected = std::path::Path::new("/home/leo/.config/mamutesql/connections.toml");
/// assert_eq!(path.unwrap(), expected);
/// ```
pub fn book_path_from(env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let base = non_empty(&env, "XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| non_empty(&env, "HOME").map(|home| PathBuf::from(home).join(".config")))
        .or_else(|| non_empty(&env, "APPDATA").map(PathBuf::from))?;
    Some(base.join(APP_DIR).join(BOOK_FILE))
}

pub fn default_book_path() -> Option<PathBuf> {
    book_path_from(|key| std::env::var(key).ok())
}

fn non_empty(env: &impl Fn(&str) -> Option<String>, key: &str) -> Option<String> {
    env(key).filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env_of(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |key| {
            pairs
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v.to_string())
        }
    }

    #[test]
    fn xdg_wins_over_home() {
        let path = book_path_from(env_of(&[("XDG_CONFIG_HOME", "/x"), ("HOME", "/h")]));
        assert_eq!(path, Some(PathBuf::from("/x/mamutesql/connections.toml")));
    }

    #[test]
    fn empty_xdg_falls_back_to_home() {
        let path = book_path_from(env_of(&[("XDG_CONFIG_HOME", ""), ("HOME", "/h")]));
        assert_eq!(
            path,
            Some(PathBuf::from("/h/.config/mamutesql/connections.toml"))
        );
    }

    #[test]
    fn no_env_gives_none() {
        assert_eq!(book_path_from(env_of(&[])), None);
    }
}
