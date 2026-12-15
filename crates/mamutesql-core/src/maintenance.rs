//! Maintenance statements (ANALYZE, VACUUM, REINDEX, TRUNCATE) rendered as a script for review.
//! Nothing here runs anything: the UI opens the script in a tab, where the dangerous-statement
//! guard still applies to TRUNCATE.
use crate::ddl::{qualified, Script, SCRIPT_NOTICE};
use crate::driver::ObjectKind;
use crate::identifiers::quote_literal;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MaintenanceAction {
    Analyze,
    Vacuum {
        full: bool,
        analyze: bool,
    },
    Reindex,
    Truncate {
        restart_identity: bool,
        cascade: bool,
    },
}

/// The script for `action` on `schema.name`. Only tables and materialized views can be
/// analyzed, vacuumed or reindexed; only tables can be truncated.
///
/// ```
/// use mamutesql_core::driver::ObjectKind;
/// use mamutesql_core::maintenance::{maintenance_script, MaintenanceAction};
/// let script = maintenance_script(&MaintenanceAction::Analyze, "app", "people", ObjectKind::Table).unwrap();
/// assert!(script.sql.ends_with("ANALYZE \"app\".\"people\";\n"));
/// ```
pub fn maintenance_script(
    action: &MaintenanceAction,
    schema: &str,
    name: &str,
    kind: ObjectKind,
) -> Result<Script, String> {
    let allowed = match action {
        MaintenanceAction::Truncate { .. } => kind == ObjectKind::Table,
        _ => matches!(kind, ObjectKind::Table | ObjectKind::MaterializedView),
    };
    if !allowed {
        return Err(format!(
            "{action:?} does not apply to {kind:?} {schema}.{name}; expected a table{}",
            if matches!(action, MaintenanceAction::Truncate { .. }) {
                ""
            } else {
                " or materialized view"
            }
        ));
    }
    let target = qualified(schema, name);
    let statement = match *action {
        MaintenanceAction::Analyze => format!("ANALYZE {target}"),
        MaintenanceAction::Vacuum { full, analyze } => vacuum(&target, full, analyze),
        MaintenanceAction::Reindex => format!("REINDEX TABLE {target}"),
        MaintenanceAction::Truncate {
            restart_identity,
            cascade,
        } => truncate(&target, restart_identity, cascade),
    };
    Ok(Script {
        sql: format!("{SCRIPT_NOTICE}\n{statement};\n"),
        notes: Vec::new(),
    })
}

fn vacuum(target: &str, full: bool, analyze: bool) -> String {
    let options: Vec<&str> = [(full, "FULL"), (analyze, "ANALYZE")]
        .into_iter()
        .filter_map(|(on, word)| on.then_some(word))
        .collect();
    if options.is_empty() {
        return format!("VACUUM {target}");
    }
    format!("VACUUM ({}) {target}", options.join(", "))
}

fn truncate(target: &str, restart_identity: bool, cascade: bool) -> String {
    let mut sql = format!("TRUNCATE TABLE {target}");
    if restart_identity {
        sql.push_str(" RESTART IDENTITY");
    }
    if cascade {
        sql.push_str(" CASCADE");
    }
    sql
}

/// COMMIT PREPARED / ROLLBACK PREPARED for one global transaction id, quoted as a literal.
///
/// ```
/// use mamutesql_core::maintenance::prepared_script;
/// assert!(prepared_script("it's", false).unwrap().sql.ends_with("ROLLBACK PREPARED 'it''s';\n"));
/// ```
pub fn prepared_script(gid: &str, commit: bool) -> Result<Script, String> {
    if gid.is_empty() {
        return Err("prepared transaction id is empty; expected its gid".into());
    }
    let verb = if commit { "COMMIT" } else { "ROLLBACK" };
    Ok(Script {
        sql: format!("{SCRIPT_NOTICE}\n{verb} PREPARED {};\n", quote_literal(gid)),
        notes: vec!["Run it outside a transaction block; it applies to the whole instance.".into()],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sql(action: MaintenanceAction, kind: ObjectKind) -> String {
        maintenance_script(&action, "s", "t", kind).unwrap().sql
    }

    #[test]
    fn each_action_renders_one_quoted_statement() {
        let table = ObjectKind::Table;
        assert!(sql(MaintenanceAction::Reindex, table).ends_with("REINDEX TABLE \"s\".\"t\";\n"));
        let plain = MaintenanceAction::Vacuum {
            full: false,
            analyze: false,
        };
        assert!(sql(plain, table).ends_with("VACUUM \"s\".\"t\";\n"));
        let both = MaintenanceAction::Vacuum {
            full: true,
            analyze: true,
        };
        assert!(sql(both, table).ends_with("VACUUM (FULL, ANALYZE) \"s\".\"t\";\n"));
        let wipe = MaintenanceAction::Truncate {
            restart_identity: true,
            cascade: true,
        };
        assert!(
            sql(wipe, table).ends_with("TRUNCATE TABLE \"s\".\"t\" RESTART IDENTITY CASCADE;\n")
        );
    }

    #[test]
    fn kinds_that_do_not_apply_are_refused_naming_the_object() {
        let wipe = MaintenanceAction::Truncate {
            restart_identity: false,
            cascade: false,
        };
        let error = maintenance_script(&wipe, "s", "v", ObjectKind::View).unwrap_err();
        assert!(error.contains("s.v") && error.contains("View"));
        assert!(maintenance_script(
            &MaintenanceAction::Analyze,
            "s",
            "m",
            ObjectKind::MaterializedView
        )
        .is_ok());
        assert!(
            maintenance_script(&MaintenanceAction::Analyze, "s", "f", ObjectKind::Function)
                .is_err()
        );
    }

    #[test]
    fn truncate_scripts_trip_the_dangerous_statement_guard() {
        let wipe = MaintenanceAction::Truncate {
            restart_identity: false,
            cascade: false,
        };
        let script = sql(wipe, ObjectKind::Table);
        assert!(!crate::safety::find_risks(&script).is_empty());
    }

    #[test]
    fn prepared_scripts_quote_the_gid_and_refuse_an_empty_one() {
        let sql = prepared_script("a'b", true).unwrap().sql;
        assert!(sql.ends_with("COMMIT PREPARED 'a''b';\n"));
        assert!(prepared_script("", true).unwrap_err().contains("empty"));
    }

    #[test]
    fn json_shape_from_the_ui_deserializes() {
        let action: MaintenanceAction =
            serde_json::from_str(r#"{"kind":"vacuum","full":true,"analyze":false}"#).unwrap();
        assert_eq!(
            action,
            MaintenanceAction::Vacuum {
                full: true,
                analyze: false
            }
        );
    }
}
