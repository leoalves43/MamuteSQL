//! The catalog queries behind `table_extras`. `$1` is the table's oid, `$2` its quoted name; every
//! query returns one statement per row, without the final `;`.
use crate::version::ServerVersion;

pub const COLLATIONS: &str = "select a.attname::text, format('%I.%I', n.nspname, l.collname) \
    from pg_attribute a join pg_type t on t.oid = a.atttypid \
    join pg_collation l on l.oid = a.attcollation join pg_namespace n on n.oid = l.collnamespace \
    where a.attrelid = $1 and a.attnum > 0 and not a.attisdropped \
    and a.attcollation <> t.typcollation order by a.attnum";

pub const OWNED_SEQUENCES: &str = "select n.nspname::text, s.relname::text, \
    format('ALTER SEQUENCE %I.%I OWNED BY %s.%I', n.nspname, s.relname, $2::text, a.attname) \
    from pg_depend d join pg_class s on s.oid = d.objid and s.relkind = 'S' \
    join pg_namespace n on n.oid = s.relnamespace \
    join pg_attribute a on a.attrelid = d.refobjid and a.attnum = d.refobjsubid \
    where d.classid = 'pg_class'::regclass and d.refobjid = $1 and d.deptype = 'a' order by a.attnum";

macro_rules! header_query {
    ($key:literal, $bound:literal) => {
        concat!(
            "select c.relpersistence = 'u', array_to_string(c.reloptions, ', '), \
             (select s.spcname::text from pg_tablespace s where s.oid = c.reltablespace), ",
            $key,
            ", ",
            $bound,
            ", array(select format('%I.%I', n.nspname, p.relname) from pg_inherits i \
               join pg_class p on p.oid = i.inhparent join pg_namespace n on n.oid = p.relnamespace \
               where i.inhrelid = c.oid order by i.inhseqno), \
             array(select a.attname::text from pg_attribute a where a.attrelid = c.oid \
               and a.attnum > 0 and not a.attisdropped and not a.attislocal), \
             array(select k.conname::text from pg_constraint k where k.conrelid = c.oid \
               and not k.conislocal), \
             array(select i.relname::text from pg_index x join pg_class i on i.oid = x.indexrelid \
               join pg_inherits h on h.inhrelid = x.indexrelid where x.indrelid = c.oid) \
             from pg_class c where c.oid = $1"
        )
    };
}

pub fn header(version: ServerVersion) -> &'static str {
    if version.has_identity_columns() {
        header_query!(
            "case when c.relkind = 'p' then pg_get_partkeydef(c.oid) end",
            "case when c.relispartition then pg_get_expr(c.relpartbound, c.oid) end"
        )
    } else {
        header_query!("null::text", "null::text")
    }
}

// PostgreSQL 10: declarative partitions and identity sequences.
const PARTITIONS: &str = "select format('CREATE TABLE %I.%I PARTITION OF %s %s', n.nspname, \
    c.relname, $2::text, pg_get_expr(c.relpartbound, c.oid)) from pg_inherits i \
    join pg_class c on c.oid = i.inhrelid join pg_namespace n on n.oid = c.relnamespace \
    where i.inhparent = $1 and c.relispartition order by c.relname";

const IDENTITY_OPTIONS: &str = "select format('ALTER TABLE %s ALTER COLUMN %I SET INCREMENT BY %s \
    SET MINVALUE %s SET MAXVALUE %s SET START WITH %s SET CACHE %s SET %s', $2::text, a.attname, \
    q.seqincrement, q.seqmin, q.seqmax, q.seqstart, q.seqcache, \
    case when q.seqcycle then 'CYCLE' else 'NO CYCLE' end) \
    from pg_depend d join pg_sequence q on q.seqrelid = d.objid \
    join pg_attribute a on a.attrelid = d.refobjid and a.attnum = d.refobjsubid \
    where d.refobjid = $1 and d.deptype = 'i' and (q.seqincrement <> 1 or q.seqstart <> 1 \
    or q.seqmin <> 1 or q.seqcache <> 1 or q.seqcycle \
    or q.seqmax not in (32767, 2147483647, 9223372036854775807)) order by a.attnum";

pub fn after_table(version: ServerVersion) -> Vec<&'static str> {
    if version.has_identity_columns() {
        vec![IDENTITY_OPTIONS, PARTITIONS]
    } else {
        Vec::new()
    }
}

const OWNER: &str = "select format('ALTER TABLE %s OWNER TO %I', $2::text, \
    pg_get_userbyid(c.relowner)) from pg_class c where c.oid = $1";

// `pg_` column options are the server's own bookkeeping (PostgreSQL 17 has `pg_attver`).
const COLUMN_SETTINGS: &str = "select format('ALTER TABLE %s ALTER COLUMN %I SET %s', $2::text, \
    a.attname, s.setting) from pg_attribute a join pg_type t on t.oid = a.atttypid \
    cross join lateral (values \
      (case when coalesce(a.attstattarget, -1) >= 0 then 'STATISTICS ' || a.attstattarget end), \
      (case when a.attstorage <> t.typstorage then 'STORAGE ' || case a.attstorage \
         when 'p' then 'PLAIN' when 'e' then 'EXTERNAL' when 'm' then 'MAIN' else 'EXTENDED' end end), \
      ((select '(' || string_agg(o, ', ') || ')' from unnest(a.attoptions) as o \
         where o not like 'pg\\_%'))) as s(setting) \
    where a.attrelid = $1 and a.attnum > 0 and not a.attisdropped and s.setting is not null \
    order by a.attnum";

const REPLICA_IDENTITY: &str = "select format('ALTER TABLE %s REPLICA IDENTITY %s', $2::text, \
    case c.relreplident when 'n' then 'NOTHING' when 'f' then 'FULL' \
    else 'USING INDEX ' || (select quote_ident(i.relname) from pg_index x \
      join pg_class i on i.oid = x.indexrelid where x.indrelid = c.oid and x.indisreplident) end) \
    from pg_class c where c.oid = $1 and c.relreplident <> 'd'";

const INDEX_SETTINGS: &str = "select s.statement from pg_index x \
    join pg_class i on i.oid = x.indexrelid join pg_namespace n on n.oid = i.relnamespace \
    cross join lateral (values \
      (case when x.indisclustered then format('ALTER TABLE %s CLUSTER ON %I', $2::text, i.relname) end), \
      ((select format('ALTER INDEX %I.%I SET TABLESPACE %I', n.nspname, i.relname, p.spcname) \
        from pg_tablespace p where p.oid = i.reltablespace))) as s(statement) \
    where x.indrelid = $1 and s.statement is not null order by i.relname";

const EXTENDED_STATISTICS: &str = "select pg_get_statisticsobjdef(s.oid) from pg_statistic_ext s \
    where s.stxrelid = $1 and $2::text is not null order by s.stxname";

const TRIGGER_MODES: &str = "select format('ALTER TABLE %s ENABLE %s TRIGGER %I', $2::text, \
    case t.tgenabled when 'R' then 'REPLICA' else 'ALWAYS' end, t.tgname) from pg_trigger t \
    where t.tgrelid = $1 and not t.tgisinternal and t.tgenabled in ('R', 'A') order by t.tgname";

const RULES: &str = "select s.statement from pg_rewrite r cross join lateral (values \
    (1, rtrim(pg_get_ruledef(r.oid), ';')), \
    (2, case when r.ev_enabled = 'D' then format('ALTER TABLE %s DISABLE RULE %I', $2::text, \
      r.rulename) end)) as s(position, statement) \
    where r.ev_class = $1 and r.rulename <> '_RETURN' and s.statement is not null \
    order by r.rulename, s.position";

const ROW_SECURITY: &str =
    "select format('ALTER TABLE %s %s ROW LEVEL SECURITY', $2::text, s.word) \
    from pg_class c cross join lateral (values (1, case when c.relrowsecurity then 'ENABLE' end), \
    (2, case when c.relforcerowsecurity then 'FORCE' end)) as s(position, word) \
    where c.oid = $1 and s.word is not null order by s.position";

macro_rules! policy_query {
    ($restrictive:literal) => {
        concat!(
            "select format('CREATE POLICY %I ON %s%s FOR %s TO %s%s%s', p.polname, $2::text, ",
            $restrictive,
            ", case p.polcmd when 'r' then 'SELECT' when 'a' then 'INSERT' when 'w' then 'UPDATE' \
               when 'd' then 'DELETE' else 'ALL' end, \
             coalesce((select string_agg(quote_ident(r.rolname), ', ' order by r.rolname) \
               from pg_roles r where r.oid = any (p.polroles)), 'PUBLIC'), \
             coalesce(' USING (' || pg_get_expr(p.polqual, p.polrelid) || ')', ''), \
             coalesce(' WITH CHECK (' || pg_get_expr(p.polwithcheck, p.polrelid) || ')', '')) \
             from pg_policy p where p.polrelid = $1 order by p.polname"
        )
    };
}

const COMMENTS: &str = "select format('COMMENT ON %s IS %L', s.object, s.note) from (\
    select 1 as position, 0 as item, 'TABLE ' || $2::text as object, \
      obj_description($1, 'pg_class') as note \
    union all select 2, a.attnum, format('COLUMN %s.%I', $2::text, a.attname), \
      col_description($1, a.attnum) from pg_attribute a \
      where a.attrelid = $1 and a.attnum > 0 and not a.attisdropped \
    union all select 3, 0, format('CONSTRAINT %I ON %s', k.conname, $2::text), \
      obj_description(k.oid, 'pg_constraint') from pg_constraint k where k.conrelid = $1 \
    union all select 4, 0, format('INDEX %I.%I', n.nspname, i.relname), \
      obj_description(i.oid, 'pg_class') from pg_index x join pg_class i on i.oid = x.indexrelid \
      join pg_namespace n on n.oid = i.relnamespace where x.indrelid = $1 \
    union all select 5, 0, format('TRIGGER %I ON %s', t.tgname, $2::text), \
      obj_description(t.oid, 'pg_trigger') from pg_trigger t \
      where t.tgrelid = $1 and not t.tgisinternal \
    union all select 6, 0, format('RULE %I ON %s', r.rulename, $2::text), \
      obj_description(r.oid, 'pg_rewrite') from pg_rewrite r where r.ev_class = $1 \
    union all select 7, 0, format('POLICY %I ON %s', p.polname, $2::text), \
      obj_description(p.oid, 'pg_policy') from pg_policy p where p.polrelid = $1 \
    union all select 8, 0, format('SEQUENCE %I.%I', n.nspname, q.relname), \
      obj_description(q.oid, 'pg_class') from pg_depend d \
      join pg_class q on q.oid = d.objid and q.relkind = 'S' \
      join pg_namespace n on n.oid = q.relnamespace where d.refobjid = $1 and d.deptype = 'a') s \
    where s.note is not null order by s.position, s.item, s.object";

// An owner may have given up some of its own privileges; only a non-null ACL can say so.
const OWNER_REVOKES: &str = "select format('REVOKE %s ON TABLE %s FROM %I', \
    string_agg(d.privilege_type, ', ' order by d.privilege_type), $2::text, \
    pg_get_userbyid(d.relowner)) from (select c.relowner, c.relacl, \
    (aclexplode(acldefault('r', c.relowner))).* from pg_class c where c.oid = $1) d \
    where d.relacl is not null and d.grantee = d.relowner and not exists (\
      select 1 from aclexplode(d.relacl) x where x.grantee = d.relowner \
      and x.privilege_type = d.privilege_type) group by d.relowner";

// The table, then the sequences of its `serial` columns, then single columns.
const GRANTS: &str = "select format('GRANT %s ON %s TO %s%s', \
    string_agg(g.privilege_type || g.columns, ', ' order by g.privilege_type), g.object, \
    case when g.grantee = 0 then 'PUBLIC' else quote_ident(pg_get_userbyid(g.grantee)) end, \
    case when g.is_grantable then ' WITH GRANT OPTION' else '' end) from (\
    select 1 as position, 'TABLE ' || $2::text as object, '' as columns, c.relowner, \
      (aclexplode(c.relacl)).* from pg_class c where c.oid = $1 \
    union all select 2, format('SEQUENCE %I.%I', n.nspname, q.relname), '', q.relowner, \
      (aclexplode(q.relacl)).* from pg_depend d \
      join pg_class q on q.oid = d.objid and q.relkind = 'S' \
      join pg_namespace n on n.oid = q.relnamespace where d.refobjid = $1 and d.deptype = 'a' \
    union all select 3, 'TABLE ' || $2::text, format(' (%I)', a.attname), c.relowner, \
      (aclexplode(a.attacl)).* from pg_attribute a join pg_class c on c.oid = a.attrelid \
      where a.attrelid = $1 and a.attnum > 0 and not a.attisdropped) g \
    where g.grantee <> g.relowner group by g.position, g.object, g.grantee, g.is_grantable \
    order by g.position, g.object, 1";

/// Owner first, privileges last; extended statistics and restrictive policies need 10.
pub fn settings(version: ServerVersion) -> Vec<&'static str> {
    let modern = version.has_identity_columns();
    let policies = if modern {
        policy_query!("case when p.polpermissive then '' else ' AS RESTRICTIVE' end")
    } else {
        policy_query!("''::text")
    };
    let mut queries = vec![OWNER, COLUMN_SETTINGS, REPLICA_IDENTITY, INDEX_SETTINGS];
    if modern {
        queries.push(EXTENDED_STATISTICS);
    }
    queries.extend([
        TRIGGER_MODES,
        RULES,
        ROW_SECURITY,
        policies,
        COMMENTS,
        OWNER_REVOKES,
        GRANTS,
    ]);
    queries
}
