//! Builds the text sent to the model. Only schema metadata can reach it: `AiRequest` has no
//! field that could carry row data, so a leak would need a type change, not a slip.
use crate::AiRequest;
use mamutesql_core::driver::TableColumns;

/// Keeps a huge schema from blowing the model's context (and the user's quota).
pub const MAX_SCHEMA_CHARS: usize = 24_000;

const RULES: &str = "You are a PostgreSQL SQL assistant inside a database client. \
Reply with the SQL in one ```sql fenced block, followed by at most two sentences of explanation. \
Use only the tables and columns listed below; if something is missing, say so instead of inventing it. \
You cannot see any data, only the schema.";

/// One line per table: `schema.table(col, col)`; cut off with a count once the budget is spent.
pub fn schema_text(tables: &[TableColumns]) -> String {
    let mut text = String::new();
    for (index, table) in tables.iter().enumerate() {
        let line = format!(
            "{}.{}({})\n",
            table.schema,
            table.name,
            table.columns.join(", ")
        );
        if text.len() + line.len() > MAX_SCHEMA_CHARS {
            text.push_str(&format!(
                "-- {} more tables omitted\n",
                tables.len() - index
            ));
            break;
        }
        text.push_str(&line);
    }
    text
}

pub fn build_prompt(request: &AiRequest) -> String {
    let mut prompt = format!("{RULES}\n\nSchema:\n{}\n", schema_text(&request.schema));
    if let Some(sql) = request
        .current_sql
        .as_deref()
        .filter(|sql| !sql.trim().is_empty())
    {
        prompt.push_str(&format!(
            "Current SQL in the editor:\n```sql\n{sql}\n```\n\n"
        ));
    }
    if let Some(error) = request
        .last_error
        .as_deref()
        .filter(|error| !error.trim().is_empty())
    {
        prompt.push_str(&format!("The server reported this error:\n{error}\n\n"));
    }
    prompt.push_str(&format!("Request: {}\n", request.task));
    prompt
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(name: &str) -> TableColumns {
        TableColumns {
            schema: "geo".into(),
            name: name.into(),
            columns: vec!["id".into(), "nome".into()],
        }
    }

    fn request() -> AiRequest {
        AiRequest {
            task: "list people".into(),
            current_sql: None,
            last_error: None,
            schema: vec![table("people")],
        }
    }

    #[test]
    fn prompt_has_rules_schema_and_task_only() {
        let prompt = build_prompt(&request());
        assert!(prompt.contains("geo.people(id, nome)") && prompt.contains("Request: list people"));
        assert!(prompt.contains("cannot see any data") && !prompt.contains("Current SQL"));
    }

    #[test]
    fn current_sql_and_error_are_included_only_when_not_blank() {
        let mut full = request();
        full.current_sql = Some("select 1".into());
        full.last_error = Some("relation \"x\" does not exist".into());
        let prompt = build_prompt(&full);
        assert!(prompt.contains("```sql\nselect 1\n```") && prompt.contains("does not exist"));
        full.current_sql = Some("   ".into());
        assert!(!build_prompt(&full).contains("Current SQL"));
    }

    #[test]
    fn a_huge_schema_is_cut_with_a_count_of_what_was_left_out() {
        let tables: Vec<TableColumns> = (0..5000)
            .map(|n| table(&format!("table_number_{n}")))
            .collect();
        let text = schema_text(&tables);
        assert!(text.len() <= MAX_SCHEMA_CHARS + 40);
        assert!(text.contains("more tables omitted") && text.starts_with("geo.table_number_0("));
    }
}
