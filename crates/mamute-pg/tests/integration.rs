//! Needs a live server. Run via `scripts/test-integration.sh` (Docker, PG 9.6 and 17).
use mamute_core::connection::SslMode;
use mamute_core::driver::{CatalogObject, ConnectionParams, ObjectKind};
use mamute_pg::PgSession;
use std::sync::Arc;
use std::time::Duration;

fn docker_params() -> ConnectionParams {
    let port = std::env::var("MAMUTE_TEST_PG_PORT")
        .expect("set MAMUTE_TEST_PG_PORT (use scripts/test-integration.sh)");
    ConnectionParams {
        host: "127.0.0.1".into(),
        port: port
            .parse()
            .expect("MAMUTE_TEST_PG_PORT must be a number like 55496"),
        database: "postgres".into(),
        user: "postgres".into(),
        password: "mamute".into(),
        ssl_mode: SslMode::Prefer,
    }
}

const FIXTURE: &str = "drop schema if exists t4 cascade; create schema t4; \
    create table t4.people(id int primary key, name text); \
    create view t4.v as select * from t4.people; create sequence t4.sq; \
    create function t4.f() returns int language sql as 'select 1'; \
    insert into t4.people values (1, 'ana'), (2, null)";

fn has(objects: &[CatalogObject], name: &str, kind: ObjectKind) -> bool {
    objects
        .iter()
        .any(|object| object.name == name && object.kind == kind)
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn catalog_listing_and_queries() {
    let session = PgSession::connect(&docker_params()).await.unwrap();
    session.run(FIXTURE).await.unwrap();
    assert!(session
        .list_databases()
        .await
        .unwrap()
        .contains(&"postgres".to_string()));
    assert!(session
        .list_schemas()
        .await
        .unwrap()
        .contains(&"t4".to_string()));
    let objects = session.list_objects("t4").await.unwrap();
    assert!(has(&objects, "people", ObjectKind::Table) && has(&objects, "v", ObjectKind::View));
    assert!(has(&objects, "sq", ObjectKind::Sequence) && has(&objects, "f", ObjectKind::Function));
    if session.version().has_procedures() {
        session
            .run("create procedure t4.p() language sql as 'select 1'")
            .await
            .unwrap();
        assert!(has(
            &session.list_objects("t4").await.unwrap(),
            "p",
            ObjectKind::Procedure
        ));
    }
    let sets = session
        .run("select id, name from t4.people order by id; select 7")
        .await
        .unwrap();
    assert_eq!(sets.len(), 2);
    assert_eq!(sets[0].columns, vec!["id", "name"]);
    assert_eq!(sets[0].rows[1], vec![Some("2".to_string()), None]);
    assert_eq!(sets[1].rows[0], vec![Some("7".to_string())]);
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
/// `MAMUTE_EMBRAS_FILE="/path/BD Embras" cargo test -p mamute-pg -- --ignored embras`
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the private credentials file"]
async fn embras_server_smoke() {
    let path = std::env::var("MAMUTE_EMBRAS_FILE")
        .expect("set MAMUTE_EMBRAS_FILE to the credentials file");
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
