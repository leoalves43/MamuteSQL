//! The complete table script against a live server: what it writes recreates the same table.
use mamutesql_core::connection::SslMode;
use mamutesql_core::driver::{ConnectionParams, ObjectKind};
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

async fn script(session: &PgSession, name: &str) -> String {
    let ddl = session.object_ddl("fd", name, ObjectKind::Table).await;
    ddl.unwrap().sql
}

const ROLES: &str = "drop schema if exists fd cascade; drop schema if exists fd_ref cascade;
do $$ begin
  if not exists (select 1 from pg_roles where rolname = 'fd_owner') then create role fd_owner; end if;
  if not exists (select 1 from pg_roles where rolname = 'fd_reader') then create role fd_reader; end if;
end $$;
create schema fd; create schema fd_ref; create table fd_ref.kind(id int primary key);
create function fd_ref.touch() returns trigger language plpgsql as 'begin return new; end'";

const TABLE: &str = r#"create table fd."Full" (
  id serial primary key, code text collate "C" not null default 'x', qty numeric(8,2) check (qty >= 0),
  kind int references fd_ref.kind, "Note" text) with (fillfactor=70);
create index full_code on fd."Full" (code);
alter table fd."Full" cluster on full_code;
alter table fd."Full" alter column code set statistics 500;
alter table fd."Full" alter column "Note" set storage external;
alter table fd."Full" replica identity full;
alter table fd."Full" owner to fd_owner;
create trigger touch before update on fd."Full" for each row execute procedure fd_ref.touch();
alter table fd."Full" disable trigger touch;
create rule keep as on delete to fd."Full" do instead nothing;
alter table fd."Full" enable row level security;
create policy mine on fd."Full" for select to fd_reader using (kind > 0);
comment on table fd."Full" is 'it''s a \ table';
comment on column fd."Full"."Note" is 'free text';
comment on index fd.full_code is 'by code';
comment on trigger touch on fd."Full" is 'touches';
comment on sequence fd."Full_id_seq" is 'ids';
grant select, insert on fd."Full" to fd_reader;
grant update (code) on fd."Full" to fd_reader;
grant usage on sequence fd."Full_id_seq" to fd_reader with grant option;
grant select on fd."Full" to public;
revoke truncate on fd."Full" from fd_owner;"#;

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn the_script_recreates_the_table_with_everything_on_it() {
    let session = session().await;
    session.run(ROLES).await.unwrap();
    session.run(TABLE).await.unwrap();
    let first = script(&session, "Full").await;
    for expected in [
        "CREATE SEQUENCE",
        "OWNED BY",
        "COLLATE pg_catalog.\"C\"",
        "OWNER TO fd_owner",
        "COMMENT ON COLUMN",
        "CREATE POLICY mine",
        "CREATE RULE keep",
        "DISABLE TRIGGER",
        "REVOKE TRUNCATE",
        "GRANT UPDATE (code)",
        "TO PUBLIC",
        "WITH GRANT OPTION",
    ] {
        assert!(first.contains(expected), "missing {expected}:\n{first}");
    }
    session.run("drop table fd.\"Full\" cascade").await.unwrap();
    session.run(&first).await.expect(&first);
    assert_eq!(script(&session, "Full").await, first);
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn inherited_and_partitioned_tables_are_written_as_such() {
    let session = session().await;
    session
        .run("drop schema if exists fd_tree cascade; create schema fd_tree")
        .await
        .unwrap();
    session
        .run(
            "create unlogged table fd_tree.base(a int not null, check (a > 0));
             create table fd_tree.child(b text) inherits (fd_tree.base)",
        )
        .await
        .unwrap();
    let get = |name: &'static str| {
        let session = &session;
        async move {
            let ddl = session.object_ddl("fd_tree", name, ObjectKind::Table);
            ddl.await.unwrap().sql
        }
    };
    let (base, child) = (get("base").await, get("child").await);
    assert!(base.contains("CREATE UNLOGGED TABLE"), "{base}");
    assert!(child.contains("INHERITS (fd_tree.base)") || child.contains("INHERITS (\"fd_tree\""));
    session.run("drop table fd_tree.child").await.unwrap();
    session.run(&child).await.expect(&child);
    assert_eq!(get("child").await, child);
    if session.version().to_string().starts_with('9') {
        return;
    }
    session
        .run(
            "create table fd_tree.sales(day date not null, n int) partition by range (day);
             create table fd_tree.sales_1 partition of fd_tree.sales
               for values from ('2026-01-01') to ('2027-01-01')",
        )
        .await
        .unwrap();
    let sales = get("sales").await;
    assert!(sales.contains("PARTITION BY RANGE (day)") && sales.contains("PARTITION OF"));
    let one = get("sales_1").await;
    assert!(
        one.contains("PARTITION OF") && one.contains("FOR VALUES"),
        "{one}"
    );
    session.run("drop table fd_tree.sales").await.unwrap();
    session.run(&sales).await.expect(&sales);
    assert_eq!(get("sales").await, sales);
}
