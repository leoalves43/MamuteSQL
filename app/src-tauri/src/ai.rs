//! AI assistant wiring: which providers exist and how a tab's schema becomes prompt context.
use mamutesql_ai::{AiProvider, AiReply, AiRequest, CliKind, CliProvider, TokioRunner};
use mamutesql_core::driver::TableColumns;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct ProviderInfo {
    pub id: &'static str,
    pub label: &'static str,
    pub available: bool,
}

/// What the assistant panel sends; the schema is added server-side from the tab's session.
#[derive(Debug, Deserialize)]
pub struct AskRequest {
    pub provider_id: String,
    pub task: String,
    pub current_sql: Option<String>,
    pub last_error: Option<String>,
}

pub struct AiService {
    providers: Vec<Box<dyn AiProvider>>,
}

impl AiService {
    pub fn with_providers(providers: Vec<Box<dyn AiProvider>>) -> Self {
        Self { providers }
    }

    /// Claude Code and Codex through their CLIs, the v1 default.
    pub fn cli_default() -> Self {
        let providers: Vec<Box<dyn AiProvider>> = [CliKind::Claude, CliKind::Codex]
            .into_iter()
            .map(|kind| {
                Box::new(CliProvider::new(kind, TokioRunner::default())) as Box<dyn AiProvider>
            })
            .collect();
        Self::with_providers(providers)
    }

    pub async fn list(&self) -> Vec<ProviderInfo> {
        let mut infos = Vec::new();
        for provider in &self.providers {
            let available = provider.is_available().await;
            infos.push(ProviderInfo {
                id: provider.id(),
                label: provider.label(),
                available,
            });
        }
        infos
    }

    pub async fn ask(
        &self,
        request: AskRequest,
        schema: Vec<TableColumns>,
    ) -> Result<AiReply, String> {
        let provider = self
            .providers
            .iter()
            .find(|provider| provider.id() == request.provider_id)
            .ok_or_else(|| {
                let known: Vec<&str> = self
                    .providers
                    .iter()
                    .map(|provider| provider.id())
                    .collect();
                format!(
                    "unknown AI provider {:?}; expected one of {known:?}",
                    request.provider_id
                )
            })?;
        if request.task.trim().is_empty() {
            return Err("the request is empty; describe what the query should do".to_string());
        }
        let ai_request = AiRequest {
            task: request.task,
            current_sql: request.current_sql,
            last_error: request.last_error,
            schema,
        };
        provider
            .ask(&ai_request)
            .await
            .map_err(|error| error.to_string())
    }
}

/// The path entries that are real schemas (`$user` drops out when no such schema exists).
pub fn schemas_in_path(path: &[String], existing: &[String]) -> Vec<String> {
    path.iter()
        .filter(|name| existing.contains(name))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use mamutesql_ai::FakeAiProvider;

    fn service(answer: FakeAiProvider) -> AiService {
        AiService::with_providers(vec![Box::new(answer)])
    }

    fn ask(provider_id: &str, task: &str) -> AskRequest {
        AskRequest {
            provider_id: provider_id.into(),
            task: task.into(),
            current_sql: None,
            last_error: None,
        }
    }

    #[test]
    fn schemas_in_path_keeps_only_existing_schemas_in_order() {
        let path = vec!["$user".to_string(), "geo".to_string(), "public".to_string()];
        let existing = vec!["public".to_string(), "geo".to_string()];
        assert_eq!(schemas_in_path(&path, &existing), vec!["geo", "public"]);
    }

    #[tokio::test]
    async fn ask_routes_to_the_chosen_provider_and_returns_its_sql() {
        let reply = service(FakeAiProvider::answering("```sql\nselect 1\n```"))
            .ask(ask("fake", "one"), vec![])
            .await
            .unwrap();
        assert_eq!(reply.sql.as_deref(), Some("select 1"));
    }

    #[tokio::test]
    async fn unknown_provider_and_blank_task_are_rejected_with_the_value() {
        let service = service(FakeAiProvider::answering("x"));
        assert!(service
            .ask(ask("gpt", "t"), vec![])
            .await
            .unwrap_err()
            .contains("\"gpt\""));
        assert!(service
            .ask(ask("fake", "  "), vec![])
            .await
            .unwrap_err()
            .contains("empty"));
    }

    #[tokio::test]
    async fn provider_errors_reach_the_ui_text() {
        let error = service(FakeAiProvider::failing("quota"))
            .ask(ask("fake", "t"), vec![])
            .await
            .unwrap_err();
        assert_eq!(error, "fake: quota");
    }

    #[tokio::test]
    async fn list_reports_availability() {
        let infos = service(FakeAiProvider::answering("x")).list().await;
        assert_eq!((infos[0].id, infos[0].available), ("fake", true));
    }
}
