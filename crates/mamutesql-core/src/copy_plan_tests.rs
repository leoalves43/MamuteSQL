use super::*;
use crate::ddl::{Identity, IndexDef};

const ALL: CopyOptions = CopyOptions {
    include_data: true,
    include_keys: true,
    include_foreign_keys: true,
};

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

fn constraint(name: &str, definition: &str, is_foreign_key: bool) -> ConstraintDef {
    ConstraintDef {
        name: name.into(),
        definition: definition.into(),
        is_foreign_key,
    }
}

fn customers() -> TableDef {
    TableDef {
        schema: "shop".into(),
        name: "customers".into(),
        columns: vec![column("id", "integer"), column("name", "text")],
        constraints: vec![constraint("customers_pkey", "PRIMARY KEY (id)", false)],
        indexes: vec![],
    }
}

fn orders() -> TableDef {
    let mut serial = column("id", "integer");
    serial.default = Some("nextval('orders_id_seq'::regclass)".into());
    let mut total = column("total", "numeric");
    total.generated = Some("1".into());
    TableDef {
        schema: "shop".into(),
        name: "orders".into(),
        columns: vec![serial, column("customer", "integer"), total],
        constraints: vec![
            constraint("orders_pkey", "PRIMARY KEY (id)", false),
            constraint(
                "orders_customer_fkey",
                "FOREIGN KEY (customer) REFERENCES customers(id)",
                true,
            ),
            constraint(
                "orders_audit_fkey",
                "FOREIGN KEY (customer) REFERENCES audit.log(id)",
                true,
            ),
            constraint("orders_total_check", "CHECK (customer > 0)", false),
        ],
        indexes: vec![IndexDef {
            name: "orders_customer_idx".into(),
            definition: "CREATE INDEX orders_customer_idx ON orders USING btree (customer)".into(),
        }],
    }
}

fn choice(source: &str, target: &str) -> CopyChoice {
    CopyChoice {
        source: source.into(),
        target: target.into(),
    }
}

fn plan(choices: &[CopyChoice], existing: &[&str], options: CopyOptions) -> CopyPlan {
    let existing = existing.iter().map(|name| name.to_string()).collect();
    plan_copy(
        &[customers(), orders()],
        choices,
        "stage",
        &existing,
        options,
    )
    .unwrap()
}

fn joined(statements: &[String]) -> String {
    statements.join(";\n")
}

#[test]
fn tables_are_created_in_the_target_and_foreign_keys_wait_for_the_rows() {
    let result = plan(
        &[choice("customers", "customers"), choice("orders", "orders")],
        &[],
        ALL,
    );
    let before = joined(&result.before_data);
    assert!(before.contains("CREATE TABLE \"stage\".\"customers\""));
    assert!(before.contains("PRIMARY KEY (id)"));
    assert!(!before.contains("FOREIGN KEY"));
    let after = joined(&result.after_data);
    assert!(after.contains("CREATE INDEX \"orders_customer_idx\""));
    assert!(after.contains("FOREIGN KEY (customer) REFERENCES \"customers\"(id)"));
}

#[test]
fn a_foreign_key_follows_the_renamed_table() {
    let result = plan(
        &[choice("customers", "clients"), choice("orders", "orders")],
        &[],
        ALL,
    );
    assert!(joined(&result.after_data).contains("REFERENCES \"clients\"(id)"));
}

#[test]
fn foreign_keys_to_tables_not_copied_are_left_out_with_a_note() {
    let result = plan(&[choice("orders", "orders")], &[], ALL);
    let after = joined(&result.after_data);
    assert!(!after.contains("FOREIGN KEY"));
    assert!(result
        .notes
        .iter()
        .any(|n| n.contains("orders_customer_fkey") && n.contains("customers")));
    assert!(result
        .notes
        .iter()
        .any(|n| n.contains("orders_audit_fkey") && n.contains("log")));
}

#[test]
fn an_existing_table_is_a_conflict_and_nothing_is_written_for_it() {
    let result = plan(
        &[choice("customers", "customers"), choice("orders", "orders")],
        &["customers"],
        ALL,
    );
    assert!(result.tables[0].conflict && !result.tables[1].conflict);
    assert!(!joined(&result.before_data).contains("customers"));
    assert!(result
        .notes
        .iter()
        .any(|n| n.contains("customers already exists")));
    assert!(!joined(&result.after_data).contains("REFERENCES \"customers\""));
}

#[test]
fn without_keys_there_are_only_checks_and_no_foreign_keys() {
    let options = CopyOptions {
        include_keys: false,
        ..ALL
    };
    let result = plan(&[choice("orders", "orders")], &[], options);
    let before = joined(&result.before_data);
    assert!(!before.contains("PRIMARY KEY") && before.contains("CHECK (customer > 0)"));
    assert!(!joined(&result.after_data).contains("INDEX"));
}

#[test]
fn a_serial_column_gets_its_own_sequence_that_continues_after_the_rows() {
    let result = plan(&[choice("orders", "orders_copy")], &[], ALL);
    let before = joined(&result.before_data);
    assert!(before.starts_with("CREATE SEQUENCE \"orders_copy_id_seq\""));
    assert!(before.contains("DEFAULT nextval('\"orders_copy_id_seq\"'::regclass)"));
    assert!(before.contains("OWNED BY \"stage\".\"orders_copy\".\"id\""));
    let after = joined(&result.after_data);
    assert!(after.contains("setval('\"orders_copy_id_seq\"', coalesce(max(\"id\"), 0) + 1, false)"));
}

#[test]
fn without_data_no_sequence_is_moved() {
    let options = CopyOptions {
        include_data: false,
        ..ALL
    };
    let result = plan(&[choice("orders", "orders")], &[], options);
    assert!(!joined(&result.after_data).contains("setval"));
}

#[test]
fn identity_columns_continue_too_and_generated_columns_are_not_copied() {
    let mut table = customers();
    table.columns[0].identity = Some(Identity::Always);
    let result = plan_copy(
        &[table, orders()],
        &[choice("customers", "customers"), choice("orders", "orders")],
        "stage",
        &HashSet::new(),
        ALL,
    )
    .unwrap();
    assert!(joined(&result.after_data).contains("pg_get_serial_sequence"));
    assert_eq!(result.tables[1].columns, ["id", "customer"]);
}

#[test]
fn bad_choices_are_refused_with_their_value() {
    let existing = HashSet::new();
    let sources = [customers()];
    let unknown = plan_copy(&sources, &[choice("nope", "x")], "s", &existing, ALL).unwrap_err();
    assert!(unknown.contains("\"nope\""));
    let twice = plan_copy(
        &sources,
        &[choice("customers", "a"), choice("customers", "a")],
        "s",
        &existing,
        ALL,
    );
    assert!(twice.unwrap_err().contains("\"a\""));
    assert!(plan_copy(&sources, &[choice("customers", " ")], "s", &existing, ALL).is_err());
}

#[test]
fn references_are_read_with_quotes_and_schemas() {
    let found = parse_reference("FOREIGN KEY (a) REFERENCES \"My S\".\"Or\"\"d\"(id)").unwrap();
    assert_eq!(found.schema.as_deref(), Some("My S"));
    assert_eq!(found.name, "Or\"d");
    let bare = parse_reference("FOREIGN KEY (a) REFERENCES orders(id) ON DELETE CASCADE").unwrap();
    assert_eq!((bare.schema, bare.name.as_str()), (None, "orders"));
    assert!(parse_reference("CHECK (a > 0)").is_none());
}

#[test]
fn the_script_reads_in_run_order() {
    let result = plan(&[choice("customers", "customers")], &[], ALL);
    let sql = result.script("stage", true);
    assert!(sql.starts_with("SET search_path TO \"stage\";"));
    assert!(sql.find("CREATE TABLE").unwrap() < sql.find("rows of each table").unwrap());
    assert!(!result.script("stage", false).contains("rows of each table"));
}
