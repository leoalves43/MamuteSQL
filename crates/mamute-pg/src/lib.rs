//! PostgreSQL driver (tokio-postgres): sessions, version-aware catalog queries (min 9.6).
mod catalog;
mod results;
mod session;
mod tls;
mod version;

pub use session::PgSession;
pub use version::ServerVersion;
