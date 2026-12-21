//! Table triggers (spec 012): what `pg_trigger` says, and the statements that change them.
use crate::ddl::qualified;
use crate::duplicate_code::spellings;
use crate::identifiers::quote_identifier;
use crate::script::split_statements;
use serde::{Deserialize, Serialize};

/// One trigger of a table, ready to list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TriggerInfo {
    pub name: String,
    /// `pg_get_triggerdef` text.
    pub definition: String,
    pub timing: String,
    pub events: String,
    /// `schema.function`.
    pub function: String,
    pub enabled: bool,
}

const ROW: i32 = 1;
const BEFORE: i32 = 2;
const INSTEAD: i32 = 64;
const EVENTS: [(i32, &str); 4] = [
    (4, "INSERT"),
    (16, "UPDATE"),
    (8, "DELETE"),
    (32, "TRUNCATE"),
];

/// `describe_type(7)` is `("BEFORE (row)", "INSERT")`, from the bits of `pg_trigger.tgtype`.
pub fn describe_type(bits: i32) -> (String, String) {
    let when = match (bits & INSTEAD != 0, bits & BEFORE != 0) {
        (true, _) => "INSTEAD OF",
        (false, true) => "BEFORE",
        (false, false) => "AFTER",
    };
    let level = if bits & ROW != 0 { "row" } else { "statement" };
    let events: Vec<&str> = EVENTS
        .iter()
        .filter(|(bit, _)| bits & bit != 0)
        .map(|(_, event)| *event)
        .collect();
    (format!("{when} ({level})"), events.join(", "))
}

/// The CREATE of each trigger, followed by its DISABLE when it is off.
pub fn trigger_statements(schema: &str, table: &str, triggers: &[TriggerInfo]) -> String {
    let target = qualified(schema, table);
    triggers
        .iter()
        .map(|trigger| {
            let mut sql = format!("{};\n", trigger.definition);
            if !trigger.enabled {
                let name = quote_identifier(&trigger.name);
                sql.push_str(&format!("ALTER TABLE {target} DISABLE TRIGGER {name};\n"));
            }
            sql
        })
        .collect()
}

/// The same trigger on another table; `None` if its `ON <table>` is not recognised.
pub fn repoint_trigger(
    trigger: &TriggerInfo,
    source: (&str, &str),
    target: (&str, &str),
) -> Option<TriggerInfo> {
    let new = qualified(target.0, target.1);
    spellings(source.0, source.1).into_iter().find_map(|old| {
        let on = format!(" ON {old} ");
        trigger.definition.contains(&on).then(|| TriggerInfo {
            definition: trigger.definition.replacen(&on, &format!(" ON {new} "), 1),
            ..trigger.clone()
        })
    })
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum TriggerChange {
    Enable { name: String },
    Disable { name: String },
    Drop { name: String },
    Create { sql: String },
    Replace { name: String, sql: String },
}

/// Accepts exactly one `CREATE [CONSTRAINT] TRIGGER`, so nothing can end the transaction.
fn single_create(sql: &str) -> Result<String, String> {
    let spans = split_statements(sql);
    let [only] = spans.as_slice() else {
        return Err(format!(
            "expected one CREATE TRIGGER statement, got {}",
            spans.len()
        ));
    };
    let statement = only.text.trim().trim_end_matches(';').trim_end();
    let words: Vec<String> = statement
        .lines()
        .filter(|line| !line.trim_start().starts_with("--"))
        .flat_map(str::split_whitespace)
        .take(3)
        .map(str::to_ascii_lowercase)
        .collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["create", "trigger", _] | ["create", "constraint", "trigger"] => Ok(statement.to_string()),
        _ => Err(format!(
            "expected CREATE TRIGGER, got {:?}",
            words.join(" ")
        )),
    }
}

/// The script of `change` on `schema.table`.
///
/// `trigger_change_sql("s", "t", &TriggerChange::Drop { name: "a".into() })` is
/// `DROP TRIGGER "a" ON "s"."t";`
pub fn trigger_change_sql(
    schema: &str,
    table: &str,
    change: &TriggerChange,
) -> Result<String, String> {
    let target = qualified(schema, table);
    let toggle = |verb: &str, name: &str| {
        let name = quote_identifier(name);
        format!("ALTER TABLE {target} {verb} TRIGGER {name};\n")
    };
    let drop = |name: &str| format!("DROP TRIGGER {} ON {target};\n", quote_identifier(name));
    Ok(match change {
        TriggerChange::Enable { name } => toggle("ENABLE", name),
        TriggerChange::Disable { name } => toggle("DISABLE", name),
        TriggerChange::Drop { name } => drop(name),
        TriggerChange::Create { sql } => format!("{};\n", single_create(sql)?),
        TriggerChange::Replace { name, sql } => {
            format!("{}{};\n", drop(name), single_create(sql)?)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trigger(enabled: bool) -> TriggerInfo {
        TriggerInfo {
            name: "audit".into(),
            definition: "CREATE TRIGGER audit BEFORE INSERT ON geo.orders FOR EACH ROW \
                         EXECUTE PROCEDURE geo.f()"
                .into(),
            timing: String::new(),
            events: String::new(),
            function: "geo.f".into(),
            enabled,
        }
    }

    #[test]
    fn type_bits_become_words() {
        assert_eq!(
            describe_type(1 | 2 | 4 | 16),
            ("BEFORE (row)".into(), "INSERT, UPDATE".into())
        );
        assert_eq!(describe_type(32).0, "AFTER (statement)");
        assert_eq!(describe_type(64 | 1 | 8).0, "INSTEAD OF (row)");
    }

    #[test]
    fn a_disabled_trigger_stays_disabled_and_a_copy_points_at_the_new_table() {
        let off = trigger_statements("geo", "orders", &[trigger(false)]);
        assert!(off.contains("DISABLE TRIGGER \"audit\""));
        let copy = repoint_trigger(&trigger(true), ("geo", "orders"), ("x", "c")).unwrap();
        assert!(copy.definition.contains(" ON \"x\".\"c\" FOR EACH ROW"));
        assert!(repoint_trigger(&trigger(true), ("geo", "other"), ("x", "c")).is_none());
    }

    #[test]
    fn only_one_create_trigger_is_accepted() {
        let create =
            |sql: &str| trigger_change_sql("s", "t", &TriggerChange::Create { sql: sql.into() });
        assert!(
            create("-- note\nCREATE TRIGGER a AFTER INSERT ON s.t EXECUTE PROCEDURE f();").is_ok()
        );
        assert!(
            create("CREATE TRIGGER a AFTER INSERT ON s.t EXECUTE PROCEDURE f(); commit").is_err()
        );
        assert!(create("drop table s.t").unwrap_err().contains("drop table"));
    }

    #[test]
    fn replacing_drops_the_old_trigger_first() {
        let change = TriggerChange::Replace {
            name: "a".into(),
            sql: "create constraint trigger b after insert on s.t execute procedure f()".into(),
        };
        let sql = trigger_change_sql("s", "t", &change).unwrap();
        assert!(sql.starts_with("DROP TRIGGER \"a\" ON \"s\".\"t\";\ncreate constraint"));
    }
}
