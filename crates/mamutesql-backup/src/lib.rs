//! Spec 010: what to run and with which arguments, to back up and restore a database with
//! `pg_dump`, `pg_restore` and `psql`.

mod args;
mod client;
mod dump;
mod filter;
mod process;
mod restore;
mod tools;

pub use args::{
    connection_env, dump_args, psql_args, script_args, Connection, Content, DumpFormat,
    DumpRequest, RestoreOptions,
};
pub use client::ClientTools;
pub use filter::HeaderFilter;
pub use process::{Progress, RunError};
pub use restore::{RestoreReport, RestoreRequest};
pub use tools::{check_dump_version, parse_version, Tool, ToolDir, ToolError};
