//! Spec 021: server settings and pg_hba.conf, with the save that puts the file back when the
//! server does not accept it.
use crate::session::{driver_error, PgSession};
use mamutesql_core::driver::DriverError;
use mamutesql_core::server_config::{normalize_hba, setting_statement, write_file_statement};
use serde::Serialize;
use std::future::Future;
use std::time::Duration;

/// The server reads the reloaded files a moment after `pg_reload_conf` returns.
const RELOAD_WAIT: Duration = Duration::from_millis(1000);
/// First version whose `pg_hba_file_rules` can tell whether the file is valid.
const HBA_CHECK_SINCE: u32 = 100_000;

const SETTINGS: &str = "select name::text, current_setting(name), coalesce(unit, ''), \
    category::text, short_desc::text, context::text, vartype::text, \
    coalesce(enumvals, '{}')::text[], pending_restart, source::text \
    from pg_settings order by category, name";
const HBA_FILE: &str =
    "select current_setting('hba_file'), pg_read_file(current_setting('hba_file'))";
const HBA_ERRORS: &str =
    "select line_number, error::text from pg_hba_file_rules where error is not null order by 1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServerSetting {
    pub name: String,
    pub value: String,
    pub unit: String,
    pub category: String,
    pub description: String,
    /// `postmaster` needs a restart; `internal` cannot be changed.
    pub context: String,
    pub kind: String,
    pub choices: Vec<String>,
    pub pending_restart: bool,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HbaFile {
    pub path: String,
    pub content: String,
    /// False below PostgreSQL 10: the server cannot validate the file there.
    pub editable: bool,
}

impl PgSession {
    pub async fn list_settings(&self) -> Result<Vec<ServerSetting>, DriverError> {
        let rows = self
            .client
            .query(SETTINGS, &[])
            .await
            .map_err(|error| driver_error("list_settings", &error))?;
        Ok(rows
            .iter()
            .map(|row| ServerSetting {
                name: row.get(0),
                value: row.get(1),
                unit: row.get(2),
                category: row.get(3),
                description: row.get(4),
                context: row.get(5),
                kind: row.get(6),
                choices: row.get(7),
                pending_restart: row.get(8),
                source: row.get(9),
            })
            .collect())
    }

    /// Changes one setting (`None` resets it) and reloads the configuration.
    pub async fn apply_setting(&self, name: &str, value: Option<&str>) -> Result<(), DriverError> {
        let statement = setting_statement(name, value).map_err(refused)?;
        self.execute("apply_setting", &statement).await?;
        self.reload().await
    }

    pub async fn hba_file(&self) -> Result<HbaFile, DriverError> {
        let row = self
            .client
            .query(HBA_FILE, &[])
            .await
            .map_err(|error| driver_error("hba_file", &error))?
            .into_iter()
            .next()
            .ok_or_else(|| refused("the server returned no pg_hba.conf row".into()))?;
        Ok(HbaFile {
            path: row.get(0),
            content: row.get(1),
            editable: self.version().0 >= HBA_CHECK_SINCE,
        })
    }

    /// Replaces pg_hba.conf, only if it still reads `original`. `probe` opens a new connection
    /// after the reload; if the file is invalid or the probe fails, `original` goes back.
    /// Returns the path of the backup left beside the file.
    pub async fn save_hba<F, Fut>(
        &self,
        original: &str,
        updated: &str,
        probe: F,
    ) -> Result<String, DriverError>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<(), String>>,
    {
        let updated = normalize_hba(updated).map_err(refused)?;
        let file = self.editable_hba(original).await?;
        let backup = format!("{}.mamutesql.bak", file.path);
        self.write_file(&backup, &file.content).await?;
        self.write_file(&file.path, &updated).await?;
        if let Err(problem) = self.accept_hba(probe).await {
            self.restore_hba(&file, &backup).await?;
            return Err(refused(format!(
                "{problem}; the previous pg_hba.conf is back"
            )));
        }
        Ok(backup)
    }

    async fn editable_hba(&self, original: &str) -> Result<HbaFile, DriverError> {
        let file = self.hba_file().await?;
        if !file.editable {
            let version = self.version().0;
            return Err(refused(format!(
                "server_version_num {version} cannot validate pg_hba.conf; expected >= {HBA_CHECK_SINCE}"
            )));
        }
        if file.content.replace("\r\n", "\n") != original.replace("\r\n", "\n") {
            return Err(refused(format!(
                "{} changed on the server since it was opened; reload it and edit again",
                file.path
            )));
        }
        Ok(file)
    }

    /// Validate before reloading: an invalid file is never put in force.
    async fn accept_hba<F, Fut>(&self, probe: F) -> Result<(), String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<(), String>>,
    {
        self.check_hba().await?;
        self.reload().await.map_err(|error| error.to_string())?;
        probe()
            .await
            .map_err(|error| format!("a new connection failed: {error}"))
    }

    async fn check_hba(&self) -> Result<(), String> {
        let rows = self
            .client
            .query(HBA_ERRORS, &[])
            .await
            .map_err(|error| driver_error("check_hba", &error).to_string())?;
        let problems: Vec<String> = rows
            .iter()
            .map(|row| format!("line {}: {}", row.get::<_, i32>(0), row.get::<_, String>(1)))
            .collect();
        if problems.is_empty() {
            return Ok(());
        }
        Err(format!(
            "the server rejects the file ({})",
            problems.join("; ")
        ))
    }

    async fn restore_hba(&self, file: &HbaFile, backup: &str) -> Result<(), DriverError> {
        let restored = async {
            self.write_file(&file.path, &file.content).await?;
            self.reload().await
        };
        restored.await.map_err(|error| {
            refused(format!(
                "could not restore {}: {error}; the previous file is at {backup}",
                file.path
            ))
        })
    }

    async fn write_file(&self, path: &str, content: &str) -> Result<(), DriverError> {
        self.execute("write_file", &write_file_statement(path, content))
            .await
    }

    async fn reload(&self) -> Result<(), DriverError> {
        self.execute("reload", "select pg_reload_conf()").await?;
        tokio::time::sleep(RELOAD_WAIT).await;
        Ok(())
    }

    async fn execute(&self, operation: &'static str, sql: &str) -> Result<(), DriverError> {
        self.client
            .simple_query(sql)
            .await
            .map(|_| ())
            .map_err(|error| driver_error(operation, &error))
    }
}

fn refused(reason: String) -> DriverError {
    DriverError {
        operation: "server_config",
        reason,
    }
}
