//! Spec 016 against a live server. Run via `scripts/test-integration.sh`.
use mamutesql_core::connection::SslMode;
use mamutesql_core::driver::ConnectionParams;
use mamutesql_pg::PgSession;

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

const SEED: &str = "drop schema if exists er_main cascade; create schema er_main;
drop schema if exists er_other cascade; create schema er_other;
create table er_other.country(code text primary key);
create table er_main.person(id int primary key, name text not null);
create table er_main.pair(a int, b int, primary key (a, b));
create table er_main.orders(id serial primary key, person int references er_main.person(id),
  pa int, pb int, country text references er_other.country(code),
  foreign key (pa, pb) references er_main.pair(a, b));
create view er_main.v as select * from er_main.person;
create table er_main.lonely(x int)";

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn a_schema_gives_its_tables_keys_and_links() {
    let session = session().await;
    session.run(SEED).await.unwrap();
    let diagram = session.er_diagram("er_main").await.unwrap();
    let names: Vec<&str> = diagram.tables.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["lonely", "orders", "pair", "person"]);
    let orders = &diagram.tables[1];
    let flags = |column: &str| {
        let found = orders.columns.iter().find(|c| c.name == column).unwrap();
        (found.primary_key, found.foreign_key)
    };
    assert_eq!(flags("id"), (true, false));
    assert_eq!(flags("person"), (false, true));
    assert_eq!(flags("pa"), (false, true));
    assert_eq!(orders.columns[0].type_name, "integer");
    assert_eq!(diagram.links.len(), 3);
    let composite = diagram.links.iter().find(|l| l.to_table == "pair").unwrap();
    assert_eq!(composite.from_columns, ["pa", "pb"]);
    assert_eq!(composite.to_columns, ["a", "b"]);
    let abroad = diagram
        .links
        .iter()
        .find(|l| l.to_table == "country")
        .unwrap();
    assert_eq!(abroad.to_schema, "er_other");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn the_query_catalog_also_lists_views() {
    let session = session().await;
    let seed = "drop schema if exists qb_cat cascade; create schema qb_cat;
        create table qb_cat.t(id int); create view qb_cat.v as select id from qb_cat.t;
        create materialized view qb_cat.m as select id from qb_cat.t";
    session.run(seed).await.unwrap();
    let catalog = session.query_catalog("qb_cat").await.unwrap();
    let kinds: Vec<(&str, &str)> = catalog
        .tables
        .iter()
        .map(|t| (t.name.as_str(), t.kind.as_str()))
        .collect();
    assert_eq!(kinds, [("m", "matview"), ("t", "table"), ("v", "view")]);
    assert_eq!(session.er_diagram("qb_cat").await.unwrap().tables.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn an_empty_schema_has_no_tables() {
    let session = session().await;
    session
        .run("drop schema if exists er_empty cascade; create schema er_empty")
        .await
        .unwrap();
    let diagram = session.er_diagram("er_empty").await.unwrap();
    assert!(diagram.tables.is_empty() && diagram.links.is_empty());
}
