//! A database session plus the SSH tunnel (if any) it travels through; they live and die together.
use mamutesql_core::connection::SshTunnelConfig;
use mamutesql_core::driver::ConnectionParams;
use mamutesql_core::sql_log::SqlSink;
use mamutesql_pg::PgSession;
use mamutesql_tunnel::Tunnel;
use std::ops::Deref;
use std::sync::{Arc, OnceLock};

/// Where every session reports its statements (spec 019). Set once at start-up by the app; a
/// single place instead of a parameter on every command that opens a session.
static SQL_SINK: OnceLock<Arc<dyn SqlSink>> = OnceLock::new();

pub fn install_sql_sink(sink: Arc<dyn SqlSink>) {
    // A second install is a programming error in start-up code: keep the first.
    let _ = SQL_SINK.set(sink);
}

fn connection_label(params: &ConnectionParams) -> String {
    format!(
        "{}@{}:{}/{}",
        params.user, params.host, params.port, params.database
    )
}

pub struct LiveSession {
    session: PgSession,
    /// Never read: dropping it closes the tunnel, which must outlive the session.
    _tunnel: Option<Tunnel>,
}

impl Deref for LiveSession {
    type Target = PgSession;
    fn deref(&self) -> &PgSession {
        &self.session
    }
}

/// Opens the tunnel first (when configured) and points the connection at its local end.
pub async fn connect(
    mut params: ConnectionParams,
    ssh: Option<SshTunnelConfig>,
) -> Result<LiveSession, String> {
    // Named by the server the owner knows, before a tunnel rewrites host and port.
    let label = connection_label(&params);
    let tunnel = match ssh {
        Some(config) => {
            let tunnel = Tunnel::open(&config, &params.host, params.port).await?;
            params.host = "127.0.0.1".to_string();
            params.port = tunnel.local_port();
            Some(tunnel)
        }
        None => None,
    };
    let session = PgSession::connect(&params)
        .await
        .map_err(|error| error.to_string())?;
    if let Some(sink) = SQL_SINK.get() {
        session.attach_log(sink.clone(), label);
    }
    Ok(LiveSession {
        session,
        _tunnel: tunnel,
    })
}
