//! A database session plus the SSH tunnel (if any) it travels through; they live and die together.
use mamutesql_core::connection::SshTunnelConfig;
use mamutesql_core::driver::ConnectionParams;
use mamutesql_pg::PgSession;
use mamutesql_tunnel::Tunnel;
use std::ops::Deref;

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
    Ok(LiveSession {
        session,
        _tunnel: tunnel,
    })
}
