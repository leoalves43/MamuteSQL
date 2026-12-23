//! Needs a live server. Run via `scripts/test-integration.sh` (Docker, PG 9.6 and 17).
use mamutesql_core::connection::SslMode;
use mamutesql_core::driver::{CatalogObject, ConnectionParams, ObjectKind};
use mamutesql_core::import_plan::ImportPlan;
use mamutesql_core::result_filter::{filtered_sql, ResultFilter};
use mamutesql_core::row_edit::{
    delete_statement, insert_statement, update_statement, CellChange, ColumnValue, RowDelete,
    RowEdit,
};
use mamutesql_core::table_data::table_data;
use mamutesql_pg::{PgSession, RowStatement};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

fn docker_params() -> ConnectionParams {
    let port = std::env::var("MAMUTESQL_TEST_PG_PORT")
        .expect("set MAMUTESQL_TEST_PG_PORT (use scripts/test-integration.sh)");
    ConnectionParams {
        host: "127.0.0.1".into(),
        port: port
            .parse()
            .expect("MAMUTESQL_TEST_PG_PORT must be a number like 55496"),
        database: "postgres".into(),
        user: "postgres".into(),
        password: "mamutesql".into(),
        ssl_mode: SslMode::Prefer,
    }
}

/// Each test owns its schema: the tests run in parallel against one server.
fn fixture(schema: &str) -> String {
    format!(
        "drop schema if exists {schema} cascade; create schema {schema}; \
         create table {schema}.people(id int primary key, name text); \
         create view {schema}.v as select * from {schema}.people; create sequence {schema}.sq; \
         create function {schema}.f() returns int language sql as 'select 1'; \
         insert into {schema}.people values (1, 'ana'), (2, null)"
    )
}

fn has(objects: &[CatalogObject], name: &str, kind: ObjectKind) -> bool {
    objects
        .iter()
        .any(|object| object.name == name && object.kind == kind)
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn catalog_listing_and_queries() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session.run(&fixture("t4_catalog")).await.unwrap();
    assert!(session
        .list_databases()
        .await
        .unwrap()
        .contains(&"postgres".to_string()));
    assert!(session
        .list_schemas()
        .await
        .unwrap()
        .contains(&"t4_catalog".to_string()));
    let objects = session.list_objects("t4_catalog").await.unwrap();
    assert!(has(&objects, "people", ObjectKind::Table) && has(&objects, "v", ObjectKind::View));
    assert!(has(&objects, "sq", ObjectKind::Sequence) && has(&objects, "f", ObjectKind::Function));
    if session.version().has_procedures() {
        session
            .run("create procedure t4_catalog.p() language sql as 'select 1'")
            .await
            .unwrap();
        assert!(has(
            &session.list_objects("t4_catalog").await.unwrap(),
            "p",
            ObjectKind::Procedure
        ));
    }
    let sets = session
        .run("select id, name from t4_catalog.people order by id; select 7")
        .await
        .unwrap();
    assert_eq!(sets.len(), 2);
    assert_eq!(sets[0].columns, vec!["id", "name"]);
    assert_eq!(sets[0].rows[1], vec![Some("2".to_string()), None]);
    assert_eq!(sets[1].rows[0], vec![Some("7".to_string())]);
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn search_path_switches_and_columns_feed_autocomplete() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session.run(&fixture("t4_path")).await.unwrap();
    session
        .set_search_path(&["t4_path".to_string(), "public".to_string()])
        .await
        .unwrap();
    assert_eq!(
        session.search_path().await.unwrap(),
        vec!["t4_path", "public"]
    );
    let sets = session
        .run("select name from people where id = 1")
        .await
        .unwrap();
    assert_eq!(
        sets[0].rows[0],
        vec![Some("ana".to_string())],
        "unqualified name must resolve via the new path"
    );
    let tables = session
        .list_columns(&["t4_path".to_string()])
        .await
        .unwrap();
    let people = tables
        .iter()
        .find(|table| table.name == "people")
        .expect("people listed");
    assert_eq!(people.columns, vec!["id", "name"]);
    session.set_search_path(&[]).await.unwrap();
    assert!(session
        .search_path()
        .await
        .unwrap()
        .contains(&"public".to_string()));
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn read_only_sessions_refuse_writes_but_still_read() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session.run(&fixture("t4_ro")).await.unwrap();
    session.set_read_only().await.unwrap();
    let refused = session
        .run("insert into t4_ro.people values (9, 'x')")
        .await
        .unwrap_err()
        .to_string();
    assert!(refused.contains("read-only"), "got: {refused}");
    assert_eq!(
        session
            .run("select count(*) from t4_ro.people")
            .await
            .unwrap()[0]
            .rows[0],
        vec![Some("2".to_string())]
    );
}

/// Views and foreign keys form the graph; both directions, depth order, and cycles terminate.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn dependency_tree_walks_views_and_foreign_keys_both_ways() {
    use mamutesql_core::driver::DependencyDirection::{DependsOn, UsedBy};
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session
        .run(
            "drop schema if exists t23_dep cascade; create schema t23_dep; \
             create table t23_dep.a(id int primary key); \
             create table t23_dep.b(a_id int references t23_dep.a(id)); \
             create view t23_dep.v1 as select * from t23_dep.a; \
             create view t23_dep.v2 as select * from t23_dep.v1; \
             create table t23_dep.c1(id int primary key, other int); \
             create table t23_dep.c2(id int primary key, c1_id int references t23_dep.c1(id)); \
             alter table t23_dep.c1 add foreign key (other) references t23_dep.c2(id)",
        )
        .await
        .unwrap();
    let used = session
        .dependency_tree("t23_dep", "a", UsedBy, 4)
        .await
        .unwrap();
    let shown: Vec<(&str, i32)> = used.iter().map(|n| (n.name.as_str(), n.depth)).collect();
    assert_eq!(shown, [("b", 1), ("v1", 1), ("v2", 2)]);
    let needs = session
        .dependency_tree("t23_dep", "v2", DependsOn, 4)
        .await
        .unwrap();
    let shown: Vec<(&str, i32)> = needs.iter().map(|n| (n.name.as_str(), n.depth)).collect();
    assert_eq!(shown, [("v1", 1), ("a", 2)]);
    // c1 <-> c2 reference each other: the walk must stop instead of looping.
    let cycle = session
        .dependency_tree("t23_dep", "c1", UsedBy, 6)
        .await
        .unwrap();
    assert!(cycle.len() <= 2, "cycle was not cut: {cycle:?}");
    let missing = session
        .dependency_tree("t23_dep", "nope", UsedBy, 2)
        .await
        .unwrap_err();
    assert!(missing.to_string().contains("t23_dep"), "{missing}");
}

/// Every maintenance script must be accepted by the server as a single statement.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn maintenance_scripts_run_on_the_server() {
    use mamutesql_core::maintenance::{maintenance_script, MaintenanceAction as Action};
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session.run(&fixture("t24_maint")).await.unwrap();
    let actions = [
        Action::Analyze,
        Action::Vacuum {
            full: false,
            analyze: true,
        },
        Action::Vacuum {
            full: true,
            analyze: false,
        },
        Action::Reindex,
        Action::Truncate {
            restart_identity: true,
            cascade: true,
        },
    ];
    for action in actions {
        let script = maintenance_script(&action, "t24_maint", "people", ObjectKind::Table).unwrap();
        session
            .run(&script.sql)
            .await
            .unwrap_or_else(|e| panic!("{action:?}: {e}"));
    }
    let left = session
        .run("select count(*) from t24_maint.people")
        .await
        .unwrap();
    assert_eq!(
        left[0].rows[0][0].as_deref(),
        Some("0"),
        "truncate must have emptied the table"
    );
}

/// Roles list with flags and memberships; privileges reflect real GRANT/REVOKE scripts.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn roles_and_privileges_round_trip_through_generated_scripts() {
    use mamutesql_core::roles::{
        grant_script, role_script, GrantRequest, Privilege, RoleDef, RoleOperation,
    };
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session
        .run(
            "drop schema if exists t25_roles cascade; create schema t25_roles; \
             create table t25_roles.people(id int); \
             drop role if exists t25_reader; drop role if exists t25_group",
        )
        .await
        .unwrap();
    let make = |name: &str, login: bool| RoleDef {
        name: name.into(),
        can_login: login,
        superuser: false,
        create_db: false,
        create_role: false,
        member_of: vec![],
    };
    for role in [make("t25_group", false), make("t25_reader", true)] {
        let script = role_script(&RoleOperation::Create { role }).unwrap();
        session.run(&script.sql).await.unwrap();
    }
    let membership = RoleOperation::Membership {
        role: "t25_group".into(),
        member: "t25_reader".into(),
        grant: true,
    };
    session
        .run(&role_script(&membership).unwrap().sql)
        .await
        .unwrap();
    let roles = session.list_roles().await.unwrap();
    let reader = roles
        .iter()
        .find(|r| r.name == "t25_reader")
        .expect("reader listed");
    assert!(
        reader.can_login && reader.member_of == ["t25_group"],
        "{reader:?}"
    );
    let grant = GrantRequest {
        schema: "t25_roles".into(),
        name: "people".into(),
        kind: ObjectKind::Table,
        grantee: Some("t25_reader".into()),
        privileges: vec![Privilege::Select, Privilege::Insert],
        grant: true,
    };
    session
        .run(&grant_script(&grant).unwrap().sql)
        .await
        .unwrap();
    let held = session
        .object_privileges("t25_roles", "people")
        .await
        .unwrap();
    assert!(held
        .iter()
        .any(|g| g.grantee == "t25_reader" && g.privilege == "SELECT"));
    let revoke = GrantRequest {
        privileges: vec![Privilege::Insert],
        grant: false,
        ..grant
    };
    session
        .run(&grant_script(&revoke).unwrap().sql)
        .await
        .unwrap();
    let held = session
        .object_privileges("t25_roles", "people")
        .await
        .unwrap();
    assert!(!held
        .iter()
        .any(|g| g.grantee == "t25_reader" && g.privilege == "INSERT"));
    assert!(held
        .iter()
        .any(|g| g.grantee == "t25_reader" && g.privilege == "SELECT"));
    assert!(session
        .object_privileges("t25_roles", "nope")
        .await
        .is_err());
    session
        .run("drop schema t25_roles cascade; drop role t25_reader; drop role t25_group")
        .await
        .unwrap();
}

/// A second connection holds a lock; the activity view shows the blocker and the signal ends it.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn activity_shows_blockers_and_terminate_ends_them() {
    let admin = PgSession::connect(&docker_params()).await.unwrap();
    let holder = PgSession::connect(&docker_params()).await.unwrap();
    admin
        .run("drop table if exists t26_lock; create table t26_lock(id int)")
        .await
        .unwrap();
    holder
        .run("begin; lock table t26_lock in access exclusive mode")
        .await
        .unwrap();
    let holder_pid = pid_of(&holder).await;
    let waiter = PgSession::connect(&docker_params()).await.unwrap();
    let waiter_pid = pid_of(&waiter).await;
    let pending = tokio::spawn(async move { waiter.run("select * from t26_lock").await });
    let seen = wait_until_blocked(&admin, waiter_pid).await;
    assert_eq!(seen.blocked_by, [holder_pid], "{seen:?}");
    assert!(admin.signal_backend(holder_pid, true).await.unwrap());
    pending.await.unwrap().unwrap();
    assert!(
        !admin.signal_backend(i32::MAX, false).await.unwrap(),
        "unknown pid signals nothing"
    );
    assert!(admin.list_prepared_transactions().await.is_ok());
}

async fn pid_of(session: &PgSession) -> i32 {
    let result = session.run("select pg_backend_pid()").await.unwrap();
    result[0].rows[0][0].as_deref().unwrap().parse().unwrap()
}

async fn wait_until_blocked(
    admin: &PgSession,
    pid: i32,
) -> mamutesql_core::driver::BackendActivity {
    for _ in 0..50 {
        let all = admin.list_activity().await.unwrap();
        if let Some(found) = all
            .into_iter()
            .find(|a| a.pid == pid && !a.blocked_by.is_empty())
        {
            return found;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("backend {pid} never showed as blocked");
}

/// The BLOB viewer decodes bytea from its text form, so the driver must hand it out as `\x…` hex.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn bytea_cells_arrive_as_backslash_x_hex() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    let result = session
        .run("select '\\x89504e47'::bytea, 'abc'::bytea")
        .await
        .unwrap();
    assert_eq!(result[0].rows[0][0].as_deref(), Some("\\x89504e47"));
    assert_eq!(result[0].rows[0][1].as_deref(), Some("\\x616263"));
}

/// Search finds objects and columns across schemas, treats `_` literally and respects the limit.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn metadata_search_finds_objects_and_columns_with_literal_wildcards() {
    use mamutesql_core::driver::MetadataHit;
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session
        .run(
            "drop schema if exists t22_search cascade; create schema t22_search; \
             create table t22_search.people(id int, full_name text); \
             create table t22_search.a_b(x int); create table t22_search.axb(x int); \
             create function t22_search.full_finder() returns int language sql as 'select 1'",
        )
        .await
        .unwrap();
    let hits = session.search_metadata("full_", 50).await.unwrap();
    let ours = |hit: &&MetadataHit| hit.schema == "t22_search";
    let ours: Vec<&MetadataHit> = hits.iter().filter(ours).collect();
    assert!(ours
        .iter()
        .any(|h| h.name == "people" && h.column.as_deref() == Some("full_name")));
    assert!(ours
        .iter()
        .any(|h| h.name == "full_finder" && h.kind == ObjectKind::Function));
    let literal = session.search_metadata("a_b", 50).await.unwrap();
    let names: Vec<&str> = literal
        .iter()
        .filter(|h| h.schema == "t22_search")
        .map(|h| h.name.as_str())
        .collect();
    assert_eq!(names, ["a_b"], "underscore must not act as a wildcard");
    assert_eq!(session.search_metadata("t", 3).await.unwrap().len(), 3);
}

/// Each new kind is listed, its script runs, and recreating from it reproduces the same script.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn sequences_and_types_round_trip_through_their_ddl() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session
        .run(
            "drop schema if exists t20_types cascade; create schema t20_types; \
             create sequence t20_types.sq increment by 5 start 10 minvalue 10 maxvalue 1000 cache 3 cycle; \
             create domain t20_types.posint as integer not null default 1 check (value > 0); \
             create type t20_types.mood as enum ('sad', 'it''s ok'); \
             create type t20_types.pt as (x integer, y text)",
        )
        .await
        .unwrap();
    let objects = session.list_objects("t20_types").await.unwrap();
    assert!(has(&objects, "sq", ObjectKind::Sequence));
    assert!(has(&objects, "posint", ObjectKind::Domain));
    assert!(has(&objects, "mood", ObjectKind::EnumType));
    assert!(has(&objects, "pt", ObjectKind::CompositeType));
    assert_eq!(
        objects.len(),
        4,
        "array and row types must not leak: {objects:?}"
    );
    let cases = [
        ("sq", ObjectKind::Sequence, "drop sequence t20_types.sq"),
        ("posint", ObjectKind::Domain, "drop domain t20_types.posint"),
        ("mood", ObjectKind::EnumType, "drop type t20_types.mood"),
        ("pt", ObjectKind::CompositeType, "drop type t20_types.pt"),
    ];
    for (name, kind, drop) in cases {
        let first = session.object_ddl("t20_types", name, kind).await.unwrap();
        session.run(drop).await.unwrap();
        session.run(&first.sql).await.unwrap();
        let second = session.object_ddl("t20_types", name, kind).await.unwrap();
        assert_eq!(first.sql, second.sql, "{name} did not round-trip");
    }
}

/// The generated ALTER script must really run, and re-reading the catalog must show the edit.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn alter_script_applies_the_table_edit() {
    use mamutesql_core::alter::{alter_script, ColumnEdit, TableEdit};
    use mamutesql_core::ddl::{ColumnDef, IndexDef};
    let session = PgSession::connect(&docker_params()).await.unwrap();
    // No view here: Postgres refuses a type change while a view depends on the column.
    session
        .run(
            "drop schema if exists t19_alter cascade; create schema t19_alter; \
             create table t19_alter.people(id int primary key, name text)",
        )
        .await
        .unwrap();
    let before = session
        .table_definition("t19_alter", "people")
        .await
        .unwrap();
    let mut columns: Vec<ColumnEdit> = before
        .columns
        .iter()
        .map(|c| ColumnEdit {
            original: Some(c.name.clone()),
            column: c.clone(),
        })
        .collect();
    columns[1].column.name = "full_name".into();
    columns[1].column.type_name = "character varying(80)".into();
    columns[1].column.not_null = false;
    columns[1].column.default = Some("'anon'::character varying".into());
    columns.push(ColumnEdit {
        original: None,
        column: ColumnDef {
            name: "age".into(),
            type_name: "integer".into(),
            not_null: false,
            default: None,
            identity: None,
            generated: None,
        },
    });
    let edit = TableEdit {
        name: "humans".into(),
        columns,
        constraints: before.constraints.clone(),
        indexes: vec![IndexDef {
            name: "humans_age_idx".into(),
            definition: "CREATE INDEX humans_age_idx ON t19_alter.people USING btree (age)".into(),
        }],
    };
    let script = alter_script(&before, &edit).unwrap();
    session.run(&script.sql).await.unwrap();
    let after = session
        .table_definition("t19_alter", "humans")
        .await
        .unwrap();
    let names: Vec<&str> = after.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["id", "full_name", "age"], "script:\n{}", script.sql);
    assert_eq!(after.columns[1].type_name, "character varying(80)");
    assert!(after.indexes.iter().any(|i| i.name == "humans_age_idx"));
    assert!(after
        .constraints
        .iter()
        .any(|c| c.definition.starts_with("PRIMARY KEY")));
}

/// The plan viewer (app/src/lib/planTree.ts) expects one text cell holding `[{"Plan": ...}]`.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn explain_json_arrives_as_one_text_cell() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    for options in ["FORMAT JSON", "ANALYZE, BUFFERS, FORMAT JSON"] {
        let sets = session
            .run(&format!("EXPLAIN ({options}) select 1"))
            .await
            .unwrap();
        let cell = sets[0].rows[0][0].as_deref().unwrap_or_default();
        assert!(
            cell.starts_with('[') && cell.contains("\"Plan\""),
            "{options}: {cell}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn server_errors_carry_the_server_message() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    let message = session
        .run("select * from table_that_does_not_exist")
        .await
        .unwrap_err()
        .to_string();
    assert!(message.contains("does not exist"), "got: {message}");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn wrong_password_is_reported_without_leaking_it() {
    let mut params = docker_params();
    params.password = "definitely-wrong".into();
    let message = PgSession::connect(&params)
        .await
        .err()
        .expect("must fail")
        .to_string();
    assert!(
        message.contains("password") && !message.contains("definitely-wrong"),
        "got: {message}"
    );
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn cancel_interrupts_a_running_statement() {
    let session = Arc::new(PgSession::connect(&docker_params()).await.unwrap());
    let running = Arc::clone(&session);
    let sleeper = tokio::spawn(async move { running.run("select pg_sleep(30)").await });
    tokio::time::sleep(Duration::from_millis(500)).await;
    session.cancel().await.unwrap();
    let message = sleeper.await.unwrap().unwrap_err().to_string();
    assert!(message.contains("cancel"), "got: {message}");
}

/// Read-only smoke test against the owner's real 9.6 server; never prints credentials.
/// `MAMUTESQL_EMBRAS_FILE="/path/BD Embras" cargo test -p mamutesql-pg -- --ignored embras`
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the private credentials file"]
async fn embras_server_smoke() {
    let path = std::env::var("MAMUTESQL_EMBRAS_FILE")
        .expect("set MAMUTESQL_EMBRAS_FILE to the credentials file");
    let params = params_from_key_value_file(&std::fs::read_to_string(path).unwrap());
    let session = PgSession::connect(&params).await.unwrap();
    assert!(session.version().is_supported());
    let schemas = session.list_schemas().await.unwrap();
    assert!(!schemas.is_empty());
    let objects = session.list_objects(&schemas[0]).await.unwrap();
    println!(
        "embras: PG {} schemas={} first-schema objects={}",
        session.version().0,
        schemas.len(),
        objects.len()
    );
}

fn params_from_key_value_file(text: &str) -> ConnectionParams {
    let value = |key: &str| {
        let line = text
            .lines()
            .find(|line| line.trim_start().starts_with(key))
            .expect("missing key in credentials file");
        line.split_once('=')
            .expect("line must look like KEY = value")
            .1
            .trim()
            .to_string()
    };
    let server = value("SERVER");
    let (host, port) = server
        .split_once(':')
        .expect("SERVER must look like host:port");
    ConnectionParams {
        host: host.into(),
        port: port.parse().expect("port must be a number"),
        database: value("DB"),
        user: value("USER"),
        password: value("PASS"),
        ssl_mode: SslMode::Prefer,
    }
}

/// A table with every feature the DDL builder handles on 9.6: serial, pk, unique, check, fk, index.
const DDL_FIXTURE: &str = "drop schema if exists {s} cascade; create schema {s}; \
    create table {s}.people(id int primary key, name text not null); \
    create table {s}.orders(id serial primary key, owner_id int references {s}.people(id), \
        code varchar(10) not null default 'x', qty numeric(8,2) check (qty >= 0), unique (code, owner_id)); \
    create index orders_owner_idx on {s}.orders (owner_id); \
    insert into {s}.people values (1, 'ana'); \
    insert into {s}.orders(owner_id, code, qty) values (1, 'a', 1.5), (1, 'b', 2)";

fn ddl_fixture(schema: &str) -> String {
    DDL_FIXTURE.replace("{s}", schema)
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn table_ddl_reads_columns_constraints_and_indexes() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session.run(&ddl_fixture("t10_ddl")).await.unwrap();
    let sql = session
        .object_ddl("t10_ddl", "orders", ObjectKind::Table)
        .await
        .unwrap()
        .sql;
    assert!(
        sql.contains("\"code\" character varying(10) NOT NULL DEFAULT 'x'::character varying"),
        "{sql}"
    );
    assert!(sql.contains("\"qty\" numeric(8,2)"), "{sql}");
    assert!(
        sql.contains("PRIMARY KEY (id)")
            && sql.contains("UNIQUE (code, owner_id)")
            && sql.contains("CHECK (qty >= 0::numeric)"),
        "{sql}"
    );
    assert!(
        sql.contains("CREATE INDEX orders_owner_idx ON t10_ddl.orders USING btree (owner_id);"),
        "{sql}"
    );
    assert!(
        sql.contains("FOREIGN KEY (owner_id) REFERENCES t10_ddl.people(id)"),
        "{sql}"
    );
    assert_eq!(
        sql.matches("CREATE INDEX").count(),
        1,
        "constraint indexes are not listed twice: {sql}"
    );
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn duplicating_into_another_schema_copies_structure_and_data() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session.run(&ddl_fixture("t10_dup")).await.unwrap();
    session
        .run("drop schema if exists t10_dup_target cascade; create schema t10_dup_target")
        .await
        .unwrap();
    let options = mamutesql_core::ddl::DuplicateOptions {
        include_data: true,
        include_foreign_keys: true,
    };
    let script = session
        .duplicate_script(
            "t10_dup",
            "orders",
            "t10_dup_target",
            "orders_copy",
            options,
        )
        .await
        .unwrap();
    session
        .run(&script.sql)
        .await
        .unwrap_or_else(|error| panic!("{error}\n{}", script.sql));
    let counts = session
        .run("select count(*) from t10_dup_target.orders_copy")
        .await
        .unwrap();
    assert_eq!(counts[0].rows[0][0].as_deref(), Some("2"));
    // AC5: the copy's DDL equals the source's once names are normalised.
    let copy = session
        .object_ddl("t10_dup_target", "orders_copy", ObjectKind::Table)
        .await
        .unwrap()
        .sql;
    let source = session
        .object_ddl("t10_dup", "orders", ObjectKind::Table)
        .await
        .unwrap()
        .sql;
    // Only the source owns the serial sequence; the copy draws from it, and its script says so.
    assert!(source.contains("CREATE SEQUENCE") && !copy.contains("CREATE SEQUENCE"));
    assert_eq!(
        normalise(&copy),
        normalise(&without_owned_sequence(&source))
    );
    let again = session
        .run("insert into t10_dup_target.orders_copy(owner_id, code) values (1, 'z') returning id")
        .await
        .unwrap();
    assert_eq!(
        again[0].rows[0][0].as_deref(),
        Some("3"),
        "the original sequence continues"
    );
}

fn without_owned_sequence(sql: &str) -> String {
    let start = sql.find("CREATE SEQUENCE").unwrap_or(0);
    let end = sql.find("CREATE TABLE").unwrap_or(0);
    let kept = format!("{}{}", &sql[..start], &sql[end..]);
    let lines = kept.split_inclusive('\n');
    lines
        .filter(|line| !line.starts_with("ALTER SEQUENCE"))
        .collect()
}

/// Names differ by design between source and copy; everything else must match.
fn normalise(sql: &str) -> String {
    sql.replace("t10_dup_target", "S")
        .replace("t10_dup", "S")
        .replace("orders_copy", "T")
        .replace("orders", "T")
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn duplicate_in_the_same_schema_and_structure_only() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session.run(&ddl_fixture("t10_same")).await.unwrap();
    let options = mamutesql_core::ddl::DuplicateOptions {
        include_data: false,
        include_foreign_keys: false,
    };
    let script = session
        .duplicate_script("t10_same", "orders", "t10_same", "orders2", options)
        .await
        .unwrap();
    session
        .run(&script.sql)
        .await
        .unwrap_or_else(|error| panic!("{error}\n{}", script.sql));
    let counts = session
        .run("select count(*) from t10_same.orders2")
        .await
        .unwrap();
    assert_eq!(counts[0].rows[0][0].as_deref(), Some("0"));
    let clash = session
        .duplicate_script("t10_same", "orders", "t10_same", "orders", options)
        .await
        .unwrap_err();
    assert!(clash.to_string().contains("t10_same.orders"));
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn views_and_functions_have_ddl_and_missing_objects_are_named() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session.run(&fixture("t10_obj")).await.unwrap();
    let view = session
        .object_ddl("t10_obj", "v", ObjectKind::View)
        .await
        .unwrap()
        .sql;
    assert!(
        view.starts_with("CREATE OR REPLACE VIEW \"t10_obj\".\"v\" AS"),
        "{view}"
    );
    let function = session
        .object_ddl("t10_obj", "f", ObjectKind::Function)
        .await
        .unwrap()
        .sql;
    assert!(
        function.contains("CREATE OR REPLACE FUNCTION t10_obj.f()"),
        "{function}"
    );
    let missing = session
        .object_ddl("t10_obj", "nope", ObjectKind::Table)
        .await
        .unwrap_err();
    assert!(missing.to_string().contains("t10_obj.nope"));
    // Sequences gained DDL in T20; foreign tables are the kind that still has none.
    let sequence = session
        .object_ddl("t10_obj", "sq", ObjectKind::Sequence)
        .await
        .unwrap();
    assert!(sequence.sql.contains("CREATE SEQUENCE \"t10_obj\".\"sq\""));
    assert!(session
        .object_ddl("t10_obj", "sq", ObjectKind::ForeignTable)
        .await
        .is_err());
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn identity_and_generated_columns_survive_a_data_copy() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    if !session.version().has_generated_columns() {
        return; // 9.6 has neither; the version-aware column query is covered by the other tests
    }
    session.run("drop schema if exists t10_gen cascade; create schema t10_gen; \
        create table t10_gen.t(id int generated always as identity primary key, n int, d int generated always as (n * 2) stored); \
        insert into t10_gen.t(n) values (1), (2)").await.unwrap();
    let options = mamutesql_core::ddl::DuplicateOptions {
        include_data: true,
        include_foreign_keys: true,
    };
    let script = session
        .duplicate_script("t10_gen", "t", "t10_gen", "t2", options)
        .await
        .unwrap();
    session
        .run(&script.sql)
        .await
        .unwrap_or_else(|error| panic!("{error}\n{}", script.sql));
    let rows = session
        .run("select id, n, d from t10_gen.t2 order by id")
        .await
        .unwrap();
    assert_eq!(
        rows[0].rows[1],
        vec![Some("2".into()), Some("2".into()), Some("4".into())]
    );
    let next = session
        .run("insert into t10_gen.t2(n) values (9) returning id")
        .await
        .unwrap();
    assert_eq!(
        next[0].rows[0][0].as_deref(),
        Some("3"),
        "identity restarts after the copied rows"
    );
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn result_filter_runs_on_the_whole_result() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    let rows = |sql: &str, filter: &str| {
        let filter: ResultFilter = serde_json::from_str(filter).expect("filter JSON");
        filtered_sql(sql, &filter).expect("filterable")
    };
    // AC20: the match sits far past the 50k rows the grid keeps.
    let big = "select g as id, g::text || '' as label from generate_series(1, 60000) g order by g;";
    let sets = session
        .run(&rows(
            big,
            r#"{"condition":"(id = 59999 and label = '59999') or id = 2"}"#,
        ))
        .await
        .unwrap();
    let ids: Vec<_> = sets[0].rows.iter().map(|row| row[0].clone()).collect();
    assert_eq!(ids, vec![Some("2".to_string()), Some("59999".to_string())]);

    let typed = "select * from (values \
        (1, true, 1.50::numeric, 'o''x\\y'::text, '2026-12-16 10:00+00'::timestamptz, 0.1::float8), \
        (2, false, null, '', null, null)) as t(n, b, amount, note, at, ratio)";
    let shown = session.run(typed).await.unwrap().remove(0);
    for (index, column) in shown.columns.iter().enumerate() {
        // Ticking a value exactly as the grid shows it must find its row, whatever the type.
        let value = serde_json::to_string(shown.rows[0][index].as_deref().unwrap()).unwrap();
        let filter = format!(
            r#"{{"columns":[{{"column":"{column}","kind":"values","values":[{value}],"include_null":false}}]}}"#
        );
        let found = session.run(&rows(typed, &filter)).await.unwrap().remove(0);
        assert_eq!(found.rows.len(), 1, "{column} = {value}");
    }

    let custom = r#"{"columns":[{"column":"n","kind":"custom",
        "first":{"operator":">","value":"10"},"second":null}]}"#;
    let none = session.run(&rows(typed, custom)).await.unwrap().remove(0);
    assert!(none.rows.is_empty());
    assert_eq!(none.columns.len(), 6, "columns survive an empty result");
    let like = r#"{"columns":[{"column":"n","kind":"custom",
        "first":{"operator":"like","value":"1%"},"second":["or",{"operator":"=","value":"2"}]}]}"#;
    let both = session.run(&rows(typed, like)).await.unwrap().remove(0);
    assert_eq!(both.rows.len(), 2);
    assert!(session
        .run(&rows(typed, r#"{"condition":"nope = 1"}"#))
        .await
        .is_err());
}

/// Regression: two rows with one name broke the sidebar list (Svelte each_key_duplicate).
#[tokio::test]
#[ignore = "needs a Postgres server"]
async fn overloaded_functions_are_listed_and_found_once() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session
        .run(
            "drop schema if exists t29_overload cascade; create schema t29_overload; \
             create function t29_overload.total_t29(a int) returns int language sql as 'select a'; \
             create function t29_overload.total_t29(a text) returns text language sql as 'select a';",
        )
        .await
        .unwrap();
    let objects = session.list_objects("t29_overload").await.unwrap();
    assert_eq!(objects.len(), 1, "{objects:?}");
    let hits = session.search_metadata("total_t29", 10).await.unwrap();
    assert_eq!(hits.len(), 1, "{hits:?}");
    let ddl = session
        .object_ddl("t29_overload", "total_t29", ObjectKind::Function)
        .await
        .unwrap();
    assert_eq!(ddl.sql.matches("CREATE OR REPLACE FUNCTION").count(), 2);
}

fn plan_of(targets: &[&str], rows: &[&[Option<&str>]]) -> ImportPlan {
    ImportPlan {
        targets: targets.iter().map(|name| name.to_string()).collect(),
        rows: rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let values = row.iter().map(|value| value.map(str::to_string));
                (index as u64 + 2, values.collect())
            })
            .collect(),
        ..ImportPlan::default()
    }
}

#[tokio::test]
#[ignore = "needs a Postgres server"]
async fn import_is_all_or_nothing_and_names_the_file_line() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session
        .run(
            "drop schema if exists t30_import cascade; create schema t30_import; \
             create table t30_import.t(id serial primary key, n int not null, note text, \
             d date default '2000-01-01');",
        )
        .await
        .unwrap();
    let columns = session.import_columns("t30_import", "t").await.unwrap();
    let required: Vec<&str> = columns
        .iter()
        .filter(|column| column.required)
        .map(|column| column.name.as_str())
        .collect();
    assert_eq!(required, ["n"]);
    let go = AtomicBool::new(false);
    let good = plan_of(
        &["n", "note"],
        &[&[Some("1"), Some("a\tb\\\nc ção")], &[Some("2"), None]],
    );
    assert_eq!(
        session
            .import_rows("t30_import", "t", &good, &go)
            .await
            .unwrap(),
        2
    );
    let stored = session
        .run("select note from t30_import.t order by n")
        .await
        .unwrap();
    assert_eq!(stored[0].rows[0][0].as_deref(), Some("a\tb\\\nc ção"));
    assert_eq!(stored[0].rows[1][0], None);

    let bad = plan_of(&["n"], &[&[Some("3")], &[Some("x")]]);
    let error = session
        .import_rows("t30_import", "t", &bad, &go)
        .await
        .unwrap_err();
    assert!(error.reason.starts_with("file line 3:"), "{}", error.reason);
    assert!(
        error.reason.contains("column n") && !error.reason.contains("line 2"),
        "{}",
        error.reason
    );
    let stop = AtomicBool::new(true);
    let error = session
        .import_rows("t30_import", "t", &good, &stop)
        .await
        .unwrap_err();
    assert!(error.reason.contains("cancelled"), "{}", error.reason);
    let count = session
        .run("select count(*) from t30_import.t")
        .await
        .unwrap();
    assert_eq!(count[0].rows[0][0].as_deref(), Some("2"));
}

fn value(column: &str, value: Option<&str>) -> ColumnValue {
    ColumnValue {
        column: column.into(),
        value: value.map(str::to_string),
    }
}

#[tokio::test]
#[ignore = "needs a Postgres server"]
async fn result_columns_are_traced_to_their_table_and_key() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session
        .run(
            "drop schema if exists t31_info cascade; create schema t31_info; set search_path = t31_info; \
             create table t31_info.p(id int primary key, name text); \
             create table t31_info.u(code text not null unique, note text); \
             create table t31_info.k(a int, b text); create view t31_info.v as select * from t31_info.p;",
        )
        .await
        .unwrap();
    let info = session
        .edit_info("select name as apelido, id, 1 + 1 as two from t31_info.p order by 1;")
        .await
        .unwrap();
    assert_eq!((info.table.as_str(), info.indexed_key), ("p", true));
    let names: Vec<Option<&str>> = info.columns.iter().map(|c| c.name.as_deref()).collect();
    assert_eq!(names, [Some("name"), Some("id"), None]);
    let editable: Vec<bool> = info.columns.iter().map(|c| c.editable).collect();
    assert_eq!(editable, [true, false, false]);

    let unique = session.edit_info("select * from t31_info.u").await.unwrap();
    assert!(unique.indexed_key && unique.columns[0].key);
    let none = session.edit_info("select * from t31_info.k").await.unwrap();
    assert!(!none.indexed_key && none.refusal.is_none() && none.columns[0].editable);

    for (sql, why) in [
        ("select name from t31_info.p", "primary key (id)"),
        (
            "select p.id, u.note from t31_info.p, t31_info.u",
            "exactly one table",
        ),
        (
            "select a.id, b.name from t31_info.p a join t31_info.p b on a.id <> b.id",
            "more than once",
        ),
        ("select * from t31_info.v", "is not a table"),
        ("select 1", "exactly one table"),
        ("show search_path", ""),
    ] {
        let info = session.edit_info(sql).await.unwrap();
        let refusal = info.refusal.unwrap_or_default();
        assert!(
            !refusal.is_empty() && refusal.contains(why),
            "{sql}: {refusal}"
        );
    }
}

#[tokio::test]
#[ignore = "needs a Postgres server"]
async fn saving_edits_is_all_or_nothing_and_never_overwrites_a_changed_row() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session
        .run(
            "drop schema if exists t32_save cascade; create schema t32_save; \
             create table t32_save.t(id int primary key, ok bool, c char(4), f float8, n numeric(8,2), \
             ts timestamptz, note text); \
             insert into t32_save.t values (1, true, 'ab', 0.1, 1.50, '2026-12-17 10:00+00', E'a\\\\b'), \
             (2, false, null, null, null, null, '');",
        )
        .await
        .unwrap();
    let shown = session
        .run("select * from t32_save.t order by id")
        .await
        .unwrap();
    // Every old value exactly as the grid got it, whatever its type.
    let change = |row: usize, column: &str, index: usize, new: Option<&str>| {
        let old = shown[0].rows[row][index].clone();
        RowEdit {
            key: vec![value("id", shown[0].rows[row][0].as_deref())],
            changes: vec![CellChange {
                column: column.into(),
                old,
                new: new.map(str::to_string),
            }],
        }
    };
    let sql = |edit: &RowEdit| update_statement("t32_save", "t", edit, true).unwrap();
    let edits = [
        change(0, "ok", 1, Some("f")),
        change(0, "c", 2, Some("cd")),
        change(0, "f", 3, Some("0.2")),
        change(0, "n", 4, Some("2.5")),
        change(0, "ts", 5, None),
        change(0, "note", 6, Some("o'k")),
        change(1, "note", 6, None),
    ];
    let statements: Vec<RowStatement> = edits.iter().map(|edit| labelled(sql(edit))).collect();
    session.apply_edits(&statements).await.unwrap();

    // The first statement is fine, the second still expects the old text: nothing may stick.
    let stale = [
        labelled(sql(&RowEdit {
            key: vec![value("id", Some("2"))],
            changes: vec![CellChange {
                column: "c".into(),
                old: None,
                new: Some("zz".into()),
            }],
        })),
        labelled(sql(&change(0, "note", 6, Some("lost")))),
    ];
    let error = session.apply_edits(&stale).await.unwrap_err();
    assert!(
        error.reason.contains("row update") && error.reason.contains("matched 0"),
        "{error}"
    );
    let broken = [labelled(
        "update t32_save.t set f = 'x' where id = 1".into(),
    )];
    assert!(session
        .apply_edits(&broken)
        .await
        .unwrap_err()
        .reason
        .contains("Nothing was saved"));
    let after = session
        .run("select c, note from t32_save.t order by id")
        .await
        .unwrap();
    assert_eq!(
        after[0].rows[0],
        [Some("cd  ".to_string()), Some("o'k".to_string())]
    );
    assert_eq!(after[0].rows[1], [None, None]);
}

#[tokio::test]
#[ignore = "needs a Postgres server"]
async fn a_big_import_loads_and_cancelling_midway_writes_nothing() {
    let session = Arc::new(PgSession::connect(&docker_params()).await.unwrap());
    session
        .run(
            "drop schema if exists t33_big cascade; create schema t33_big; \
             create table t33_big.t(n int); create table t33_big.slow(n int); \
             create function t33_big.nap() returns trigger language plpgsql as \
             'begin perform pg_sleep(30); return new; end'; \
             create trigger nap before insert on t33_big.slow for each row \
             execute procedure t33_big.nap();",
        )
        .await
        .unwrap();
    let mut plan = plan_of(&["n"], &[]);
    plan.rows = (0..100_000u64)
        .map(|n| (n + 2, vec![Some(n.to_string())]))
        .collect();
    let go = AtomicBool::new(false);
    assert_eq!(
        session
            .import_rows("t33_big", "t", &plan, &go)
            .await
            .unwrap(),
        100_000
    );

    let worker = session.clone();
    let task = tokio::spawn(async move {
        let go = AtomicBool::new(false);
        worker.import_rows("t33_big", "slow", &plan, &go).await
    });
    tokio::time::sleep(Duration::from_millis(1500)).await;
    session.cancel().await.unwrap();
    let error = task.await.unwrap().unwrap_err();
    assert!(error.reason.contains("cancel"), "{}", error.reason);
    let count = session
        .run("select count(*) from t33_big.slow")
        .await
        .unwrap();
    assert_eq!(count[0].rows[0][0].as_deref(), Some("0"));
}

#[tokio::test]
#[ignore = "needs a Postgres server"]
async fn table_fields_describe_columns_and_the_data_statement_reads_newest_first() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session
        .run(
            "drop schema if exists t40_win cascade; create schema t40_win; \
             create table t40_win.\"T\"(a int, b serial, \"Nome\" text not null default 'x', \
             primary key (b, a)); \
             comment on column t40_win.\"T\".\"Nome\" is 'o nome'; \
             insert into t40_win.\"T\"(a, \"Nome\") select 1, 'n' || g from generate_series(1, 1200) g;",
        )
        .await
        .unwrap();
    let fields = session.table_fields("t40_win", "T").await.unwrap();
    let keys: Vec<Option<i32>> = fields.iter().map(|f| f.key_position).collect();
    assert_eq!(keys, vec![Some(2), Some(1), None]);
    assert_eq!(fields[2].comment.as_deref(), Some("o nome"));
    assert!(!fields[2].nullable && fields[1].default.as_deref().unwrap().starts_with("nextval"));

    let filter = ResultFilter {
        condition: "b <= 1100".into(),
        columns: vec![],
    };
    let data = table_data("t40_win", "T", &["b".into(), "a".into()], &filter).unwrap();
    let rows = session.run(&data.shown).await.unwrap().remove(0).rows;
    assert_eq!(rows.len(), 1001);
    assert_eq!(rows[0][1].as_deref(), Some("1100"));
    assert!(session
        .edit_info(&data.shown)
        .await
        .unwrap()
        .refusal
        .is_none());
    assert!(session.table_fields("t40_win", "missing").await.is_err());
}

fn labelled(sql: String) -> RowStatement {
    RowStatement {
        row: format!("row {}", &sql[..6]),
        sql,
    }
}

#[tokio::test]
#[ignore = "needs a Postgres server"]
async fn rows_are_inserted_and_deleted_together_or_not_at_all() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session
        .run(
            "drop schema if exists t33_rows cascade; create schema t33_rows; \
             create table t33_rows.p(id serial primary key, code text unique, born date default '2000-01-02'); \
             create table t33_rows.c(p_id int references t33_rows.p deferrable initially deferred); \
             insert into t33_rows.p(code) values ('a'), ('b'); insert into t33_rows.c values (2);",
        )
        .await
        .unwrap();
    let shown = |id: &str, code: &str| RowDelete {
        key: vec![value("id", Some(id))],
        olds: vec![value("id", Some(id)), value("code", Some(code))],
    };
    let delete = |row: RowDelete| labelled(delete_statement("t33_rows", "p", &row, true).unwrap());
    let insert = |values: &[ColumnValue]| labelled(insert_statement("t33_rows", "p", values));
    let count = "select string_agg(id || code || born, ',' order by id) from t33_rows.p";

    // The freed code is reused, the untouched columns take their defaults.
    session
        .apply_edits(&[delete(shown("1", "a")), insert(&[value("code", Some("a"))])])
        .await
        .unwrap();
    let after = session.run(count).await.unwrap()[0].rows[0][0].clone();
    assert_eq!(after.as_deref(), Some("2b2000-01-02,3a2000-01-02"));

    for (statements, why) in [
        (vec![delete(shown("3", "changed"))], "matched 0"),
        (
            vec![insert(&[]), insert(&[value("code", Some("b"))])],
            "row insert",
        ),
        // A deferred foreign key fails only at commit.
        (vec![insert(&[]), delete(shown("2", "b"))], "foreign key"),
    ] {
        let error = session.apply_edits(&statements).await.unwrap_err();
        assert!(error.reason.contains(why), "{error}");
        assert!(error.reason.contains("Nothing was saved"), "{error}");
        assert_eq!(session.run(count).await.unwrap()[0].rows[0][0], after);
    }
}

#[tokio::test]
#[ignore = "needs a Postgres server"]
async fn server_numbered_columns_cannot_be_typed_in_a_new_row() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    let version = session.run("show server_version_num").await.unwrap()[0].rows[0][0].clone();
    if version.unwrap().parse::<u32>().unwrap() < 120_000 {
        return; // identity and generated columns do not exist there
    }
    session
        .run(
            "drop schema if exists t34_id cascade; create schema t34_id; \
             create table t34_id.t(id int generated always as identity primary key, a int, \
             twice int generated always as (a * 2) stored);",
        )
        .await
        .unwrap();
    let info = session.edit_info("select * from t34_id.t").await.unwrap();
    let insertable: Vec<bool> = info.columns.iter().map(|c| c.insertable).collect();
    assert_eq!(insertable, [false, true, false]);
}

#[tokio::test]
#[ignore = "needs a Postgres server"]
async fn new_column_and_table_details_on_a_table_with_rows() {
    use mamutesql_core::column_change::{column_script, ColumnChange};
    use mamutesql_core::ddl::ColumnDef;
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session
        .run(
            "drop schema if exists t13 cascade; create schema t13; \
             create table t13.\"P\"(id int primary key, code text unique check (code <> '')); \
             comment on table t13.\"P\" is 'quem comprou'; \
             create index p_code on t13.\"P\"(lower(code)); insert into t13.\"P\" values (1, 'a')",
        )
        .await
        .unwrap();
    let comment = session.table_comment("t13", "P").await.unwrap();
    assert_eq!(comment.as_deref(), Some("quem comprou"));
    let before = session.table_definition("t13", "P").await.unwrap();
    let kinds: Vec<&str> = before
        .constraints
        .iter()
        .map(|c| c.definition.as_str())
        .collect();
    for kind in ["PRIMARY KEY", "UNIQUE", "CHECK"] {
        assert!(
            kinds.iter().any(|d| d.starts_with(kind)),
            "{kind} in {kinds:?}"
        );
    }
    assert!(before.indexes.iter().any(|index| index.name == "p_code"));
    let column = |not_null, default: Option<&str>| ColumnDef {
        name: "Novo Campo".into(),
        type_name: "integer".into(),
        not_null,
        default: default.map(String::from),
        identity: None,
        generated: None,
    };
    let strict = column_script(
        &before,
        ColumnChange::Add {
            column: column(true, None),
        },
    )
    .unwrap();
    assert!(session.apply_script(&strict.sql).await.is_err());
    assert_eq!(session.table_fields("t13", "P").await.unwrap().len(), 2);
    let filled = column_script(
        &before,
        ColumnChange::Add {
            column: column(true, Some("7")),
        },
    )
    .unwrap();
    session.apply_script(&filled.sql).await.unwrap();
    let fields = session.table_fields("t13", "P").await.unwrap();
    assert_eq!(fields[2].name, "Novo Campo");
    assert!(!fields[2].nullable);
}

/// Name of every constraint and index of t14.t, to compare before and after a drop.
async fn t14_objects(session: &PgSession) -> std::collections::BTreeSet<String> {
    let table = session.table_definition("t14", "t").await.unwrap();
    let constraints = table.constraints.into_iter().map(|c| c.name);
    constraints
        .chain(table.indexes.into_iter().map(|i| i.name))
        .collect()
}

#[tokio::test]
#[ignore = "needs a Postgres server"]
async fn dropping_a_column_takes_what_was_listed_and_a_view_blocks_it() {
    use mamutesql_core::column_change::{column_script, ColumnChange};
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session
        .run(
            "drop schema if exists t14 cascade; create schema t14; \
             create table t14.t(id int primary key, a int, b int, c text, d int, \
               constraint ab_unique unique (a, b), constraint a_positive check (a > 0)); \
             create index by_lower_c on t14.t(lower(c)); create index by_a_c on t14.t(a, c); \
             create index some_b on t14.t(b) where a > 1; \
             create view t14.v as select d from t14.t",
        )
        .await
        .unwrap();
    for column in ["a", "c"] {
        let listed: std::collections::BTreeSet<String> = session
            .column_dependents("t14", "t", column)
            .await
            .unwrap()
            .into_iter()
            .map(|dependent| dependent.name)
            .collect();
        let before = t14_objects(&session).await;
        let table = session.table_definition("t14", "t").await.unwrap();
        let drop = ColumnChange::Drop {
            original: column.into(),
        };
        let script = column_script(&table, drop).unwrap();
        session.apply_script(&script.sql).await.unwrap();
        let after = t14_objects(&session).await;
        let gone: std::collections::BTreeSet<String> = before.difference(&after).cloned().collect();
        assert_eq!(gone, listed, "dropping {column}");
    }
    let table = session.table_definition("t14", "t").await.unwrap();
    let blocked = column_script(
        &table,
        ColumnChange::Drop {
            original: "d".into(),
        },
    )
    .unwrap();
    assert!(session.apply_script(&blocked.sql).await.is_err());
    let fields = session.table_fields("t14", "t").await.unwrap();
    assert!(fields.iter().any(|field| field.name == "d"));
}
