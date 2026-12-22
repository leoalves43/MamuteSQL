//! Spec 018 against a live server. Run via `scripts/test-integration.sh`.
use mamutesql_core::connection::SslMode;
use mamutesql_core::driver::ConnectionParams;
use mamutesql_pg::{LinkDirection, PgSession};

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

/// Each test seeds its own pair of schemas, since tests run in parallel.
fn seed(a: &str, b: &str) -> String {
    format!(
        "drop schema if exists {a} cascade; drop schema if exists {b} cascade;
create schema {a}; create schema {b};
create table {a}.orders(id int primary key, parent int references {a}.orders(id));
create table {a}.lines(order_id int references {a}.orders(id), n int, primary key (order_id, n));
create table {a}.notes(a int, b int, foreign key (a, b) references {a}.lines(order_id, n));
create table {b}.audit(order_id int references {a}.orders(id), alt int references {a}.orders(id))"
    )
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn children_and_parents_come_with_paired_columns() {
    let session = session().await;
    session.run(&seed("tl_a", "tl_b")).await.unwrap();
    let links = session.table_links("tl_a", "orders").await.unwrap();
    let incoming: Vec<_> = links
        .iter()
        .filter(|l| l.direction == LinkDirection::Incoming)
        .map(|l| (l.child_schema.as_str(), l.child_table.as_str()))
        .collect();
    // lines, both audit keys, and the self reference.
    assert_eq!(incoming.len(), 4);
    assert!(incoming.contains(&("tl_b", "audit")));
    assert_eq!(incoming.iter().filter(|c| c.1 == "audit").count(), 2);
    let outgoing: Vec<_> = links
        .iter()
        .filter(|l| l.direction == LinkDirection::Outgoing)
        .collect();
    assert_eq!(outgoing.len(), 1);
    assert_eq!(outgoing[0].parent_table, "orders");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn a_composite_key_keeps_its_column_order() {
    let session = session().await;
    session.run(&seed("tl_c", "tl_d")).await.unwrap();
    let links = session.table_links("tl_c", "lines").await.unwrap();
    let notes = links.iter().find(|l| l.child_table == "notes").unwrap();
    assert_eq!(notes.direction, LinkDirection::Incoming);
    assert_eq!(notes.child_columns, ["a", "b"]);
    assert_eq!(notes.parent_columns, ["order_id", "n"]);
    let up = links
        .iter()
        .find(|l| l.direction == LinkDirection::Outgoing)
        .unwrap();
    assert_eq!(
        (up.parent_table.as_str(), up.child_columns[0].as_str()),
        ("orders", "order_id")
    );
}
