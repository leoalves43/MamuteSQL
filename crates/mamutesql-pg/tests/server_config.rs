//! Spec 021 against a live server. Run via `scripts/test-integration.sh`.
use mamutesql_core::connection::SslMode;
use mamutesql_core::driver::ConnectionParams;
use mamutesql_pg::PgSession;

fn params() -> ConnectionParams {
    let port = std::env::var("MAMUTESQL_TEST_PG_PORT")
        .expect("set MAMUTESQL_TEST_PG_PORT to a throwaway server");
    ConnectionParams {
        host: "127.0.0.1".into(),
        port: port.parse().expect("a port number like 55496"),
        database: "postgres".into(),
        user: "postgres".into(),
        password: "mamutesql".into(),
        ssl_mode: SslMode::Disable,
    }
}

async fn session() -> PgSession {
    PgSession::connect(&params()).await.unwrap()
}

async fn probe() -> Result<(), String> {
    PgSession::connect(&params())
        .await
        .map(|_| ())
        .map_err(|error| error.to_string())
}

async fn value_of(session: &PgSession, name: &str) -> String {
    let settings = session.list_settings().await.unwrap();
    settings.into_iter().find(|s| s.name == name).unwrap().value
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn a_setting_is_changed_and_reset() {
    let session = session().await;
    let before = value_of(&session, "work_mem").await;
    session
        .apply_setting("work_mem", Some("9MB"))
        .await
        .unwrap();
    assert_eq!(value_of(&session, "work_mem").await, "9MB");
    session.apply_setting("work_mem", None).await.unwrap();
    assert_eq!(value_of(&session, "work_mem").await, before);
    let bad = session.apply_setting("work_mem", Some("lots")).await;
    assert!(bad.unwrap_err().to_string().contains("work_mem"));
}

// One test for the whole file: the steps share the server's pg_hba.conf.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn pg_hba_is_saved_or_put_back() {
    let session = session().await;
    let file = session.hba_file().await.unwrap();
    let original = file.content.clone();
    if !file.editable {
        let refusal = session.save_hba(&original, &original, probe).await;
        assert!(refusal.unwrap_err().to_string().contains("cannot validate"));
        return;
    }
    // Tabs, backslashes and quotes must survive the trip.
    let marked = format!("{original}# tab\there \\ \"q\" 'a'\n");
    let backup = session.save_hba(&original, &marked, probe).await.unwrap();
    assert!(backup.ends_with(".mamutesql.bak"));
    assert_eq!(session.hba_file().await.unwrap().content, marked);

    let stale = session.save_hba(&original, &original, probe).await;
    assert!(stale
        .unwrap_err()
        .to_string()
        .contains("changed on the server"));

    let invalid = format!("{marked}host all all nonsense-address md5 extra\n");
    let refused = session.save_hba(&marked, &invalid, probe).await;
    assert!(refused
        .unwrap_err()
        .to_string()
        .contains("rejects the file"));
    assert_eq!(session.hba_file().await.unwrap().content, marked);

    // Valid for the server, but it shuts the client out: the probe brings the old file back.
    let locked = "local all all trust\n";
    let shut = session.save_hba(&marked, locked, probe).await;
    assert!(shut
        .unwrap_err()
        .to_string()
        .contains("new connection failed"));
    assert_eq!(session.hba_file().await.unwrap().content, marked);
    probe().await.unwrap();

    session.save_hba(&marked, &original, probe).await.unwrap();
}
