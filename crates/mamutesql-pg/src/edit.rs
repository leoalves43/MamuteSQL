//! Which table row is behind each result row, and saving edited cells (spec 005).
use crate::session::{driver_error, PgSession};
use mamutesql_core::driver::DriverError;
use mamutesql_core::result_filter::filterable;
use serde::Serialize;
use serde_json::Value;

const RELATION: &str = "select n.nspname::text, c.relname::text, c.relkind::text from pg_class c \
     join pg_namespace n on n.oid = c.relnamespace where c.oid = $1";
// to_jsonb: attgenerated (12+) and indnkeyatts (11+) do not exist on 9.6.
const ATTRIBUTES: &str = "select a.attnum, a.attname::text, a.attnotnull, \
     coalesce(to_jsonb(a) ->> 'attgenerated', '') <> '', \
     coalesce(to_jsonb(a) ->> 'attidentity', '') = 'a' from pg_attribute a \
     where a.attrelid = $1 and a.attnum > 0 and not a.attisdropped";
const UNIQUE_INDEXES: &str = "select i.indisprimary, \
     (string_to_array(i.indkey::text, ' ')::int2[]) \
     [1:coalesce((to_jsonb(i) ->> 'indnkeyatts')::int, i.indnatts)] \
     from pg_index i where i.indrelid = $1 and i.indisunique and i.indisvalid \
     and i.indpred is null and i.indexprs is null order by i.indisprimary desc, i.indexrelid";

/// One result column: its table column, if it has one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EditColumn {
    pub name: Option<String>,
    pub editable: bool,
    pub key: bool,
    /// A new row may carry a value: key columns too, generated ones never.
    pub insertable: bool,
}

/// One change to run, with the words that point the user to its row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowStatement {
    pub row: String,
    pub sql: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct EditInfo {
    pub schema: String,
    pub table: String,
    pub columns: Vec<EditColumn>,
    /// False when the table has no usable key and the user must pick the identifying columns.
    pub indexed_key: bool,
    pub refusal: Option<String>,
}

struct Attribute {
    number: i16,
    name: String,
    not_null: bool,
    generated: bool,
    /// `GENERATED ALWAYS AS IDENTITY`: the server numbers it and refuses a typed value.
    numbered: bool,
}

struct UniqueIndex {
    primary: bool,
    columns: Vec<i16>,
}

fn refused(reason: impl Into<String>) -> EditInfo {
    EditInfo {
        refusal: Some(reason.into()),
        ..EditInfo::default()
    }
}

impl PgSession {
    /// Describes the result of `sql` without running it.
    pub async fn edit_info(&self, sql: &str) -> Result<EditInfo, DriverError> {
        if let Err(error) = filterable(sql) {
            return Ok(refused(error.to_string()));
        }
        let statement = self.client.prepare(sql).await.map_err(failed)?;
        // Per result column: the table and attribute it was read from; expressions have none.
        let origins: Vec<Option<(u32, i16)>> = statement
            .columns()
            .iter()
            .map(|column| Some((column.table_oid()?, column.column_id()?)))
            .collect();
        let mut tables: Vec<u32> = origins.iter().flatten().map(|origin| origin.0).collect();
        tables.sort_unstable();
        tables.dedup();
        let [table] = tables[..] else {
            return Ok(refused("the result must read columns of exactly one table"));
        };
        if self.reads_a_table_twice(sql).await? {
            return Ok(refused(
                "a table is read more than once, so a row cannot be told apart",
            ));
        }
        let numbers: Vec<Option<i16>> = origins.iter().map(|origin| origin.map(|o| o.1)).collect();
        self.describe_table(table, &numbers).await
    }

    async fn describe_table(
        &self,
        table: u32,
        numbers: &[Option<i16>],
    ) -> Result<EditInfo, DriverError> {
        let relation = self
            .client
            .query(RELATION, &[&table])
            .await
            .map_err(failed)?;
        let Some(relation) = relation.first() else {
            return Ok(refused("the table no longer exists"));
        };
        let (schema, name): (String, String) = (relation.get(0), relation.get(1));
        if !["r", "p"].contains(&relation.get::<_, String>(2).as_str()) {
            return Ok(refused(format!("{schema}.{name} is not a table")));
        }
        let attributes = self.attributes(table).await?;
        let indexes = self.unique_indexes(table).await?;
        Ok(match choose_key(&attributes, &indexes, numbers) {
            Err(reason) => refused(reason),
            Ok(key) => EditInfo {
                columns: edit_columns(&attributes, numbers, &key),
                indexed_key: !key.is_empty(),
                schema,
                table: name,
                refusal: None,
            },
        })
    }

    async fn attributes(&self, table: u32) -> Result<Vec<Attribute>, DriverError> {
        let rows = self
            .client
            .query(ATTRIBUTES, &[&table])
            .await
            .map_err(failed)?;
        Ok(rows
            .iter()
            .map(|row| Attribute {
                number: row.get(0),
                name: row.get(1),
                not_null: row.get(2),
                generated: row.get(3),
                numbered: row.get(4),
            })
            .collect())
    }

    async fn unique_indexes(&self, table: u32) -> Result<Vec<UniqueIndex>, DriverError> {
        let rows = self
            .client
            .query(UNIQUE_INDEXES, &[&table])
            .await
            .map_err(failed)?;
        Ok(rows
            .iter()
            .map(|row| UniqueIndex {
                primary: row.get(0),
                columns: row.get(1),
            })
            .collect())
    }

    /// A self-join returns columns of one table that belong to different rows.
    async fn reads_a_table_twice(&self, sql: &str) -> Result<bool, DriverError> {
        let explain = format!("explain (verbose, format json) {sql}");
        let sets = self.run(&explain).await?;
        let text: String = sets
            .iter()
            .flat_map(|set| set.rows.iter().flatten().flatten())
            .cloned()
            .collect();
        let plan: Value = serde_json::from_str(&text).map_err(|error| DriverError {
            operation: "edit_info",
            reason: format!("unreadable plan {text:?}: {error}"),
        })?;
        let mut scanned = Vec::new();
        scanned_tables(&plan, &mut scanned);
        let total = scanned.len();
        scanned.sort_unstable();
        scanned.dedup();
        Ok(scanned.len() < total)
    }

    /// Runs the changes in one transaction; each must change exactly one row. Use a session of its
    /// own: committing on the tab's session would commit whatever the user left open there.
    pub async fn apply_edits(&self, statements: &[RowStatement]) -> Result<(), DriverError> {
        self.run("begin; set local lock_timeout = '10s'").await?;
        for statement in statements {
            let problem = match self.run(&statement.sql).await {
                Ok(sets) => not_one_row(sets.first().map_or(0, |set| set.rows_affected)),
                Err(error) => Some(error.reason),
            };
            if let Some(problem) = problem {
                self.run("rollback").await?;
                return Err(not_saved(&format!("{}: {problem}", statement.row)));
            }
        }
        // A deferred constraint only fails here; Postgres has then already rolled back.
        self.run("commit")
            .await
            .map_err(|error| not_saved(&error.reason))?;
        Ok(())
    }
}

fn not_saved(problem: &str) -> DriverError {
    DriverError {
        operation: "save_edits",
        reason: format!("{problem}. Nothing was saved."),
    }
}

fn not_one_row(changed: u64) -> Option<String> {
    (changed != 1).then(|| {
        format!(
            "expected to change exactly 1 row but matched {changed}; it was changed or removed \
             since it was read, or the chosen key does not identify it"
        )
    })
}

fn failed(error: tokio_postgres::Error) -> DriverError {
    driver_error("edit_info", &error)
}

fn scanned_tables(node: &Value, found: &mut Vec<(String, String)>) {
    match node {
        Value::Array(items) => items.iter().for_each(|item| scanned_tables(item, found)),
        Value::Object(fields) => {
            if let Some(name) = fields.get("Relation Name").and_then(Value::as_str) {
                let schema = fields.get("Schema").and_then(Value::as_str).unwrap_or("");
                found.push((schema.to_string(), name.to_string()));
            }
            fields
                .values()
                .for_each(|value| scanned_tables(value, found));
        }
        _ => {}
    }
}

/// The attribute numbers that identify a row; empty when the user has to choose.
fn choose_key(
    attributes: &[Attribute],
    indexes: &[UniqueIndex],
    numbers: &[Option<i16>],
) -> Result<Vec<i16>, String> {
    let selected: Vec<i16> = numbers.iter().flatten().copied().collect();
    if (1..selected.len()).any(|at| selected[..at].contains(&selected[at])) {
        return Err("the same table column appears twice in the result".to_string());
    }
    let present = |index: &&UniqueIndex| index.columns.iter().all(|c| selected.contains(c));
    let not_null = |index: &&UniqueIndex| {
        index
            .columns
            .iter()
            .all(|number| attributes.iter().any(|a| a.number == *number && a.not_null))
    };
    if let Some(primary) = indexes.iter().find(|index| index.primary) {
        if present(&primary) {
            return Ok(primary.columns.clone());
        }
        let names: Vec<&str> = attributes
            .iter()
            .filter(|a| primary.columns.contains(&a.number))
            .map(|a| a.name.as_str())
            .collect();
        return Err(format!(
            "add the primary key ({}) to the result to edit it",
            names.join(", ")
        ));
    }
    let unique = indexes.iter().filter(not_null).find(present);
    Ok(unique
        .map(|index| index.columns.clone())
        .unwrap_or_default())
}

fn edit_columns(attributes: &[Attribute], numbers: &[Option<i16>], key: &[i16]) -> Vec<EditColumn> {
    numbers
        .iter()
        .map(|number| {
            let attribute = attributes.iter().find(|a| Some(a.number) == *number);
            let is_key = attribute.is_some_and(|a| key.contains(&a.number));
            EditColumn {
                name: attribute.map(|a| a.name.clone()),
                editable: attribute.is_some_and(|a| !a.generated) && !is_key,
                key: is_key,
                insertable: attribute.is_some_and(|a| !a.generated && !a.numbered),
            }
        })
        .collect()
}
