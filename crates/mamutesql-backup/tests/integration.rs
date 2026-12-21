//! Spec 010 against a live server with the real programs:
//! `MAMUTESQL_PGTOOLS=<folder> MAMUTESQL_TEST_PG_PORT=<port> cargo test -p mamutesql-backup
//! --test integration -- --ignored --test-threads=1` (server password `mamutesql`).

use mamutesql_backup::*;
use mamutesql_core::connection::SslMode;
use std::future::{pending, ready};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("set {name}, see the top of this file"))
}

fn tools() -> ClientTools {
    ClientTools::new(ToolDir::new(env("MAMUTESQL_PGTOOLS")))
}

fn database(name: &str) -> Connection {
    Connection {
        host: "127.0.0.1".into(),
        port: env("MAMUTESQL_TEST_PG_PORT")
            .parse()
            .expect("a port like 55496"),
        user: "postgres".into(),
        database: name.into(),
        password: Some("mamutesql".into()),
        ssl_mode: SslMode::Prefer,
    }
}

fn quiet() -> Progress {
    Arc::new(|_| {})
}

fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("mamutesql-it-{}-{name}", std::process::id()))
}

const SAFE: RestoreOptions = RestoreOptions {
    clean: false,
    all_or_nothing: true,
};

async fn run_sql(db: &str, sql: &str) {
    let file = scratch("setup.sql");
    std::fs::write(&file, sql).unwrap();
    restore(db, &file, SAFE, false).await.unwrap();
}

async fn restore(
    db: &str,
    file: &Path,
    options: RestoreOptions,
    create_database: bool,
) -> Result<RestoreReport, RunError> {
    let request = RestoreRequest {
        file: file.into(),
        options,
        create_database,
    };
    tools()
        .restore(&database(db), &request, &quiet(), pending())
        .await
}

/// One value from `db`, asked to psql directly.
async fn value(db: &str, sql: &str) -> String {
    let mut run =
        std::process::Command::new(ToolDir::new(env("MAMUTESQL_PGTOOLS")).path(Tool::Psql));
    run.args(["-X", "-tAc", sql])
        .envs(connection_env(&database(db)));
    let output = run.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .replace("\r\n", "\n")
}

async fn fresh(db: &str) {
    value("postgres", &format!("drop database if exists {db}")).await;
    value("postgres", &format!("create database {db}")).await;
}

const FIXTURE: &str = "create schema \"App\";
create table \"App\".p(id serial primary key, n text);
insert into \"App\".p(n) values ('ana'), (E'two\\nlines ç'), ('SET transaction_timeout = 0;');
create function \"App\".f() returns trigger language plpgsql as $$\nbegin\n  return new;\nend $$;
create trigger tg before insert on \"App\".p for each row execute procedure \"App\".f();
create table public.other(id int);
";

const CHECK: &str = "select string_agg(n, '|' order by id) from \"App\".p";

async fn dumped(format: DumpFormat, schemas: &[&str], name: &str) -> PathBuf {
    let request = DumpRequest {
        file: scratch(name),
        format,
        content: Content::Everything,
        schemas: schemas.iter().map(ToString::to_string).collect(),
    };
    let tools = tools();
    tools
        .dump(&database("bk_src"), &request, &quiet(), pending())
        .await
        .unwrap();
    request.file
}

async fn source() {
    fresh("bk_src").await;
    run_sql("bk_src", FIXTURE).await;
}

#[tokio::test]
#[ignore = "needs a throwaway server and the client programs"]
async fn both_formats_restore_into_a_new_database() {
    source().await;
    let expected = value("bk_src", CHECK).await;
    for (format, name) in [(DumpFormat::Custom, "a.dump"), (DumpFormat::Plain, "a.sql")] {
        let file = dumped(format, &[], name).await;
        value("postgres", "drop database if exists bk_new").await;
        let report = restore("bk_new", &file, SAFE, true).await.unwrap();
        assert_eq!(report.errors, 0);
        assert_eq!(value("bk_new", CHECK).await, expected, "{name}");
    }
}

#[tokio::test]
#[ignore = "needs a throwaway server and the client programs"]
async fn chosen_schema_only_is_backed_up() {
    source().await;
    let file = dumped(DumpFormat::Custom, &["App"], "s.dump").await;
    value("postgres", "drop database if exists bk_schema").await;
    restore("bk_schema", &file, SAFE, true).await.unwrap();
    let sql = "select to_regclass('public.other') is null and to_regclass('\"App\".p') is not null";
    assert_eq!(value("bk_schema", sql).await, "t");
}

#[tokio::test]
#[ignore = "needs a throwaway server and the client programs"]
async fn existing_database_keeps_its_data_unless_asked() {
    source().await;
    let file = dumped(DumpFormat::Custom, &[], "e.dump").await;
    let before = value("bk_src", CHECK).await;
    let strict = restore("bk_src", &file, SAFE, false).await;
    assert!(matches!(strict, Err(RunError::Failed { .. })), "{strict:?}");
    assert_eq!(value("bk_src", CHECK).await, before);
    let loose = RestoreOptions {
        clean: false,
        all_or_nothing: false,
    };
    assert!(restore("bk_src", &file, loose, false).await.unwrap().errors > 0);
    value("bk_src", "insert into \"App\".p(n) values ('extra')").await;
    let clean = RestoreOptions {
        clean: true,
        all_or_nothing: true,
    };
    restore("bk_src", &file, clean, false).await.unwrap();
    assert_eq!(value("bk_src", CHECK).await, before);
}

#[tokio::test]
#[ignore = "needs a throwaway server and the client programs"]
async fn cancelled_or_failed_backup_leaves_no_file() {
    source().await;
    let request = DumpRequest {
        file: scratch("c.dump"),
        format: DumpFormat::Custom,
        content: Content::Everything,
        schemas: vec![],
    };
    std::fs::write(&request.file, "older file").unwrap();
    let cancelled = tools()
        .dump(&database("bk_src"), &request, &quiet(), ready(()))
        .await;
    assert!(
        matches!(cancelled, Err(RunError::Cancelled)),
        "{cancelled:?}"
    );
    let missing = DumpRequest {
        schemas: vec!["nope".into()],
        ..request.clone()
    };
    let failed = tools()
        .dump(&database("bk_src"), &missing, &quiet(), pending())
        .await;
    assert!(failed.is_err());
    assert_eq!(
        std::fs::read_to_string(&request.file).unwrap(),
        "older file"
    );
    assert!(!scratch("c.dump.partial").exists());
}

#[tokio::test]
#[ignore = "needs a throwaway server and the client programs"]
async fn cancelled_restore_commits_nothing() {
    fresh("bk_cancel").await;
    let file = scratch("slow.sql");
    std::fs::write(&file, "create table half(id int);\nselect pg_sleep(30);\n").unwrap();
    let request = RestoreRequest {
        file,
        options: SAFE,
        create_database: false,
    };
    let cancel = tokio::time::sleep(Duration::from_secs(3));
    let result = tools()
        .restore(&database("bk_cancel"), &request, &quiet(), cancel)
        .await;
    assert!(matches!(result, Err(RunError::Cancelled)), "{result:?}");
    tokio::time::sleep(Duration::from_secs(30)).await;
    assert_eq!(
        value("bk_cancel", "select to_regclass('half') is null").await,
        "t"
    );
}

#[tokio::test]
#[ignore = "needs a throwaway server and the client programs"]
async fn damaged_dump_leaves_no_database_behind() {
    source().await;
    value(
        "bk_src",
        "insert into \"App\".p(n) select md5(i::text) from generate_series(1,20000) i",
    )
    .await;
    let file = dumped(DumpFormat::Custom, &[], "d.dump").await;
    let bytes = std::fs::read(&file).unwrap();
    std::fs::write(&file, &bytes[..bytes.len() / 2]).unwrap();
    value("postgres", "drop database if exists bk_broken").await;
    let result = restore("bk_broken", &file, SAFE, true).await;
    assert!(result.is_err(), "{result:?}");
    let count = "select count(*) from pg_database where datname = 'bk_broken'";
    assert_eq!(value("postgres", count).await, "0");
}
