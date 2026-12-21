//! Spec 009 against a live server. Run via `scripts/test-integration.sh` or with
//! `MAMUTESQL_TEST_PG_PORT` pointing at a throwaway server (password `mamutesql`).
use mamutesql_core::connection::SslMode;
use mamutesql_core::driver::{ConnectionParams, ObjectKind};
use mamutesql_core::trigger_sql::{trigger_change_sql, TriggerChange};
use mamutesql_pg::{ObjectChange, ObjectRequest, PgSession};

async fn session() -> PgSession {
    let port = std::env::var("MAMUTESQL_TEST_PG_PORT")
        .expect("set MAMUTESQL_TEST_PG_PORT to a throwaway server");
    let params = ConnectionParams {
        host: "127.0.0.1".into(),
        port: port.parse().expect("a port number like 55496"),
        database: "postgres".into(),
        user: "postgres".into(),
        password: "mamutesql".into(),
        ssl_mode: SslMode::Prefer,
    };
    PgSession::connect(&params).await.unwrap()
}

/// One object of every kind, with awkward names, a keyword name and an overload.
const FIXTURE: &str = r#"
drop schema if exists {s} cascade; create schema {s};
create table {s}.people(id int primary key, name text);
insert into {s}.people values (1, 'ana');
create view {s}."user" as select * from {s}.people;
create materialized view {s}."Mat V" as select * from {s}.people;
create sequence {s}.sq;
create function {s}.f(a int) returns int language sql as 'select a';
create function {s}.f(a text) returns text language sql as 'select a';
create domain {s}.positive as int check (value > 0);
create type {s}.mood as enum ('ok', 'it''s bad');
create type {s}.pair as (x int, y text);
drop server if exists {s}_far cascade;
create server {s}_far foreign data wrapper file_fdw;
create foreign table {s}.far (id int options (force_not_null 'true') not null, note text)
  server {s}_far options (filename '/dev/null', format 'csv');
"#;

const EVERY_KIND: [(&str, ObjectKind); 9] = [
    ("people", ObjectKind::Table),
    ("user", ObjectKind::View),
    ("Mat V", ObjectKind::MaterializedView),
    ("sq", ObjectKind::Sequence),
    ("f", ObjectKind::Function),
    ("positive", ObjectKind::Domain),
    ("mood", ObjectKind::EnumType),
    ("pair", ObjectKind::CompositeType),
    ("far", ObjectKind::ForeignTable),
];

/// The tests run in parallel: losing the race to create the extension is fine.
async fn build(session: &PgSession, schema: &str) {
    let _ = session.run("create extension if not exists file_fdw").await;
    let fixture = FIXTURE.replace("{s}", schema);
    session.run(&fixture).await.unwrap();
}

fn request(schema: &str, name: &str, kind: ObjectKind, change: ObjectChange) -> ObjectRequest {
    ObjectRequest {
        schema: schema.into(),
        name: name.into(),
        kind,
        change,
    }
}

async fn apply(session: &PgSession, request: &ObjectRequest) -> Result<(), String> {
    let script = session.change_script(request).await.unwrap();
    session
        .apply_script(&script.sql)
        .await
        .map_err(|error| format!("{error}\n{}", script.sql))
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn every_kind_is_duplicated_renamed_and_dropped() {
    let session = session().await;
    build(&session, "t90").await;
    for (name, kind) in EVERY_KIND {
        let duplicate = ObjectChange::Duplicate {
            target_schema: "t90".into(),
            new_name: format!("{name} copy"),
            include_data: true,
            include_foreign_keys: true,
            include_triggers: true,
        };
        let copy = request("t90", name, kind, duplicate);
        apply(&session, &copy).await.unwrap();
        assert!(apply(&session, &copy).await.is_err(), "{name}: replaced");
        let rename = ObjectChange::Rename {
            new_name: format!("{name} renamed"),
            signature: None,
        };
        let renaming = request("t90", &format!("{name} copy"), kind, rename);
        apply(&session, &renaming).await.unwrap();
        let drop = ObjectChange::Drop {
            cascade: false,
            signature: None,
        };
        let dropping = request("t90", &format!("{name} renamed"), kind, drop);
        apply(&session, &dropping).await.unwrap();
    }
    session.run("drop schema t90 cascade").await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn a_drop_names_dependents_and_a_failed_script_changes_nothing() {
    let session = session().await;
    build(&session, "t91").await;
    let drop = |cascade| ObjectChange::Drop {
        cascade,
        signature: None,
    };
    let table = request("t91", "people", ObjectKind::Table, drop(false));
    let dependents = session.drop_dependents(&table).await.unwrap().unwrap();
    assert!(dependents.contains("view t91.\"user\""), "{dependents}");
    let refused = apply(&session, &table).await.unwrap_err();
    assert!(refused.contains("depends on"), "{refused}");
    session.run("select * from t91.people").await.unwrap();

    let half = "drop sequence t91.sq; drop table t91.missing;";
    assert!(session.apply_script(half).await.is_err());
    session.run("select * from t91.sq").await.unwrap();

    let one = ObjectChange::Drop {
        cascade: false,
        signature: Some("a text".into()),
    };
    let overload = request("t91", "f", ObjectKind::Function, one);
    apply(&session, &overload).await.unwrap();
    let left = session.routine_signatures("t91", "f", ObjectKind::Function);
    assert_eq!(left.await.unwrap(), ["a integer"]);

    let cascading = request("t91", "people", ObjectKind::Table, drop(true));
    apply(&session, &cascading).await.unwrap();
    assert!(session.run("select * from t91.\"user\"").await.is_err());
    session.run("drop schema t91 cascade").await.unwrap();
}

const TRIGGERED: &str = r#"
drop schema if exists t92 cascade; create schema t92;
create table t92."Orders"(id int primary key, note text);
insert into t92."Orders" values (1, 'a');
create function t92.stamp() returns trigger language plpgsql
  as $$ begin new.note := 'stamped'; return new; end $$;
create trigger stamp before insert or update on t92."Orders"
  for each row execute procedure t92.stamp();
"#;

async fn change(session: &PgSession, change: TriggerChange) -> Result<(), String> {
    let sql = trigger_change_sql("t92", "Orders", &change)?;
    session
        .apply_script(&sql)
        .await
        .map_err(|error| error.to_string())
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn triggers_are_listed_toggled_replaced_and_copied() {
    let session = session().await;
    session.run(TRIGGERED).await.unwrap();
    let name = || "stamp".to_string();
    let listed = session.table_triggers("t92", "Orders").await.unwrap();
    assert_eq!(listed[0].events, "INSERT, UPDATE");
    assert_eq!(listed[0].function, "t92.stamp");

    change(&session, TriggerChange::Disable { name: name() })
        .await
        .unwrap();
    let ddl = session
        .object_ddl("t92", "Orders", ObjectKind::Table)
        .await
        .unwrap();
    assert!(ddl.sql.contains("DISABLE TRIGGER \"stamp\""), "{}", ddl.sql);

    let broken = "create trigger x after insert on t92.\"Orders\" execute procedure t92.missing()";
    let replace = TriggerChange::Replace {
        name: name(),
        sql: broken.into(),
    };
    assert!(change(&session, replace).await.is_err());
    assert_eq!(
        session.table_triggers("t92", "Orders").await.unwrap().len(),
        1
    );

    let copy = request(
        "t92",
        "Orders",
        ObjectKind::Table,
        ObjectChange::Duplicate {
            target_schema: "t92".into(),
            new_name: "Copy".into(),
            include_data: true,
            include_foreign_keys: true,
            include_triggers: true,
        },
    );
    apply(&session, &copy).await.unwrap();
    let copied = session.table_triggers("t92", "Copy").await.unwrap();
    assert!(!copied[0].enabled);
    let rows = session.run("select note from t92.\"Copy\"").await.unwrap();
    assert_eq!(rows[0].rows[0][0].as_deref(), Some("a"));

    change(&session, TriggerChange::Enable { name: name() })
        .await
        .unwrap();
    change(&session, TriggerChange::Drop { name: name() })
        .await
        .unwrap();
    assert!(session
        .table_triggers("t92", "Orders")
        .await
        .unwrap()
        .is_empty());
    session.run("drop schema t92 cascade").await.unwrap();
}
