//! SSH tunnel = one `ssh -N -L` child process owned by a `Tunnel`; dropping it kills the child.
//! Uses the system client so the user's agent, keys and `~/.ssh/config` just work.
use mamutesql_core::connection::SshTunnelConfig;
use std::net::{Ipv4Addr, TcpListener};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;
use tokio::process::{Child, Command};

const READY_TIMEOUT: Duration = Duration::from_secs(15);
const POLL_EVERY: Duration = Duration::from_millis(50);

pub struct Tunnel {
    /// Held only so `kill_on_drop` fires when the session that needs it goes away.
    _child: Child,
    local_port: u16,
}

impl Tunnel {
    pub fn local_port(&self) -> u16 {
        self.local_port
    }

    /// Forwards `127.0.0.1:<free port>` to `target_host:target_port` as seen from the jump host.
    pub async fn open(
        config: &SshTunnelConfig,
        target_host: &str,
        target_port: u16,
    ) -> Result<Self, String> {
        Self::open_with("ssh", config, target_host, target_port).await
    }

    /// Same as `open` with another client binary; lets tests substitute a fake `ssh`.
    pub async fn open_with(
        program: &str,
        config: &SshTunnelConfig,
        target_host: &str,
        target_port: u16,
    ) -> Result<Self, String> {
        let local_port = free_local_port()?;
        let args = ssh_args(config, local_port, target_host, target_port);
        let mut child = Command::new(program)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| {
                format!("cannot start `{program}` ({error}); is the OpenSSH client installed?")
            })?;
        wait_until_listening(&mut child, local_port, config).await?;
        Ok(Self {
            _child: child,
            local_port,
        })
    }
}

/// Arguments for the forwarding client. `BatchMode` makes a missing key fail fast instead of
/// prompting on a terminal that does not exist; `accept-new` trusts a host on first sight only.
pub fn ssh_args(
    config: &SshTunnelConfig,
    local_port: u16,
    target_host: &str,
    target_port: u16,
) -> Vec<String> {
    let mut args: Vec<String> = [
        "-N",
        "-T",
        "-o",
        "BatchMode=yes",
        "-o",
        "ExitOnForwardFailure=yes",
        "-o",
        "StrictHostKeyChecking=accept-new",
        "-o",
        "ServerAliveInterval=30",
    ]
    .map(String::from)
    .to_vec();
    args.push("-L".into());
    args.push(format!(
        "127.0.0.1:{local_port}:{target_host}:{target_port}"
    ));
    args.push("-p".into());
    args.push(config.port.to_string());
    if let Some(key) = &config.key_path {
        args.push("-i".into());
        args.push(key.clone());
    }
    args.push(format!("{}@{}", config.user, config.host));
    args
}

/// Asks the OS for an unused port, then releases it for ssh to bind (a tiny race, accepted:
/// `ExitOnForwardFailure` turns a lost race into a clear error).
fn free_local_port() -> Result<u16, String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .map_err(|error| format!("no free local port for the SSH tunnel: {error}"))?;
    listener
        .local_addr()
        .map(|address| address.port())
        .map_err(|error| format!("cannot read the local port of the SSH tunnel: {error}"))
}

async fn wait_until_listening(
    child: &mut Child,
    port: u16,
    config: &SshTunnelConfig,
) -> Result<(), String> {
    let deadline = tokio::time::Instant::now() + READY_TIMEOUT;
    while tokio::time::Instant::now() < deadline {
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            return Err(early_exit_message(child, status.to_string(), config).await);
        }
        if TcpStream::connect((Ipv4Addr::LOCALHOST, port))
            .await
            .is_ok()
        {
            return Ok(());
        }
        tokio::time::sleep(POLL_EVERY).await;
    }
    Err(format!(
        "SSH tunnel to {}@{}:{} was not ready within {} s",
        config.user,
        config.host,
        config.port,
        READY_TIMEOUT.as_secs()
    ))
}

async fn early_exit_message(child: &mut Child, status: String, config: &SshTunnelConfig) -> String {
    let mut stderr = String::new();
    if let Some(pipe) = child.stderr.as_mut() {
        let _ = pipe.read_to_string(&mut stderr).await;
    }
    format!(
        "ssh to {}@{}:{} exited ({status}): {}. Keys and the ssh-agent are used; password logins are not supported",
        config.user,
        config.host,
        config.port,
        stderr.trim()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(key: Option<&str>) -> SshTunnelConfig {
        SshTunnelConfig::new("jump.example", 2222, "leo", key).unwrap()
    }

    #[test]
    fn args_forward_the_local_port_to_the_target_through_the_jump_host() {
        let args = ssh_args(&config(None), 40001, "db.internal", 5432);
        let forward = args.iter().position(|arg| arg == "-L").unwrap();
        assert_eq!(args[forward + 1], "127.0.0.1:40001:db.internal:5432");
        assert!(args.contains(&"BatchMode=yes".to_string()));
        assert_eq!(args.last().unwrap(), "leo@jump.example");
        assert!(!args.contains(&"-i".to_string()));
    }

    #[test]
    fn args_pass_port_and_key_when_given() {
        let args = ssh_args(&config(Some("/k/id")), 1, "h", 1);
        let port = args.iter().position(|arg| arg == "-p").unwrap();
        assert_eq!(args[port + 1], "2222");
        let key = args.iter().position(|arg| arg == "-i").unwrap();
        assert_eq!(args[key + 1], "/k/id");
    }

    #[tokio::test]
    async fn a_client_that_exits_early_reports_its_error_and_the_target() {
        let error = Tunnel::open_with("sh", &config(None), "h", 1).await;
        // `sh -N ...` rejects the option and exits at once, like a failing ssh login would.
        let message = error.err().expect("sh must not look like a tunnel");
        assert!(message.contains("leo@jump.example:2222"), "got: {message}");
    }

    #[tokio::test]
    async fn a_missing_client_names_the_program() {
        let error = Tunnel::open_with("definitely-not-ssh", &config(None), "h", 1).await;
        assert!(error.err().unwrap().contains("definitely-not-ssh"));
    }

    /// Needs `scripts/test-tunnel.sh` (throwaway sshd + key); proves bytes really cross the tunnel.
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "needs an sshd; run scripts/test-tunnel.sh"]
    async fn forwards_bytes_to_the_target_through_a_real_sshd() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let env = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("set {name}"));
        let port: u16 = env("MAMUTESQL_TEST_SSH_PORT").parse().unwrap();
        let ssh = SshTunnelConfig::new(
            "127.0.0.1",
            port,
            &env("MAMUTESQL_TEST_SSH_USER"),
            Some(&env("MAMUTESQL_TEST_SSH_KEY")),
        )
        .unwrap();
        let target = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let target_port = target.local_addr().unwrap().port();
        // Serves every connection: the readiness probe in `open` is forwarded to the target too.
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = target.accept().await {
                let _ = socket.write_all(b"hello through ssh").await;
            }
        });
        let tunnel = Tunnel::open(&ssh, "127.0.0.1", target_port).await.unwrap();
        let mut client = TcpStream::connect(("127.0.0.1", tunnel.local_port()))
            .await
            .unwrap();
        let mut received = String::new();
        client.read_to_string(&mut received).await.unwrap();
        assert_eq!(received, "hello through ssh");
    }

    /// A real Postgres reached only through the tunnel: the end-to-end path a user relies on.
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "needs an sshd and a Postgres; run scripts/test-tunnel.sh"]
    async fn postgres_answers_through_a_real_sshd() {
        let env = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("set {name}"));
        let ssh = SshTunnelConfig::new(
            "127.0.0.1",
            env("MAMUTESQL_TEST_SSH_PORT").parse().unwrap(),
            &env("MAMUTESQL_TEST_SSH_USER"),
            Some(&env("MAMUTESQL_TEST_SSH_KEY")),
        )
        .unwrap();
        let pg_port: u16 = env("MAMUTESQL_TEST_PG_PORT").parse().unwrap();
        let tunnel = Tunnel::open(&ssh, "127.0.0.1", pg_port).await.unwrap();
        let config = format!(
            "host=127.0.0.1 port={} user=postgres password=mamutesql connect_timeout=10",
            tunnel.local_port()
        );
        let (client, connection) = tokio_postgres::connect(&config, tokio_postgres::NoTls)
            .await
            .unwrap();
        tokio::spawn(connection);
        let row = client.query_one("select 42::int4", &[]).await.unwrap();
        assert_eq!(row.get::<_, i32>(0), 42);
    }
}
