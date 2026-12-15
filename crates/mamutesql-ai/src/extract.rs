//! Pulls the SQL out of a model reply.

/// The first fenced block (` ```sql ` or bare ` ``` `); with no fence, the whole reply if it
/// looks like SQL on its own, else `None`.
pub fn extract_sql(reply: &str) -> Option<String> {
    if let Some(block) = fenced_block(reply) {
        return Some(block);
    }
    let trimmed = reply.trim();
    let first = trimmed.split_whitespace().next()?.to_lowercase();
    let starts_like_sql = [
        "select", "with", "insert", "update", "delete", "create", "alter", "drop", "explain",
    ];
    starts_like_sql
        .contains(&first.as_str())
        .then(|| trimmed.to_string())
}

fn fenced_block(reply: &str) -> Option<String> {
    let open = reply.find("```")?;
    let after = &reply[open + 3..];
    let body_start = after.find('\n')? + 1;
    let tag = after[..body_start].trim().to_lowercase();
    if !tag.is_empty() && tag != "sql" && tag != "postgresql" && tag != "pgsql" {
        return None;
    }
    let body = &after[body_start..];
    let close = body.find("```")?;
    let sql = body[..close].trim();
    (!sql.is_empty()).then(|| sql.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_first_sql_block_and_ignores_the_prose() {
        let reply = "Here you go:\n```sql\nselect * from geo.people;\n```\nIt lists everyone.";
        assert_eq!(
            extract_sql(reply).as_deref(),
            Some("select * from geo.people;")
        );
    }

    #[test]
    fn accepts_a_bare_fence_but_not_another_language() {
        assert_eq!(
            extract_sql("```\nselect 1\n```").as_deref(),
            Some("select 1")
        );
        assert_eq!(extract_sql("```python\nprint(1)\n```"), None);
    }

    #[test]
    fn unfenced_replies_count_only_when_they_start_like_sql() {
        assert_eq!(extract_sql("  SELECT 1  ").as_deref(), Some("SELECT 1"));
        assert_eq!(extract_sql("I cannot find that table."), None);
        assert_eq!(extract_sql("```sql\n```"), None);
        assert_eq!(extract_sql(""), None);
    }
}
