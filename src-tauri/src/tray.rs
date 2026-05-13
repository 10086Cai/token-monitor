use tauri::{
    tray::{TrayIconBuilder, TrayIconEvent},
    Manager,
};

pub fn setup_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let _tray = TrayIconBuilder::new()
        .tooltip("TokenMonitor - Token用量监控")
        .on_tray_icon_event(|tray_icon, event| {
            if let TrayIconEvent::Click { .. } = event {
                let app = tray_icon.app_handle();
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .build(app)?;

    Ok(())
}
