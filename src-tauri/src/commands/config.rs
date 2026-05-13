use crate::db::{models::AppConfig, StoreState};
use serde::Deserialize;
use tauri::State;

#[tauri::command]
pub fn get_config(state: State<'_, StoreState>) -> Result<AppConfig, String> {
    let store = state.0.lock().map_err(|e| e.to_string())?;
    Ok(store.get_config())
}

#[derive(Debug, Deserialize)]
pub struct SetConfigPayload {
    pub poll_interval_secs: Option<u64>,
    pub alert_threshold: Option<f64>,
    pub minimize_to_tray: Option<bool>,
    pub platform_token: Option<String>,
}

#[tauri::command]
pub fn set_config(payload: SetConfigPayload, state: State<'_, StoreState>) -> Result<AppConfig, String> {
    let store = state.0.lock().map_err(|e| e.to_string())?;
    let mut config = store.get_config();

    if let Some(v) = payload.poll_interval_secs {
        config.poll_interval_secs = v;
    }
    if let Some(v) = payload.alert_threshold {
        config.alert_threshold = v;
    }
    if let Some(v) = payload.minimize_to_tray {
        config.minimize_to_tray = v;
    }
    config.platform_token = payload.platform_token.filter(|s| !s.is_empty());

    store.set_config(config.clone());
    Ok(config)
}
