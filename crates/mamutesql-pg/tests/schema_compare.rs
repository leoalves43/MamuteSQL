//! Spec 015 against a live server: compare two seeded schemas, run the generated script on the
//! target and compare again. Run via `scripts/test-integration.sh`.
use mamutesql_core::connection::SslMode;
use mamutesql_core::diff_script::build_script;
use mamutesql_core::driver::ConnectionParams;
use mamutesql_core::schema_diff::{diff_schemas, Change, DiffKind, Difference};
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

const SOURCE: &str = "drop schema if exists cmp_src cascade; create schema cmp_src;
create table cmp_src.people(id int primary key, name text, email text default 'x');
create index people_name on cmp_src.people(name);
create table cmp_src.orders(id serial primary key, person int references cmp_src.people(id));
create view cmp_src.v as select name, id from cmp_src.people;
create function cmp_src.f(a int) returns int language sql as 'select a + 1';
create function cmp_src.trg() returns trigger language plpgsql as 'begin return new; end';
create trigger t_people before insert on cmp_src.people
  for each row execute procedure cmp_src.trg();
create sequence cmp_src.sq increment by 2";

const TARGET: &str = "drop schema if exists cmp_dst cascade; create schema cmp_dst;
create table cmp_dst.people(id bigint primary key, name text, old_col int);
create table cmp_dst.gone(id int);
create view cmp_dst.v as select name from cmp_dst.people;
create function cmp_dst.f(a int) returns int language sql as 'select a';
create sequence cmp_dst.sq";

async fn compare(session: &PgSession) -> Vec<Difference> {
    let source = session.schema_snapshot("cmp_src").await.unwrap();
    let target = session.schema_snapshot("cmp_dst").await.unwrap();
    diff_schemas(&source.without_own_schema(), &target.without_own_schema()).unwrap()
}

fn find<'a>(found: &'a [Difference], kind: DiffKind, name: &str) -> &'a Difference {
    found
        .iter()
        .find(|d| d.kind == kind && d.name == name)
        .unwrap_or_else(|| {
            panic!(
                "no {kind:?} {name} in {:?}",
                found.iter().map(|d| &d.id).collect::<Vec<_>>()
            )
        })
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn the_script_makes_the_target_match_the_source() {
    let session = session().await;
    session.run(SOURCE).await.unwrap();
    session.run(TARGET).await.unwrap();
    let found = compare(&session).await;
    assert_eq!(
        find(&found, DiffKind::Table, "orders").change,
        Change::OnlyInSource
    );
    assert_eq!(
        find(&found, DiffKind::Table, "gone").change,
        Change::OnlyInTarget
    );
    assert_eq!(
        find(&found, DiffKind::Column, "email").change,
        Change::OnlyInSource
    );
    assert_eq!(
        find(&found, DiffKind::Column, "old_col").change,
        Change::OnlyInTarget
    );
    assert_eq!(
        find(&found, DiffKind::Column, "id").change,
        Change::Different
    );
    assert_eq!(find(&found, DiffKind::View, "v").change, Change::Different);
    assert_eq!(
        find(&found, DiffKind::Trigger, "t_people").change,
        Change::OnlyInSource
    );
    assert_eq!(
        find(&found, DiffKind::Index, "people_name").change,
        Change::OnlyInSource
    );

    let script = build_script("postgres", "cmp_dst", &found);
    session
        .run(&script)
        .await
        .unwrap_or_else(|e| panic!("{e}\n{script}"));
    let after = compare(&session).await;
    assert!(after.is_empty(), "left over: {after:?}\n{script}");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a Postgres server"]
async fn comparing_changes_nothing_and_a_schema_equals_itself() {
    let session = session().await;
    let seed = "drop schema if exists cmp_self cascade; create schema cmp_self; \
                create table cmp_self.t(id serial primary key, n text unique)";
    session.run(seed).await.unwrap();
    let once = session.schema_snapshot("cmp_self").await.unwrap();
    let twice = session.schema_snapshot("cmp_self").await.unwrap();
    assert_eq!(once, twice);
    assert!(diff_schemas(&once, &twice).unwrap().is_empty());
}
