//! Spec 017 against a live server. Run via `scripts/test-integration.sh`.
use mamutesql_core::connection::SslMode;
use mamutesql_core::copy_plan::{plan_copy, CopyChoice, CopyOptions, CopyPlan};
use mamutesql_core::driver::ConnectionParams;
use mamutesql_pg::{run_copy, CopiedTable, CopyJob, PgSession};
use std::sync::atomic::AtomicBool;

const ALL: CopyOptions = CopyOptions {
    include_data: true,
    include_keys: true,
    include_foreign_keys: true,
};

async fn session_on(database: &str) -> PgSession {
    let port = std::env::var("MAMUTESQL_TEST_PG_PORT")
        .expect("set MAMUTESQL_TEST_PG_PORT to a throwaway server");
    let params = ConnectionParams {
        host: "127.0.0.1".into(),
        port: port.parse().expect("a port number like 55496"),
        database: database.into(),
        user: "postgres".into(),
        password: "mamutesql".into(),
        ssl_mode: SslMode::Prefer,
    };
    PgSession::connect(&params).await.unwrap()
}

/// Three tables: a primary key, a serial plus a foreign key, and an identity ALWAYS column.
/// Servers before 10 have no identity columns: the third table then uses a plain serial.
fn seed(schema: &str, session: &PgSession) -> String {
    let items_id = if session.version().has_identity_columns() {
        "int generated always as identity"
    } else {
        "serial"
    };
    format!(
        "drop schema if exists {schema} cascade; create schema {schema};
create table {schema}.customers(id int primary key, name text);
insert into {schema}.customers values (1, 'ana'), (2, null), (3, E'tab\\there\\nnew line \\\\ end');
create table {schema}.orders(id serial primary key, customer int references {schema}.customers(id), note text);
insert into {schema}.orders(customer, note) values (1, 'a'), (3, null), (3, 'c');
create table {schema}.items(id {items_id} primary key, label text);
insert into {schema}.items(label) values ('x'), ('y')"
    )
}

fn choices(names: &[&str]) -> Vec<CopyChoice> {
    names
        .iter()
        .map(|name| CopyChoice {
            source: name.to_string(),
            target: name.to_string(),
        })
        .collect()
}

async fn plan_for(
    source: &PgSession,
    target: &PgSession,
    from: &str,
    to: &str,
    names: &[&str],
) -> CopyPlan {
    let wanted: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    let tables = source.copy_sources(from, &wanted).await.unwrap();
    let existing = target.table_names(to).await.unwrap();
    plan_copy(&tables, &choices(names), to, &existing, ALL).unwrap()
}

async fn copy(
    source: &PgSession,
    target: &PgSession,
    (from, to): (&str, &str),
    plan: &CopyPlan,
    cancel: &AtomicBool,
) -> Result<Vec<CopiedTable>, String> {
    let job = CopyJob {
        source_schema: from,
        target_schema: to,
        plan,
        include_data: true,
    };
    run_copy(source, target, &job, cancel, &|_| {})
        .await
        .map_err(|error| error.reason)
}

async fn scalar(session: &PgSession, sql: &str) -> String {
    let sets = session.run(sql).await.unwrap();
    sets[0].rows[0][0].clone().unwrap_or_else(|| "NULL".into())
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn tables_rows_keys_and_sequences_arrive_in_another_schema() {
    let (source, target) = (session_on("postgres").await, session_on("postgres").await);
    source.run(&seed("cp_a", &source)).await.unwrap();
    source
        .run("drop schema if exists cp_b cascade; create schema cp_b")
        .await
        .unwrap();
    let names = ["customers", "orders", "items"];
    let plan = plan_for(&source, &target, "cp_a", "cp_b", &names).await;
    let done = copy(
        &source,
        &target,
        ("cp_a", "cp_b"),
        &plan,
        &AtomicBool::new(false),
    )
    .await
    .unwrap();
    assert_eq!(done.iter().map(|t| t.rows).collect::<Vec<_>>(), [3, 3, 2]);
    let same =
        "select count(*) from (select * from cp_a.customers except select * from cp_b.customers) x";
    assert_eq!(scalar(&target, same).await, "0");
    let odd = "select name from cp_b.customers where id = 3";
    assert_eq!(scalar(&target, odd).await, "tab\there\nnew line \\ end");
    assert_eq!(
        scalar(
            &target,
            "select count(*) from cp_b.orders where note is null"
        )
        .await,
        "1"
    );
    // The copy's own sequences continue after the highest copied value.
    target.run("insert into cp_b.orders(customer) values (1); insert into cp_b.items(label) values ('z')").await.unwrap();
    assert_eq!(
        scalar(&target, "select max(id) from cp_b.orders").await,
        "4"
    );
    assert_eq!(scalar(&target, "select max(id) from cp_b.items").await, "3");
    assert!(target
        .run("insert into cp_b.orders(customer) values (99)")
        .await
        .is_err());
    // The source never changed, and its own sequence is not the copy's.
    assert_eq!(
        scalar(&source, "select count(*) from cp_a.orders").await,
        "3"
    );
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn a_schema_of_another_database_gets_the_same_copy() {
    let admin = session_on("postgres").await;
    admin.run(&seed("cp_c", &admin)).await.unwrap();
    admin.run("drop database if exists cp_db2").await.unwrap();
    admin.run("create database cp_db2").await.unwrap();
    let source = session_on("postgres").await;
    let target = session_on("cp_db2").await;
    target.run("create schema cp_d").await.unwrap();
    let plan = plan_for(&source, &target, "cp_c", "cp_d", &["customers", "orders"]).await;
    let done = copy(
        &source,
        &target,
        ("cp_c", "cp_d"),
        &plan,
        &AtomicBool::new(false),
    )
    .await
    .unwrap();
    assert_eq!(done.len(), 2);
    assert_eq!(
        scalar(&target, "select count(*) from cp_d.orders").await,
        "3"
    );
    target
        .run("insert into cp_d.orders(customer) values (2)")
        .await
        .unwrap();
    assert_eq!(
        scalar(&target, "select max(id) from cp_d.orders").await,
        "4"
    );
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn an_existing_table_is_skipped_and_left_as_it_was() {
    let (source, target) = (session_on("postgres").await, session_on("postgres").await);
    source.run(&seed("cp_e", &source)).await.unwrap();
    source.run("drop schema if exists cp_f cascade; create schema cp_f; create table cp_f.customers(id int, other text); insert into cp_f.customers values (9, 'mine')").await.unwrap();
    let plan = plan_for(&source, &target, "cp_e", "cp_f", &["customers", "items"]).await;
    assert!(plan.tables[0].conflict);
    let done = copy(
        &source,
        &target,
        ("cp_e", "cp_f"),
        &plan,
        &AtomicBool::new(false),
    )
    .await
    .unwrap();
    assert_eq!(done.len(), 1);
    assert_eq!(
        scalar(&target, "select other from cp_f.customers").await,
        "mine"
    );
    assert_eq!(
        scalar(&target, "select count(*) from cp_f.items").await,
        "2"
    );
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn a_failure_or_a_cancel_leaves_the_target_untouched() {
    let admin = session_on("postgres").await;
    admin.run(&seed("cp_g", &admin)).await.unwrap();
    admin
        .run("create type cp_g.mood as enum ('ok'); create table cp_g.moods(m cp_g.mood)")
        .await
        .unwrap();
    admin.run("drop database if exists cp_db4").await.unwrap();
    admin.run("create database cp_db4").await.unwrap();
    let (source, target) = (session_on("postgres").await, session_on("cp_db4").await);
    target.run("create schema cp_h").await.unwrap();
    // The enum type does not exist over there: the server's message comes back.
    let plan = plan_for(&source, &target, "cp_g", "cp_h", &["customers", "moods"]).await;
    let failed = copy(
        &source,
        &target,
        ("cp_g", "cp_h"),
        &plan,
        &AtomicBool::new(false),
    )
    .await;
    assert!(failed.unwrap_err().contains("Nothing was changed"));
    assert_eq!(
        scalar(
            &target,
            "select count(*) from pg_tables where schemaname = 'cp_h'"
        )
        .await,
        "0"
    );
    let plan = plan_for(&source, &target, "cp_g", "cp_h", &["customers", "orders"]).await;
    let cancelled = copy(
        &source,
        &target,
        ("cp_g", "cp_h"),
        &plan,
        &AtomicBool::new(true),
    )
    .await;
    assert!(cancelled.unwrap_err().contains("cancelled"));
    assert_eq!(
        scalar(
            &target,
            "select count(*) from pg_tables where schemaname = 'cp_h'"
        )
        .await,
        "0"
    );
    assert_eq!(
        scalar(&source, "select count(*) from cp_g.customers").await,
        "3"
    );
}
