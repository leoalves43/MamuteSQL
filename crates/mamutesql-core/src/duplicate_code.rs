//! Copies of views, routines and foreign tables under a new name (spec 009). Pure text.
use crate::ddl::{column_sql, qualified, ColumnDef, Script, SCRIPT_NOTICE};
use crate::identifiers::{quote_identifier, quote_literal};

/// The old name inside a body is left alone (AC79): rewriting SQL text could change its meaning.
fn body_note(body: &str, old_name: &str) -> Vec<String> {
    if !body.contains(old_name) {
        return Vec::new();
    }
    vec![format!(
        "The body mentions {old_name:?}: it was not rewritten, check it before running."
    )]
}

/// `CREATE VIEW`, never `OR REPLACE`: a copy must not overwrite an existing object.
pub fn copy_view(body: &str, materialized: bool, old_name: &str, target: (&str, &str)) -> Script {
    let word = if materialized {
        "MATERIALIZED VIEW"
    } else {
        "VIEW"
    };
    let body = body.trim_end().trim_end_matches(';');
    Script {
        sql: format!(
            "{SCRIPT_NOTICE}\nCREATE {word} {} AS\n{body};\n",
            qualified(target.0, target.1)
        ),
        notes: body_note(body, old_name),
    }
}

/// Every way `pg_get_functiondef` may spell `schema.name`: it quotes only when it has to.
pub(crate) fn spellings(schema: &str, name: &str) -> Vec<String> {
    let both = |part: &str| [part.to_string(), quote_identifier(part)];
    let names = both(name);
    both(schema)
        .iter()
        .flat_map(|s| names.iter().map(move |n| format!("{s}.{n}")))
        .collect()
}

/// Turns one `pg_get_functiondef` text into the CREATE of the copy.
fn copy_definition(
    definition: &str,
    source: (&str, &str),
    target: (&str, &str),
) -> Option<(String, String)> {
    for word in ["FUNCTION", "PROCEDURE"] {
        for spelling in spellings(source.0, source.1) {
            let head = format!("CREATE OR REPLACE {word} {spelling}(");
            if let Some(rest) = definition.strip_prefix(&head) {
                let new = qualified(target.0, target.1);
                let sql = format!("CREATE {word} {new}({}", rest.trim_end());
                return Some((sql, rest.to_string()));
            }
        }
    }
    None
}

/// One `CREATE` per overload. Fails, naming the header, if a definition is not recognised.
pub fn copy_routines(
    definitions: &[String],
    source: (&str, &str),
    target: (&str, &str),
) -> Result<Script, String> {
    let mut sql = format!("{SCRIPT_NOTICE}\n");
    let mut bodies = String::new();
    for definition in definitions {
        let (copy, body) = copy_definition(definition, source, target).ok_or_else(|| {
            let head = definition.lines().next().unwrap_or("");
            format!(
                "cannot copy {head:?}: expected CREATE OR REPLACE of {}.{}",
                source.0, source.1
            )
        })?;
        sql.push_str(&format!("{copy};\n"));
        bodies.push_str(&body);
    }
    let mut notes = body_note(&bodies, source.1);
    if definitions.len() > 1 {
        notes.push(format!("{} signatures are copied.", definitions.len()));
    }
    Ok(Script { sql, notes })
}

/// A foreign table as read from the catalog. Options are `key=value` texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignTableDef {
    pub server: String,
    pub options: Vec<String>,
    pub columns: Vec<(ColumnDef, Vec<String>)>,
}

/// ` OPTIONS ("k" 'v', …)`, or nothing when there are none.
fn options_sql(options: &[String]) -> String {
    if options.is_empty() {
        return String::new();
    }
    let pairs: Vec<String> = options
        .iter()
        .map(|option| {
            let (key, value) = option.split_once('=').unwrap_or((option, ""));
            format!("{} {}", quote_identifier(key), quote_literal(value))
        })
        .collect();
    format!(" OPTIONS ({})", pairs.join(", "))
}

/// `column_sql` puts NOT NULL before DEFAULT; column options must come right after the type.
fn foreign_column_sql(column: &ColumnDef, options: &[String]) -> String {
    let typed = format!("{} {}", quote_identifier(&column.name), column.type_name);
    let full = column_sql(column);
    let rest = full.strip_prefix(&typed).unwrap_or("");
    format!("{typed}{}{rest}", options_sql(options))
}

/// The copy reads the same remote data as the source, which the notes say.
pub fn copy_foreign_table(def: &ForeignTableDef, target: (&str, &str)) -> Script {
    let columns: Vec<String> = def
        .columns
        .iter()
        .map(|(column, options)| foreign_column_sql(column, options))
        .collect();
    Script {
        sql: format!(
            "{SCRIPT_NOTICE}\nCREATE FOREIGN TABLE {} (\n    {}\n) SERVER {}{};\n",
            qualified(target.0, target.1),
            columns.join(",\n    "),
            quote_identifier(&def.server),
            options_sql(&def.options)
        ),
        notes: vec!["The copy points at the same remote data as the original.".into()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_copy_never_replaces_and_warns_about_its_own_name() {
        let script = copy_view("SELECT v.a FROM t v;", false, "v", ("s", "v2"));
        assert!(script
            .sql
            .contains("CREATE VIEW \"s\".\"v2\" AS\nSELECT v.a FROM t v;\n"));
        assert!(!script.sql.contains("REPLACE"));
        assert_eq!(script.notes.len(), 1);
        assert!(copy_view("SELECT 1", true, "mv", ("s", "m"))
            .notes
            .is_empty());
    }

    #[test]
    fn every_overload_is_renamed_even_when_only_partly_quoted() {
        let definitions = [
            "CREATE OR REPLACE FUNCTION geo.\"user\"(a integer)\n RETURNS integer\n".to_string(),
            "CREATE OR REPLACE FUNCTION geo.\"user\"()\n RETURNS integer\n".to_string(),
        ];
        let script = copy_routines(&definitions, ("geo", "user"), ("x", "f2")).unwrap();
        assert!(script
            .sql
            .contains("CREATE FUNCTION \"x\".\"f2\"(a integer)"));
        assert!(script.sql.contains("CREATE FUNCTION \"x\".\"f2\"()\n"));
        assert_eq!(script.notes, ["2 signatures are copied."]);
    }

    #[test]
    fn an_unrecognised_definition_is_refused_with_its_header() {
        let definitions = ["CREATE AGGREGATE s.a(int)".to_string()];
        let error = copy_routines(&definitions, ("s", "a"), ("s", "b")).unwrap_err();
        assert!(error.contains("CREATE AGGREGATE s.a(int)"));
    }

    #[test]
    fn a_foreign_table_copy_keeps_server_options_and_column_options() {
        let column = ColumnDef {
            name: "id".into(),
            type_name: "integer".into(),
            not_null: true,
            default: None,
            identity: None,
            generated: None,
        };
        let def = ForeignTableDef {
            server: "far".into(),
            options: vec!["table_name=t'1".into()],
            columns: vec![(column, vec!["column_name=ID".into()])],
        };
        let sql = copy_foreign_table(&def, ("s", "c")).sql;
        assert!(sql.contains("\"id\" integer OPTIONS (\"column_name\" 'ID') NOT NULL"));
        assert!(sql.contains(") SERVER \"far\" OPTIONS (\"table_name\" 't''1');"));
    }
}
