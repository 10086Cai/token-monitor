mod commands;
mod db;
mod services;
mod tray;

use db::{StoreState, JsonStore};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("failed to get app data dir");
            let store = JsonStore::new(app_dir);
            app.manage(StoreState(std::sync::Mutex::new(store)));

            tray::setup_tray(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::account::add_account,
            commands::account::remove_account,
            commands::account::list_accounts,
            commands::account::update_account,
            commands::poll::refresh_balance,
            commands::poll::refresh_all,
            commands::poll::get_snapshots,
            commands::poll::save_manual_balance,
            commands::poll::save_model_usage,
            commands::poll::get_model_usage,
            commands::config::get_config,
            commands::config::set_config,
            commands::platform::sync_platform_usage,
            commands::platform::get_platform_user_summary,
            commands::platform::debug_check_token,
            commands::platform::debug_raw_usage,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
