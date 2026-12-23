//! Spec 016: the data of the ER diagram. Catalog reads on a short-lived read-only session, so it
//! is allowed on read-only connections.
use crate::live;
use crate::service::ConnectionService;
use mamutesql_pg::{ErDiagram, TableLink};
use tauri::State;

#[tauri::command]
pub async fn er_diagram(
    service: State<'_, ConnectionService>,
    server_id: String,
    database: String,
    schema: String,
    views: Option<bool>,
) -> Result<ErDiagram, String> {
    let params = service.params_for_server(&server_id, &database)?;
    let session = live::connect(params, service.ssh_for_server(&server_id)).await?;
    session
        .set_read_only()
        .await
        .map_err(|error| error.to_string())?;
    let catalog = match views {
        Some(true) => session.query_catalog(&schema).await,
        _ => session.er_diagram(&schema).await,
    };
    catalog.map_err(|error| error.to_string())
}

/// Spec 018: the foreign keys of one table, both directions, on a read-only session.
#[tauri::command]
pub async fn table_links(
    service: State<'_, ConnectionService>,
    server_id: String,
    database: String,
    schema: String,
    table: String,
) -> Result<Vec<TableLink>, String> {
    let params = service.params_for_server(&server_id, &database)?;
    let session = live::connect(params, service.ssh_for_server(&server_id)).await?;
    session
        .set_read_only()
        .await
        .map_err(|error| error.to_string())?;
    session
        .table_links(&schema, &table)
        .await
        .map_err(|error| error.to_string())
}
