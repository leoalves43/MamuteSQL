//! Connection registry use-cases: book file + password store. No Tauri types, so it is unit-testable.
use mamutesql_core::book::ConnectionBook;
use mamutesql_core::connection::{Environment, ServerEntry, SshTunnelConfig, SslMode};
use mamutesql_core::driver::{ConnectionParams, ResultSet};
use mamutesql_core::params::{find_params, substitute, unique_names, ParamPrefix, ParamValue};
use mamutesql_core::result_filter::{filterable, filtered_sql, ResultFilter};
use mamutesql_core::secrets::SecretStore;
use mamutesql_export::{render, Format};
use mamutesql_store::book_file::{load_book, save_book};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

/// Database used for the first connection when the user has not picked one yet.
const MAINTENANCE_DATABASE: &str = "postgres";

#[derive(Debug, Deserialize)]
pub struct ProbeRequest {
    pub server_id: Option<String>,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub ssl_mode: SslMode,
    pub password: Option<String>,
    pub database: Option<String>,
    #[serde(default)]
    pub ssh: Option<SshTunnelConfig>,
}

#[derive(Debug, Serialize)]
pub struct ProbeResult {
    pub version: String,
    pub databases: Vec<String>,
}

/// Rows kept per result set; the grid is for browsing, export is for everything.
pub const MAX_ROWS: usize = 50_000;

#[derive(Debug, Serialize)]
pub struct QueryOutcome {
    pub sets: Vec<ResultSet>,
    pub elapsed_ms: u64,
    /// Why this result cannot be filtered (spec 003, AC27); `None` when it can.
    pub filter_refusal: Option<String>,
}

pub fn filter_refusal(ready_sql: &str) -> Option<String> {
    filterable(ready_sql).err().map(|error| error.to_string())
}

/// [`prepare_sql`], then the result filter: parameters never apply to the filter's own text.
pub fn prepare_filtered_sql(
    sql: &str,
    prefix: &str,
    values: &HashMap<String, ParamValue>,
    filter: Option<&ResultFilter>,
) -> Result<String, String> {
    let ready_sql = prepare_sql(sql, prefix, values)?;
    match filter {
        Some(filter) => filtered_sql(&ready_sql, filter).map_err(|error| error.to_string()),
        None => Ok(ready_sql),
    }
}

/// Parameter names the user must fill in, first-seen order, without duplicates.
pub fn parameter_names(sql: &str, prefix: &str) -> Result<Vec<String>, String> {
    let prefix = parse_prefix(prefix)?;
    let found = find_params(sql, prefix);
    Ok(unique_names(&found)
        .into_iter()
        .map(str::to_string)
        .collect())
}

/// The SQL that will really run: parameters replaced by the user's values.
pub fn prepare_sql(
    sql: &str,
    prefix: &str,
    values: &HashMap<String, ParamValue>,
) -> Result<String, String> {
    substitute(sql, parse_prefix(prefix)?, values).map_err(|error| error.to_string())
}

fn parse_prefix(prefix: &str) -> Result<ParamPrefix, String> {
    let mut chars = prefix.chars();
    match (chars.next(), chars.next()) {
        (Some(single), None) => ParamPrefix::new(single).map_err(|error| error.to_string()),
        _ => Err(format!(
            "parameter prefix {prefix:?} must be exactly one character"
        )),
    }
}

#[derive(Debug, Serialize)]
pub struct ExportSummary {
    pub rows: usize,
    pub path: String,
}

/// Exports the first result set that has columns (a SELECT) to `path`.
pub fn export_first_result(
    sets: &[ResultSet],
    format: &Format,
    path: &str,
) -> Result<ExportSummary, String> {
    let set = sets
        .iter()
        .find(|set| !set.columns.is_empty())
        .ok_or("the statement returned no rows to export; run a SELECT")?;
    let bytes = render(set, format).map_err(|error| error.to_string())?;
    std::fs::write(path, bytes).map_err(|error| format!("cannot write {path:?}: {error}"))?;
    Ok(ExportSummary {
        rows: set.rows.len(),
        path: path.to_string(),
    })
}

pub struct ConnectionService {
    path: PathBuf,
    book: Mutex<ConnectionBook>,
    secrets: Arc<dyn SecretStore + Send + Sync>,
}

impl ConnectionService {
    pub fn open(
        path: PathBuf,
        secrets: Arc<dyn SecretStore + Send + Sync>,
    ) -> Result<Self, String> {
        let book = load_book(&path).map_err(|error| error.to_string())?;
        Ok(Self {
            path,
            book: Mutex::new(book),
            secrets,
        })
    }

    pub fn list(&self) -> Vec<ServerEntry> {
        self.book().servers().to_vec()
    }

    /// Stores the server; a non-empty `password` replaces the saved one, `None` keeps it.
    pub fn save(&self, server: ServerEntry, password: Option<String>) -> Result<(), String> {
        if let Some(secret) = password.filter(|secret| !secret.is_empty()) {
            self.secrets
                .save(&server.id, &secret)
                .map_err(|error| error.to_string())?;
        }
        let mut book = self.book();
        book.upsert(server);
        save_book(&self.path, &book).map_err(|error| error.to_string())
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        let mut book = self.book();
        book.remove(id);
        save_book(&self.path, &book).map_err(|error| error.to_string())?;
        self.secrets.remove(id).map_err(|error| error.to_string())
    }

    /// Password precedence: typed in the form, else the one saved for `server_id`.
    pub fn params_for(&self, request: &ProbeRequest) -> Result<ConnectionParams, String> {
        let password = match (&request.password, &request.server_id) {
            (Some(typed), _) if !typed.is_empty() => typed.clone(),
            (_, Some(id)) => self.saved_password(id)?,
            _ => {
                return Err(format!(
                    "no password for {}@{}: type one or save the server first",
                    request.user, request.host
                ))
            }
        };
        Ok(ConnectionParams {
            host: request.host.clone(),
            port: request.port,
            database: request
                .database
                .clone()
                .unwrap_or_else(|| MAINTENANCE_DATABASE.to_string()),
            user: request.user.clone(),
            password,
            ssl_mode: request.ssl_mode,
        })
    }

    /// Parameters to open a session on one of the server's registered databases.
    pub fn params_for_server(
        &self,
        server_id: &str,
        database: &str,
    ) -> Result<ConnectionParams, String> {
        let server = self.book().get(server_id).cloned().ok_or_else(|| {
            format!("unknown server {server_id:?}; expected an id from the saved servers")
        })?;
        Ok(ConnectionParams {
            host: server.host,
            port: server.port,
            database: database.to_string(),
            user: server.user,
            password: self.saved_password(server_id)?,
            ssl_mode: server.ssl_mode,
        })
    }

    /// The SSH jump host registered for `server_id`, if any.
    pub fn ssh_for_server(&self, server_id: &str) -> Option<SshTunnelConfig> {
        self.book()
            .get(server_id)
            .and_then(|server| server.ssh.clone())
    }

    pub fn is_production(&self, server_id: &str) -> bool {
        self.book()
            .get(server_id)
            .is_some_and(|server| server.environment == Environment::Prod)
    }

    pub fn is_read_only(&self, server_id: &str) -> bool {
        self.book()
            .get(server_id)
            .is_some_and(|server| server.read_only)
    }

    fn saved_password(&self, id: &str) -> Result<String, String> {
        match self.secrets.load(id).map_err(|error| error.to_string())? {
            Some(password) => Ok(password),
            None => Err(format!(
                "no saved password for server {id:?}; type the password"
            )),
        }
    }

    fn book(&self) -> MutexGuard<'_, ConnectionBook> {
        self.book
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mamutesql_core::secrets::InMemorySecretStore;

    fn service(dir: &tempfile::TempDir) -> (ConnectionService, Arc<InMemorySecretStore>) {
        let secrets = Arc::new(InMemorySecretStore::default());
        let service = ConnectionService::open(dir.path().join("c.toml"), secrets.clone()).unwrap();
        (service, secrets)
    }

    fn entry(id: &str) -> ServerEntry {
        ServerEntry::new(id, "10.0.0.1", 5432, "leo").unwrap()
    }

    fn request(server_id: Option<&str>, password: Option<&str>) -> ProbeRequest {
        ProbeRequest {
            server_id: server_id.map(str::to_string),
            host: "h".into(),
            port: 5432,
            user: "u".into(),
            ssl_mode: SslMode::Prefer,
            password: password.map(str::to_string),
            database: None,
            ssh: None,
        }
    }

    #[test]
    fn save_persists_to_disk_and_password_goes_to_the_secret_store() {
        let dir = tempfile::tempdir().unwrap();
        let (service, secrets) = service(&dir);
        service.save(entry("a"), Some("pw".into())).unwrap();
        assert_eq!(secrets.load("a").unwrap().as_deref(), Some("pw"));
        let reopened = ConnectionService::open(dir.path().join("c.toml"), secrets).unwrap();
        assert_eq!(reopened.list().len(), 1);
        assert!(!std::fs::read_to_string(dir.path().join("c.toml"))
            .unwrap()
            .contains("pw"));
    }

    #[test]
    fn editing_without_a_password_keeps_the_saved_one() {
        let dir = tempfile::tempdir().unwrap();
        let (service, secrets) = service(&dir);
        service.save(entry("a"), Some("pw".into())).unwrap();
        service.save(entry("a"), None).unwrap();
        service.save(entry("a"), Some(String::new())).unwrap();
        assert_eq!(secrets.load("a").unwrap().as_deref(), Some("pw"));
        assert_eq!(service.list().len(), 1);
    }

    #[test]
    fn delete_removes_entry_and_password() {
        let dir = tempfile::tempdir().unwrap();
        let (service, secrets) = service(&dir);
        service.save(entry("a"), Some("pw".into())).unwrap();
        service.delete("a").unwrap();
        assert!(service.list().is_empty() && secrets.load("a").unwrap().is_none());
    }

    #[test]
    fn typed_password_wins_then_saved_then_error_naming_the_target() {
        let dir = tempfile::tempdir().unwrap();
        let (service, _) = service(&dir);
        service.save(entry("a"), Some("saved".into())).unwrap();
        assert_eq!(
            service
                .params_for(&request(Some("a"), Some("typed")))
                .unwrap()
                .password,
            "typed"
        );
        assert_eq!(
            service
                .params_for(&request(Some("a"), None))
                .unwrap()
                .password,
            "saved"
        );
        let message = service.params_for(&request(None, None)).unwrap_err();
        assert!(message.contains("u@h"));
        assert!(service
            .params_for(&request(Some("zzz"), None))
            .unwrap_err()
            .contains("zzz"));
    }

    #[test]
    fn database_defaults_to_the_maintenance_database() {
        let dir = tempfile::tempdir().unwrap();
        let (service, _) = service(&dir);
        assert_eq!(
            service
                .params_for(&request(None, Some("p")))
                .unwrap()
                .database,
            "postgres"
        );
    }

    #[test]
    fn ssh_for_server_returns_the_registered_jump_host() {
        let dir = tempfile::tempdir().unwrap();
        let (service, _) = service(&dir);
        let mut with_jump = entry("a");
        with_jump.ssh = Some(SshTunnelConfig::new("jump", 22, "leo", None).unwrap());
        service.save(with_jump, None).unwrap();
        service.save(entry("b"), None).unwrap();
        assert_eq!(service.ssh_for_server("a").unwrap().host, "jump");
        assert!(service.ssh_for_server("b").is_none());
        assert!(service.ssh_for_server("zzz").is_none());
    }

    #[test]
    fn params_for_server_uses_registered_fields_and_saved_password() {
        let dir = tempfile::tempdir().unwrap();
        let (service, _) = service(&dir);
        service.save(entry("a"), Some("pw".into())).unwrap();
        let params = service.params_for_server("a", "geo").unwrap();
        assert_eq!(
            (
                params.host.as_str(),
                params.database.as_str(),
                params.password.as_str()
            ),
            ("10.0.0.1", "geo", "pw")
        );
        assert!(service
            .params_for_server("nope", "geo")
            .unwrap_err()
            .contains("nope"));
    }

    #[test]
    fn the_filter_is_applied_after_parameters_and_keeps_its_own_colons() {
        let values = HashMap::from([("a".to_string(), ParamValue::Raw("1".into()))]);
        let filter = ResultFilter {
            condition: "x::int = 1 and y = ':a'".into(),
            columns: vec![],
        };
        let sql = prepare_filtered_sql("select :a as x;", ":", &values, Some(&filter)).unwrap();
        assert!(sql.contains("(\nselect 1 as x\n)") && sql.contains("x::int = 1 and y = ':a'"));
        assert_eq!(filter_refusal("select 1"), None);
        assert!(filter_refusal("show search_path").is_some());
    }

    #[test]
    fn parameter_names_and_prepare_sql_honour_the_prefix() {
        assert_eq!(
            parameter_names("select :a, :b, :a, x::int", ":").unwrap(),
            vec!["a", "b"]
        );
        let values = HashMap::from([("a".to_string(), ParamValue::Text("1".into()))]);
        assert_eq!(
            prepare_sql("select @a", "@", &values).unwrap(),
            "select '1'"
        );
        assert!(prepare_sql("select :zz", ":", &HashMap::new())
            .unwrap_err()
            .contains("zz"));
    }

    #[test]
    fn prefix_must_be_one_allowed_character() {
        assert!(parameter_names("x", "::")
            .unwrap_err()
            .contains("exactly one"));
        assert!(parameter_names("x", "z").unwrap_err().contains("'z'"));
    }

    #[test]
    fn is_read_only_reflects_the_registered_flag_and_defaults_to_false() {
        let dir = tempfile::tempdir().unwrap();
        let (service, _) = service(&dir);
        let mut locked = entry("ro");
        locked.read_only = true;
        service.save(locked, None).unwrap();
        service.save(entry("rw"), None).unwrap();
        assert!(
            service.is_read_only("ro")
                && !service.is_read_only("rw")
                && !service.is_read_only("missing")
        );
    }

    #[test]
    fn export_writes_the_first_result_set_with_columns() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out.csv").to_string_lossy().to_string();
        let no_columns = ResultSet {
            rows_affected: 3,
            ..ResultSet::default()
        };
        let data = ResultSet {
            columns: vec!["a".into()],
            rows: vec![vec![Some("1".into())]],
            ..ResultSet::default()
        };
        let summary = export_first_result(
            &[no_columns, data],
            &Format::Csv {
                delimiter: ',',
                bom: false,
            },
            &path,
        )
        .unwrap();
        assert_eq!(summary.rows, 1);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "a\r\n1\r\n");
    }

    #[test]
    fn export_explains_when_there_is_nothing_to_export_or_the_path_is_bad() {
        let only_command = ResultSet {
            rows_affected: 1,
            ..ResultSet::default()
        };
        assert!(
            export_first_result(&[only_command], &Format::Json, "x.json")
                .unwrap_err()
                .contains("no rows")
        );
        let data = ResultSet {
            columns: vec!["a".into()],
            ..ResultSet::default()
        };
        let error =
            export_first_result(&[data], &Format::Json, "/nonexistent-dir/x.json").unwrap_err();
        assert!(error.contains("/nonexistent-dir/x.json"));
    }
}
