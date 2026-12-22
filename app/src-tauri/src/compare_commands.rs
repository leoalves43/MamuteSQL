//! Spec 015: compare two schemas of one server and write the script that evens them.
//! Reads the catalog only; the sessions it opens are read-only and closed when done, so it is
//! allowed on read-only connections. The script is returned as text, never run here.
use crate::live::{self, LiveSession};
use crate::service::ConnectionService;
use mamutesql_core::diff_script::build_script;
use mamutesql_core::schema_diff::{diff_schemas, Difference};
use serde::Deserialize;
use tauri::State;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SchemaRef {
    pub database: String,
    pub schema: String,
}

pub(crate) fn refuse_same_schema(source: &SchemaRef, target: &SchemaRef) -> Result<(), String> {
    if source == target {
        return Err(format!(
            "source and target are both {}.{}; expected two different schemas",
            source.database, source.schema
        ));
    }
    Ok(())
}

async fn read_only_session(
    service: &ConnectionService,
    server_id: &str,
    database: &str,
) -> Result<LiveSession, String> {
    let params = service.params_for_server(server_id, database)?;
    let session = live::connect(params, service.ssh_for_server(server_id)).await?;
    session
        .set_read_only()
        .await
        .map_err(|error| error.to_string())?;
    Ok(session)
}

/// The schemas of one database, for the pickers.
#[tauri::command]
pub async fn compare_schema_names(
    service: State<'_, ConnectionService>,
    server_id: String,
    database: String,
) -> Result<Vec<String>, String> {
    let session = read_only_session(&service, &server_id, &database).await?;
    session
        .list_schemas()
        .await
        .map_err(|error| error.to_string())
}

/// What differs, with the statements that remove each difference from the target.
#[tauri::command]
pub async fn compare_schemas(
    service: State<'_, ConnectionService>,
    server_id: String,
    source: SchemaRef,
    target: SchemaRef,
) -> Result<Vec<Difference>, String> {
    refuse_same_schema(&source, &target)?;
    let from = read_only_session(&service, &server_id, &source.database).await?;
    let to = read_only_session(&service, &server_id, &target.database).await?;
    let wanted = from
        .schema_snapshot(&source.schema)
        .await
        .map_err(|error| error.to_string())?;
    let present = to
        .schema_snapshot(&target.schema)
        .await
        .map_err(|error| error.to_string())?;
    diff_schemas(&wanted.without_own_schema(), &present.without_own_schema())
}

/// The script for the differences the owner left ticked.
#[tauri::command]
pub fn compare_script(target: SchemaRef, chosen: Vec<Difference>) -> String {
    build_script(&target.database, &target.schema, &chosen)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(database: &str, schema: &str) -> SchemaRef {
        SchemaRef {
            database: database.into(),
            schema: schema.into(),
        }
    }

    #[test]
    fn the_same_schema_twice_is_refused_with_its_name() {
        let same = reference("shop", "public");
        let error = refuse_same_schema(&same, &same).unwrap_err();
        assert!(error.contains("shop.public"));
        assert!(refuse_same_schema(&same, &reference("shop", "stage")).is_ok());
        assert!(refuse_same_schema(&same, &reference("other", "public")).is_ok());
    }
}
