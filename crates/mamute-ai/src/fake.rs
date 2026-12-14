//! The provider used by tests and demos: answers from a script, never spawns or pays for anything.
use crate::extract::extract_sql;
use crate::{AiError, AiProvider, AiReply, AiRequest, BoxFuture};

pub struct FakeAiProvider {
    answer: Result<String, String>,
}

impl FakeAiProvider {
    pub fn answering(text: &str) -> Self {
        Self {
            answer: Ok(text.to_string()),
        }
    }

    pub fn failing(reason: &str) -> Self {
        Self {
            answer: Err(reason.to_string()),
        }
    }
}

impl AiProvider for FakeAiProvider {
    fn id(&self) -> &'static str {
        "fake"
    }

    fn label(&self) -> &'static str {
        "Fake (tests)"
    }

    fn ask<'a>(&'a self, _request: &'a AiRequest) -> BoxFuture<'a, Result<AiReply, AiError>> {
        Box::pin(async move {
            match &self.answer {
                Ok(text) => Ok(AiReply {
                    sql: extract_sql(text),
                    text: text.clone(),
                }),
                Err(reason) => Err(AiError {
                    provider: "fake",
                    reason: reason.clone(),
                }),
            }
        })
    }

    fn is_available(&self) -> BoxFuture<'_, bool> {
        Box::pin(async { true })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn answers_and_fails_as_scripted() {
        let request = AiRequest {
            task: "x".into(),
            current_sql: None,
            last_error: None,
            schema: vec![],
        };
        let reply = FakeAiProvider::answering("```sql\nselect 1\n```")
            .ask(&request)
            .await
            .unwrap();
        assert_eq!(reply.sql.as_deref(), Some("select 1"));
        let error = FakeAiProvider::failing("quota")
            .ask(&request)
            .await
            .unwrap_err();
        assert_eq!(error.to_string(), "fake: quota");
    }
}
