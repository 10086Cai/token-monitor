use crate::db::{models::Account, StoreState};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::State;

#[derive(Debug, Serialize, Deserialize)]
pub struct AddAccountPayload {
    pub platform: String,
    pub name: String,
    pub api_key: String,
    pub base_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateAccountPayload {
    pub id: String,
    pub name: String,
    pub api_key: String,
    pub base_url: Option<String>,
}

#[tauri::command]
pub fn add_account(payload: AddAccountPayload, state: State<'_, StoreState>) -> Result<Account, String> {
    let id = format!("{}_{}", payload.platform, uuid_simple());
    let now = chrono::Utc::now().to_rfc3339();

    let account = Account {
        id: id.clone(),
        platform: payload.platform,
        name: payload.name,
        api_key: payload.api_key,
        base_url: payload.base_url,
        created_at: now,
    };

    let store = state.0.lock().map_err(|e| e.to_string())?;
    store.save_account(account.clone());

    Ok(account)
}

#[tauri::command]
pub fn remove_account(id: String, state: State<'_, StoreState>) -> Result<(), String> {
    let store = state.0.lock().map_err(|e| e.to_string())?;
    store.remove_account(&id);
    Ok(())
}

#[tauri::command]
pub fn list_accounts(state: State<'_, StoreState>) -> Result<Vec<Account>, String> {
    let store = state.0.lock().map_err(|e| e.to_string())?;
    Ok(store.list_accounts())
}

#[tauri::command]
pub fn update_account(payload: UpdateAccountPayload, state: State<'_, StoreState>) -> Result<Account, String> {
    let store = state.0.lock().map_err(|e| e.to_string())?;
    store.update_account(&payload.id, &payload.name, &payload.api_key, payload.base_url);
    store.get_account(&payload.id).ok_or_else(|| "账户不存在".to_string())
}

static UUID_COUNTER: AtomicU64 = AtomicU64::new(0);

fn uuid_simple() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let counter = UUID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{:x}_{:04x}", millis, counter)
}
