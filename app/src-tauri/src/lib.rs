//! Tauri shell: wires the UI to the Rust core. Logic lives in `service`; `commands` is a thin adapter.
mod ai;
mod backup_commands;
mod column_commands;
mod commands;
mod compare_commands;
mod copy_commands;
mod edit_commands;
mod er_commands;
mod import_commands;
mod live;
mod monitor_commands;
mod object_commands;
mod server_config_commands;
mod service;
mod sessions;
mod settings_file;
mod table_commands;
mod update_commands;

use ai::AiService;
use live::LiveSession;
use mamutesql_store::keyring_store::KeyringSecretStore;
use mamutesql_store::paths::default_book_path;
use service::ConnectionService;
use sessions::SessionRegistry;
use std::sync::Arc;

const KEYRING_SERVICE: &str = "mamutesql";

pub fn run() {
    // Every session reports to this one monitor, which records only while its window is open.
    let monitor = Arc::new(monitor_commands::SqlMonitor::default());
    live::install_sql_sink(monitor.clone());
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(SessionRegistry::<LiveSession>::default())
        .manage(AiService::cli_default())
        .manage(import_commands::ImportRegistry::default())
        .manage(backup_commands::Jobs::default())
        .manage(copy_commands::CopyRegistry::default())
        .manage(monitor)
        .setup(|app| {
            let path = default_book_path()
                .ok_or("cannot locate a config directory: set HOME or XDG_CONFIG_HOME")?;
            let secrets = Arc::new(KeyringSecretStore::new(KEYRING_SERVICE));
            tauri::Manager::manage(app, ConnectionService::open(path, secrets)?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_servers,
            commands::save_server,
            commands::delete_server,
            commands::probe_server,
            commands::open_session,
            commands::close_session,
            commands::query_params,
            commands::run_query,
            commands::cancel_query,
            commands::list_schemas,
            commands::get_search_path,
            commands::set_search_path,
            commands::list_columns,
            commands::check_sql,
            commands::export_query,
            commands::list_objects,
            commands::object_ddl,
            object_commands::object_signatures,
            object_commands::object_change_script,
            object_commands::drop_dependents,
            object_commands::apply_object_change,
            object_commands::table_triggers,
            object_commands::trigger_change_script,
            object_commands::apply_trigger_change,
            commands::split_script,
            commands::table_definition,
            commands::search_metadata,
            commands::dependency_tree,
            commands::maintenance_script,
            settings_file::write_settings_file,
            commands::list_roles,
            commands::list_activity,
            commands::list_prepared_transactions,
            commands::signal_backend,
            commands::prepared_script,
            commands::object_privileges,
            commands::role_script,
            commands::grant_script,
            commands::alter_table_script,
            commands::ai_providers,
            commands::ai_ask,
            import_commands::import_preview,
            import_commands::import_run,
            import_commands::import_cancel,
            edit_commands::edit_info,
            edit_commands::preview_edits,
            edit_commands::save_edits,
            table_commands::table_fields,
            table_commands::table_comment,
            column_commands::column_change_script,
            column_commands::column_dependents,
            column_commands::apply_column_change,
            compare_commands::compare_schema_names,
            compare_commands::compare_schemas,
            compare_commands::compare_script,
            copy_commands::copy_table_names,
            copy_commands::copy_preview,
            copy_commands::copy_run,
            copy_commands::copy_cancel,
            monitor_commands::monitor_start,
            monitor_commands::monitor_stop,
            er_commands::er_diagram,
            server_config_commands::server_settings,
            server_config_commands::setting_script,
            server_config_commands::apply_setting,
            server_config_commands::hba_file,
            server_config_commands::save_hba,
            er_commands::table_links,
            table_commands::table_data_sql,
            table_commands::detail_condition,
            table_commands::detail_count_sql,
            update_commands::can_self_update,
            backup_commands::backup_tools,
            backup_commands::run_backup,
            backup_commands::run_restore,
            backup_commands::cancel_job
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|error| panic!("failed to run MamuteSQL: {error}"));
}
