//! Writes the settings bundle the UI built. The path comes from the native save dialog; the
//! content is checked so this command cannot be used to drop arbitrary text anywhere.
use std::path::Path;

/// Marker the UI puts in every bundle (see settingsBundle.ts).
const APP_MARKER: &str = "mamutesql";

pub fn validate_bundle(path: &str, content: &str) -> Result<(), String> {
    if !Path::new(path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
    {
        return Err(format!("settings file {path:?} must end in .json"));
    }
    let value: serde_json::Value = serde_json::from_str(content)
        .map_err(|error| format!("settings content is not valid JSON: {error}"))?;
    match value.get("app").and_then(|app| app.as_str()) {
        Some(APP_MARKER) => Ok(()),
        other => Err(format!(
            "settings bundle has app {other:?}; expected \"{APP_MARKER}\""
        )),
    }
}

#[tauri::command]
pub fn write_settings_file(path: String, content: String) -> Result<(), String> {
    validate_bundle(&path, &content)?;
    std::fs::write(&path, content).map_err(|error| format!("cannot write {path:?}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_marked_bundle_at_a_json_path() {
        assert!(validate_bundle("/x/s.json", r#"{"app":"mamutesql","version":1}"#).is_ok());
    }

    #[test]
    fn refuses_other_extensions_foreign_json_and_garbage_naming_the_value() {
        assert!(validate_bundle("/x/s.sh", r#"{"app":"mamutesql"}"#)
            .unwrap_err()
            .contains("s.sh"));
        assert!(validate_bundle("/x/s.json", r#"{"app":"other"}"#)
            .unwrap_err()
            .contains("other"));
        assert!(validate_bundle("/x/s.json", "not json")
            .unwrap_err()
            .contains("not valid JSON"));
    }

    #[test]
    fn writes_the_file_when_valid() {
        let dir = std::env::temp_dir().join(format!("mamutesql-settings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("out.json").to_string_lossy().into_owned();
        write_settings_file(path.clone(), r#"{"app":"mamutesql"}"#.into()).unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            r#"{"app":"mamutesql"}"#
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
}
