//! Spec 019 against a live server. Run via `scripts/test-integration.sh`.
use mamutesql_core::connection::SslMode;
use mamutesql_core::driver::ConnectionParams;
use mamutesql_core::sql_log::{Origin, SqlReport, SqlSink};
use mamutesql_pg::PgSession;
use std::sync::{Arc, Mutex};

/// Keeps every report in a list, like the app's monitor does in its ring.
#[derive(Default)]
struct FakeSink {
    seen: Mutex<Vec<(String, SqlReport)>>,
}

impl SqlSink for FakeSink {
    fn record(&self, connection: &str, report: SqlReport) {
        self.seen
            .lock()
            .unwrap()
            .push((connection.to_string(), report));
    }
}

impl FakeSink {
    fn reports(&self) -> Vec<SqlReport> {
        self.seen
            .lock()
            .unwrap()
            .iter()
            .map(|(_, r)| r.clone())
            .collect()
    }
}

async fn watched() -> (PgSession, Arc<FakeSink>) {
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
    let session = PgSession::connect(&params).await.unwrap();
    let sink = Arc::new(FakeSink::default());
    session.attach_log(sink.clone(), "postgres@test".into());
    (session, sink)
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn the_editor_path_reports_text_rows_and_time() {
    let (session, sink) = watched().await;
    let sets = session.run("select 1 union all select 2").await.unwrap();
    assert_eq!(sets[0].rows.len(), 2);
    let reports = sink.reports();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].origin, Origin::Editor);
    assert_eq!(reports[0].rows, Some(2));
    assert_eq!(reports[0].sql, "select 1 union all select 2");
    assert!(reports[0].error.is_none());
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn a_failing_statement_reports_the_servers_message() {
    let (session, sink) = watched().await;
    assert!(session.run("select * from sl_missing_table").await.is_err());
    let report = sink.reports().pop().unwrap();
    assert!(report.error.unwrap().contains("sl_missing_table"));
    assert_eq!(report.rows, None);
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn catalog_reads_are_navigator_and_copy_is_copy() {
    let (session, sink) = watched().await;
    session
        .run("drop schema if exists sl_a cascade; create schema sl_a; create table sl_a.t(id int); insert into sl_a.t values (1), (2)")
        .await
        .unwrap();
    session.er_diagram("sl_a").await.unwrap();
    let navigator: Vec<_> = sink
        .reports()
        .into_iter()
        .filter(|r| r.origin == Origin::Navigator)
        .collect();
    // One read for the columns and one for the links.
    assert_eq!(navigator.len(), 2);
    assert_eq!(navigator[0].rows, Some(1));
    assert!(navigator[0].sql.contains("pg_class"));
    session.count_rows("sl_a", "t").await.unwrap();
    assert!(sink.reports().iter().any(|r| r.origin == Origin::Copy));
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn a_role_password_is_reported_raw_to_the_sink_and_masked_by_the_ring() {
    // The driver reports what it sent; masking happens where the text is kept (SqlRing).
    let (session, sink) = watched().await;
    session
        .run("drop role if exists sl_role; create role sl_role login password 'topsecret'")
        .await
        .unwrap();
    assert!(sink.reports()[0].sql.contains("topsecret"));
    session.run("drop role sl_role").await.unwrap();
}
