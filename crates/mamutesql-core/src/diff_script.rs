//! Spec 015: the script that makes the target schema match the source, from the differences the
//! owner ticked. It is text for the editor; nothing here runs it.
use crate::identifiers::quote_identifier;
use crate::schema_diff::{Change, Difference, Statement};

/// `BEGIN; SET LOCAL search_path ...;` then the statements in dependency order, then `COMMIT`.
/// Removals are announced by a comment so they stand out when the script is read.
///
/// ```
/// use mamutesql_core::diff_script::build_script;
/// let sql = build_script("shop", "stage", &[]);
/// assert!(sql.contains("SET LOCAL search_path TO \"stage\""));
/// ```
pub fn build_script(database: &str, schema: &str, chosen: &[Difference]) -> String {
    let mut sql = format!(
        "-- MamuteSQL: make {database}.{schema} match the chosen source.\n\
         -- Read it before running. Lines marked REMOVES delete objects or data.\n\
         BEGIN;\nSET LOCAL search_path TO {};\nSET LOCAL check_function_bodies = off;\n",
        quote_identifier(schema)
    );
    for note in chosen.iter().flat_map(|d| d.notes.iter()) {
        sql.push_str(&format!("-- Note: {note}\n"));
    }
    for (difference, statement) in ordered(chosen) {
        sql.push_str(&statement_text(difference, statement));
    }
    sql.push_str("COMMIT;\n");
    sql
}

/// Every statement with the difference it belongs to, in the order they must run. The sort is
/// stable, so statements of one phase keep the order the differences were listed in.
fn ordered(chosen: &[Difference]) -> Vec<(&Difference, &Statement)> {
    let mut all: Vec<(&Difference, &Statement)> = chosen
        .iter()
        .flat_map(|d| d.statements.iter().map(move |s| (d, s)))
        .collect();
    all.sort_by_key(|(_, statement)| statement.phase);
    all
}

fn statement_text(difference: &Difference, statement: &Statement) -> String {
    let marker = if difference.destructive {
        "-- REMOVES: "
    } else {
        "-- "
    };
    let what = match difference.change {
        Change::OnlyInTarget => "only in target",
        Change::OnlyInSource => "only in source",
        Change::Different => "different",
    };
    format!(
        "{marker}{:?} {} ({what})\n{};\n",
        difference.kind, difference.name, statement.sql
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema_diff::{DiffKind, Phase};

    fn difference(name: &str, change: Change, phase: Phase, sql: &str) -> Difference {
        Difference {
            id: name.into(),
            kind: DiffKind::Table,
            table: None,
            name: name.into(),
            change,
            source: None,
            target: None,
            statements: vec![Statement {
                phase,
                sql: sql.into(),
            }],
            notes: vec![],
            destructive: change == Change::OnlyInTarget,
        }
    }

    #[test]
    fn drops_run_before_creates_and_removals_are_marked() {
        let create = difference(
            "a",
            Change::OnlyInSource,
            Phase::CreateTable,
            "CREATE TABLE a ()",
        );
        let drop = difference(
            "b",
            Change::OnlyInTarget,
            Phase::DropTable,
            "DROP TABLE \"b\"",
        );
        let sql = build_script("db", "s", &[create, drop]);
        assert!(sql.find("DROP TABLE").unwrap() < sql.find("CREATE TABLE a").unwrap());
        assert!(sql.contains("-- REMOVES: Table b (only in target)"));
        assert!(sql.starts_with("-- MamuteSQL") && sql.trim_end().ends_with("COMMIT;"));
    }

    #[test]
    fn foreign_keys_come_after_the_tables_they_point_at() {
        let key = difference(
            "a",
            Change::OnlyInSource,
            Phase::AddForeignKey,
            "ALTER TABLE a ADD FOREIGN KEY (b) REFERENCES b",
        );
        let table = difference(
            "b",
            Change::OnlyInSource,
            Phase::CreateTable,
            "CREATE TABLE b ()",
        );
        let sql = build_script("db", "s", &[key, table]);
        assert!(sql.find("CREATE TABLE b").unwrap() < sql.find("FOREIGN KEY").unwrap());
    }

    #[test]
    fn notes_are_kept_as_comments() {
        let mut one = difference("a", Change::Different, Phase::AlterColumn, "ALTER TABLE a");
        one.notes.push("rewrites the column".into());
        assert!(build_script("db", "s", &[one]).contains("-- Note: rewrites the column"));
    }
}
