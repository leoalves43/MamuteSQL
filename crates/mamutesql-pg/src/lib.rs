//! PostgreSQL driver (tokio-postgres): sessions, version-aware catalog queries (min 9.6).
mod catalog;
mod definition;
mod dependencies;
mod edit;
mod er_diagram;
mod foreign;
mod import;
mod instance;
mod object_actions;
mod results;
mod roles;
mod schema_snapshot;
mod search;
mod search_path;
mod session;
mod table;
mod tls;
mod triggers;
mod typedef;
mod version;

pub use dependencies::MAX_DEPTH as MAX_DEPENDENCY_DEPTH;
pub use edit::{EditColumn, EditInfo, RowStatement};
pub use er_diagram::{ErColumn, ErDiagram, ErLink, ErTable};
pub use object_actions::{ObjectChange, ObjectRequest};
pub use session::PgSession;
pub use table::{ColumnDependent, TableField};
pub use version::ServerVersion;
