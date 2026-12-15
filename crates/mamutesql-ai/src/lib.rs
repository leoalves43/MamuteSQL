//! AI assistance behind one trait. Today: Claude Code and OpenAI Codex through their CLIs
//! (zero marginal cost, uses the user's own login). API backends are a later addition.
mod cli;
mod extract;
mod fake;
mod prompt;
mod runner;
mod search_path;

pub use cli::{CliKind, CliProvider};
pub use extract::extract_sql;
pub use fake::FakeAiProvider;
pub use prompt::{build_prompt, schema_text, MAX_SCHEMA_CHARS};
pub use runner::{CommandOutput, CommandRunner, CommandSpec, TokioRunner};
pub use search_path::extended_path;

use mamutesql_core::driver::TableColumns;
use serde::Serialize;
use std::fmt;
use std::future::Future;
use std::pin::Pin;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// What the user asks. `schema` is metadata only (tables and column names): there is deliberately
/// no way to attach rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiRequest {
    pub task: String,
    pub current_sql: Option<String>,
    pub last_error: Option<String>,
    pub schema: Vec<TableColumns>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AiReply {
    /// The full answer, for display.
    pub text: String,
    /// The SQL found in it, if any; never executed automatically.
    pub sql: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiError {
    pub provider: &'static str,
    pub reason: String,
}

impl fmt::Display for AiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.provider, self.reason)
    }
}

impl std::error::Error for AiError {}

/// Object-safe so the app can hold `Box<dyn AiProvider>` chosen at runtime.
pub trait AiProvider: Send + Sync {
    fn id(&self) -> &'static str;
    fn label(&self) -> &'static str;
    fn ask<'a>(&'a self, request: &'a AiRequest) -> BoxFuture<'a, Result<AiReply, AiError>>;
    fn is_available(&self) -> BoxFuture<'_, bool>;
}
