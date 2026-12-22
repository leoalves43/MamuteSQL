use super::*;
use crate::ddl::{ColumnDef, ConstraintDef, IndexDef};
use crate::schema_snapshot::{RoutineDef, SequenceDef, TriggerDef, ViewDef};

fn column(name: &str, type_name: &str) -> ColumnDef {
    ColumnDef {
        name: name.into(),
        type_name: type_name.into(),
        not_null: false,
        default: None,
        identity: None,
        generated: None,
    }
}

fn table(name: &str, columns: Vec<ColumnDef>) -> TableDef {
    TableDef {
        schema: "s".into(),
        name: name.into(),
        columns,
        constraints: vec![],
        indexes: vec![],
    }
}

fn snapshot(schema: &str, tables: Vec<TableDef>) -> SchemaSnapshot {
    SchemaSnapshot {
        schema: schema.into(),
        tables,
        triggers: vec![],
        views: vec![],
        routines: vec![],
        sequences: vec![],
    }
}

fn people() -> TableDef {
    table(
        "people",
        vec![column("id", "integer"), column("name", "text")],
    )
}

fn sql_of(difference: &Difference) -> Vec<&str> {
    difference
        .statements
        .iter()
        .map(|s| s.sql.as_str())
        .collect()
}

#[test]
fn identical_schemas_have_no_differences() {
    let one = snapshot("a", vec![people()]);
    let two = snapshot("b", vec![people()]);
    assert!(diff_schemas(&one, &two).unwrap().is_empty());
}

#[test]
fn a_table_only_in_the_source_is_created_with_its_parts_once() {
    let mut new = people();
    new.indexes.push(IndexDef {
        name: "people_name".into(),
        definition: "CREATE INDEX people_name ON people USING btree (name)".into(),
    });
    let found = diff_schemas(&snapshot("a", vec![new]), &snapshot("b", vec![])).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, DiffKind::Table);
    assert_eq!(found[0].change, Change::OnlyInSource);
    assert!(found[0].statements[0]
        .sql
        .starts_with("CREATE TABLE \"b\".\"people\""));
    assert_eq!(found[0].statements[1].phase, Phase::AddIndex);
}

#[test]
fn a_table_only_in_the_target_is_a_destructive_drop_without_its_children() {
    let found = diff_schemas(&snapshot("a", vec![]), &snapshot("b", vec![people()])).unwrap();
    assert_eq!(found.len(), 1);
    assert!(found[0].destructive);
    assert_eq!(sql_of(&found[0]), ["DROP TABLE \"people\""]);
}

#[test]
fn columns_added_dropped_and_changed_are_told_apart() {
    let source = table(
        "people",
        vec![column("id", "bigint"), column("email", "text")],
    );
    let found = diff_schemas(&snapshot("a", vec![source]), &snapshot("b", vec![people()])).unwrap();
    let by_name = |name: &str| found.iter().find(|d| d.name == name).unwrap();
    assert_eq!(by_name("email").change, Change::OnlyInSource);
    assert_eq!(by_name("name").change, Change::OnlyInTarget);
    assert!(by_name("name").destructive);
    assert_eq!(by_name("id").change, Change::Different);
    assert!(sql_of(by_name("id"))[0].contains("TYPE bigint"));
}

#[test]
fn a_changed_constraint_is_dropped_and_added_again() {
    let constraint = |definition: &str| ConstraintDef {
        name: "age_ok".into(),
        definition: definition.into(),
        is_foreign_key: false,
    };
    let (mut source, mut target) = (people(), people());
    source.constraints.push(constraint("CHECK (id > 0)"));
    target.constraints.push(constraint("CHECK (id > 1)"));
    let found = diff_schemas(&snapshot("a", vec![source]), &snapshot("b", vec![target])).unwrap();
    assert_eq!(found.len(), 1);
    let phases: Vec<Phase> = found[0].statements.iter().map(|s| s.phase).collect();
    assert_eq!(phases, [Phase::DropConstraint, Phase::AddConstraint]);
}

#[test]
fn views_and_functions_are_replaced_in_one_statement() {
    let view = |body: &str| ViewDef {
        name: "v".into(),
        materialized: false,
        body: body.into(),
    };
    let routine = |text: &str| RoutineDef {
        name: "f".into(),
        arguments: "integer".into(),
        is_procedure: false,
        definition: text.into(),
    };
    let mut source = snapshot("a", vec![]);
    let mut target = snapshot("b", vec![]);
    source.views.push(view("SELECT 1"));
    target.views.push(view("SELECT 2"));
    source
        .routines
        .push(routine("CREATE OR REPLACE FUNCTION f(integer) new"));
    target
        .routines
        .push(routine("CREATE OR REPLACE FUNCTION f(integer) old"));
    let found = diff_schemas(&source, &target).unwrap();
    assert_eq!(found.len(), 2);
    assert!(found
        .iter()
        .all(|d| d.statements.len() == 1 && !d.destructive));
}

#[test]
fn a_trigger_on_a_table_that_goes_away_is_not_listed() {
    let mut target = snapshot("b", vec![people()]);
    target.triggers.push(TriggerDef {
        table: "people".into(),
        name: "audit".into(),
        definition: "CREATE TRIGGER audit".into(),
    });
    let found = diff_schemas(&snapshot("a", vec![]), &target).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].kind, DiffKind::Table);
}

#[test]
fn sequences_with_other_settings_are_altered() {
    let options = |step: i64| {
        Some(crate::schema_snapshot::SequenceOptions {
            data_type: "bigint".into(),
            start: 1,
            minimum: 1,
            maximum: 100,
            increment: step,
            cycle: false,
        })
    };
    let (mut source, mut target) = (snapshot("a", vec![]), snapshot("b", vec![]));
    source.sequences.push(SequenceDef {
        name: "n".into(),
        options: options(1),
    });
    target.sequences.push(SequenceDef {
        name: "n".into(),
        options: options(5),
    });
    let found = diff_schemas(&source, &target).unwrap();
    assert!(sql_of(&found[0])[0].starts_with("ALTER SEQUENCE \"n\""));
}
