//! PostgreSQL driver (tokio-postgres): sessions, version-aware catalog queries (min 9.6).
mod catalog;
mod definition;
mod dependencies;
mod edit;
mod import;
mod instance;
mod results;
mod roles;
mod search;
mod search_path;
mod session;
mod table;
mod tls;
mod typedef;
mod version;

pub use dependencies::MAX_DEPTH as MAX_DEPENDENCY_DEPTH;
pub use edit::{EditColumn, EditInfo, RowStatement};
pub use session::PgSession;
pub use table::TableField;
pub use version::ServerVersion;
