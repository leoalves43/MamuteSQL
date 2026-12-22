//! One live connection to one database.
use crate::results::collect_result_sets;
use crate::tls::make_tls;
use crate::traced::TracedClient;
use crate::version::{ServerVersion, MIN_SUPPORTED};
use mamutesql_core::connection::SslMode;
use mamutesql_core::driver::{ConnectionParams, DriverError, ResultSet};
use mamutesql_core::sql_log::{Origin, SqlSink};
use std::sync::Arc;
use std::time::Duration;
use tokio::task::JoinHandle;
use tokio_postgres::{Client, Config, NoTls};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

pub struct PgSession {
    pub(crate) client: TracedClient,
    connection_task: JoinHandle<()>,
    version: ServerVersion,
    ssl_mode: SslMode,
}

impl PgSession {
    /// Opens a session; rejects servers older than 9.6.
    pub async fn connect(params: &ConnectionParams) -> Result<Self, DriverError> {
        let config = build_config(params);
        let (client, connection_task) = open(&config, params.ssl_mode).await?;
        let version = fetch_version(&client).await?;
        if !version.is_supported() {
            let reason = format!(
                "server_version_num {} is unsupported; expected >= {MIN_SUPPORTED}",
                version.0
            );
            return Err(DriverError {
                operation: "connect",
                reason,
            });
        }
        Ok(Self {
            client: TracedClient::new(client),
            connection_task,
            version,
            ssl_mode: params.ssl_mode,
        })
    }

    /// Reports every statement this session sends to `sink`, labelled `connection` (spec 019).
    pub fn attach_log(&self, sink: Arc<dyn SqlSink>, connection: String) {
        self.client.attach(sink, connection);
    }

    pub fn version(&self) -> ServerVersion {
        self.version
    }

    /// Runs one or more statements (text protocol) and returns one `ResultSet` per statement.
    pub async fn run(&self, sql: &str) -> Result<Vec<ResultSet>, DriverError> {
        self.run_as(Origin::Editor, sql).await
    }

    /// Like `run`, reported to the SQL monitor as sent by `origin`.
    pub async fn run_as(&self, origin: Origin, sql: &str) -> Result<Vec<ResultSet>, DriverError> {
        let messages = self
            .client
            .tagged(origin)
            .simple_query(sql)
            .await
            .map_err(|error| driver_error("run", &error))?;
        Ok(collect_result_sets(messages))
    }

    /// Makes every transaction of this session read-only. A safety net against slips, not a
    /// security boundary: the user can `SET` it back, so real protection is a read-only role.
    pub async fn set_read_only(&self) -> Result<(), DriverError> {
        let statement = "set default_transaction_read_only = on";
        self.client
            .simple_query(statement)
            .await
            .map_err(|error| driver_error("set_read_only", &error))?;
        Ok(())
    }

    /// Asks the server to cancel the statement currently running on this session.
    pub async fn cancel(&self) -> Result<(), DriverError> {
        let token = self.client.cancel_token();
        let outcome = match self.ssl_mode {
            SslMode::Disable => token.cancel_query(NoTls).await,
            _ => token.cancel_query(tls_or_panic_free()?).await,
        };
        outcome.map_err(|error| driver_error("cancel", &error))
    }
}

impl Drop for PgSession {
    fn drop(&mut self) {
        self.connection_task.abort();
    }
}

fn tls_or_panic_free() -> Result<tokio_postgres_rustls::MakeRustlsConnect, DriverError> {
    make_tls().map_err(|error| DriverError {
        operation: "tls",
        reason: error.to_string(),
    })
}

fn build_config(params: &ConnectionParams) -> Config {
    let mut config = Config::new();
    config
        .host(&params.host)
        .port(params.port)
        .dbname(&params.database);
    config
        .user(&params.user)
        .password(&params.password)
        .connect_timeout(CONNECT_TIMEOUT);
    config.ssl_mode(match params.ssl_mode {
        SslMode::Disable => tokio_postgres::config::SslMode::Disable,
        SslMode::Prefer => tokio_postgres::config::SslMode::Prefer,
        SslMode::Require => tokio_postgres::config::SslMode::Require,
    });
    config
}

async fn open(config: &Config, ssl_mode: SslMode) -> Result<(Client, JoinHandle<()>), DriverError> {
    if ssl_mode == SslMode::Disable {
        let (client, connection) = config
            .connect(NoTls)
            .await
            .map_err(|error| driver_error("connect", &error))?;
        return Ok((client, tokio::spawn(async move { drop(connection.await) })));
    }
    let (client, connection) = config
        .connect(tls_or_panic_free()?)
        .await
        .map_err(|error| driver_error("connect", &error))?;
    Ok((client, tokio::spawn(async move { drop(connection.await) })))
}

async fn fetch_version(client: &Client) -> Result<ServerVersion, DriverError> {
    let messages = client
        .simple_query("show server_version_num")
        .await
        .map_err(|error| driver_error("connect", &error))?;
    let text = collect_result_sets(messages)
        .into_iter()
        .next()
        .and_then(|set| set.rows.into_iter().next())
        .and_then(|row| row.into_iter().next())
        .flatten();
    text.as_deref()
        .and_then(ServerVersion::parse)
        .ok_or_else(|| DriverError {
            operation: "connect",
            reason: format!(
                "cannot read server_version_num (got {text:?}); expected digits like 90622"
            ),
        })
}

/// `tokio_postgres::Error` prints just "db error"; surface the server message and cause chain.
pub(crate) fn driver_error(operation: &'static str, error: &tokio_postgres::Error) -> DriverError {
    if let Some(db) = error.as_db_error() {
        return DriverError {
            operation,
            reason: format!("{}: {}", db.severity(), db.message()),
        };
    }
    let mut reason = error.to_string();
    let mut cause = std::error::Error::source(error);
    while let Some(inner) = cause {
        reason = format!("{reason}: {inner}");
        cause = inner.source();
    }
    DriverError { operation, reason }
}
