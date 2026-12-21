//! Rename and drop statements for any schema object (spec 009). Pure text.
use crate::ddl::qualified;
use crate::driver::ObjectKind;
use crate::identifiers::quote_identifier;

/// The word SQL uses for `kind`, e.g. `keyword(ObjectKind::EnumType) == "TYPE"`.
pub fn keyword(kind: ObjectKind) -> &'static str {
    match kind {
        ObjectKind::Table => "TABLE",
        ObjectKind::View => "VIEW",
        ObjectKind::MaterializedView => "MATERIALIZED VIEW",
        ObjectKind::Sequence => "SEQUENCE",
        ObjectKind::ForeignTable => "FOREIGN TABLE",
        ObjectKind::Function => "FUNCTION",
        ObjectKind::Procedure => "PROCEDURE",
        ObjectKind::Domain => "DOMAIN",
        ObjectKind::EnumType | ObjectKind::CompositeType => "TYPE",
    }
}

pub fn is_routine(kind: ObjectKind) -> bool {
    matches!(kind, ObjectKind::Function | ObjectKind::Procedure)
}

/// One target per routine signature (`"s"."f"(integer)`), or just the name for everything else.
fn targets(kind: ObjectKind, schema: &str, name: &str, signatures: &[String]) -> Vec<String> {
    let target = qualified(schema, name);
    if !is_routine(kind) {
        return vec![target];
    }
    signatures
        .iter()
        .map(|arguments| format!("{target}({arguments})"))
        .collect()
}

/// `signatures` are `pg_get_function_identity_arguments` texts; ignored unless a routine.
///
/// `rename_script(ObjectKind::View, "s", "v", "w", &[])` is `ALTER VIEW "s"."v" RENAME TO "w";`
pub fn rename_script(
    kind: ObjectKind,
    schema: &str,
    name: &str,
    new_name: &str,
    signatures: &[String],
) -> String {
    let (word, renamed) = (keyword(kind), quote_identifier(new_name));
    targets(kind, schema, name, signatures)
        .iter()
        .map(|target| format!("ALTER {word} {target} RENAME TO {renamed};\n"))
        .collect()
}

/// `drop_script(ObjectKind::Table, "s", "t", &[], true)` is `DROP TABLE "s"."t" CASCADE;`
pub fn drop_script(
    kind: ObjectKind,
    schema: &str,
    name: &str,
    signatures: &[String],
    cascade: bool,
) -> String {
    let word = keyword(kind);
    let tail = if cascade { " CASCADE" } else { "" };
    targets(kind, schema, name, signatures)
        .iter()
        .map(|target| format!("DROP {word} {target}{tail};\n"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rename_quotes_names_and_uses_the_keyword_of_the_kind() {
        let sql = rename_script(ObjectKind::CompositeType, "My S", "a\"b", "select", &[]);
        assert_eq!(
            sql,
            "ALTER TYPE \"My S\".\"a\"\"b\" RENAME TO \"select\";\n"
        );
    }

    #[test]
    fn a_routine_gets_one_statement_per_signature() {
        let signatures = ["a integer".to_string(), String::new()];
        let sql = drop_script(ObjectKind::Function, "s", "f", &signatures, false);
        assert_eq!(
            sql,
            "DROP FUNCTION \"s\".\"f\"(a integer);\nDROP FUNCTION \"s\".\"f\"();\n"
        );
    }

    #[test]
    fn cascade_is_only_added_when_asked() {
        let sql = drop_script(ObjectKind::ForeignTable, "s", "t", &[], true);
        assert_eq!(sql, "DROP FOREIGN TABLE \"s\".\"t\" CASCADE;\n");
    }
}
