use crate::db::{models::{BalanceSnapshot, ModelUsage}, StoreState};
use crate::services;
use serde::Serialize;
use tauri::State;

#[derive(Debug, Serialize)]
pub struct BalanceResult {
    pub account_id: String,
    pub platform: String,
    pub balance: Option<f64>,
    pub currency: String,
    pub error: Option<String>,
}

#[tauri::command]
pub async fn refresh_balance(account_id: String, state: State<'_, StoreState>) -> Result<BalanceResult, String> {
    let (id, platform, api_key, base_url) = {
        let store = state.0.lock().map_err(|e| e.to_string())?;
        let acc = store.get_account(&account_id).ok_or("account not found")?;
        (acc.id, acc.platform, acc.api_key, acc.base_url)
    };

    let result = match platform.as_str() {
        "deepseek" => services::deepseek::get_balance(&api_key, base_url.as_deref()).await,
        _ => Err(format!("unsupported platform: {}", platform)),
    };

    let (balance, currency, error) = match result {
        Ok(b) => (Some(b.0), b.1, None),
        Err(e) => (None, "CNY".to_string(), Some(e)),
    };

    // 快照记录已禁用：不再自动记录余额历史

    Ok(BalanceResult {
        account_id: id,
        platform,
        balance,
        currency,
        error,
    })
}

#[tauri::command]
pub async fn refresh_all(state: State<'_, StoreState>) -> Result<Vec<BalanceResult>, String> {
    let accounts = {
        let store = state.0.lock().map_err(|e| e.to_string())?;
        store.list_accounts()
    };

    let mut results = Vec::new();
    for acc in accounts {
        let result = refresh_balance_inner(&acc.id, &acc.platform, &acc.api_key, acc.base_url.as_deref(), &state).await;
        results.push(result);
    }
    Ok(results)
}

async fn refresh_balance_inner(
    account_id: &str,
    platform: &str,
    api_key: &str,
    base_url: Option<&str>,
    _state: &State<'_, StoreState>,
) -> BalanceResult {
    let result = match platform {
        "deepseek" => services::deepseek::get_balance(api_key, base_url).await,
        _ => Err(format!("unsupported platform: {}", platform)),
    };

    let (balance, currency, error) = match result {
        Ok(b) => (Some(b.0), b.1, None),
        Err(e) => (None, "CNY".to_string(), Some(e)),
    };

    // 快照记录已禁用：不再自动记录余额历史

    BalanceResult {
        account_id: account_id.to_string(),
        platform: platform.to_string(),
        balance,
        currency,
        error,
    }
}

#[tauri::command]
pub fn get_snapshots(account_id: String, state: State<'_, StoreState>) -> Result<Vec<BalanceSnapshot>, String> {
    let store = state.0.lock().map_err(|e| e.to_string())?;
    Ok(store.snapshots_for_account(&account_id))
}

#[tauri::command]
pub fn save_manual_balance(
    account_id: String,
    balance: f64,
    currency: String,
    _state: State<'_, StoreState>,
) -> Result<BalanceSnapshot, String> {
    // 快照记录已禁用：不再记录余额历史
    let snap = BalanceSnapshot {
        account_id: account_id.clone(),
        balance: Some(balance),
        currency,
        queried_at: chrono::Utc::now().to_rfc3339(),
    };
    Ok(snap)
}

#[tauri::command]
pub fn save_model_usage(
    account_id: String,
    model: String,
    prompt_tokens: i64,
    completion_tokens: i64,
    cost: f64,
    state: State<'_, StoreState>,
) -> Result<ModelUsage, String> {
    let store = state.0.lock().map_err(|e| e.to_string())?;
    let usage = ModelUsage {
        account_id: account_id.clone(),
        model,
        prompt_tokens,
        completion_tokens,
        total_tokens: prompt_tokens + completion_tokens,
        cost,
        recorded_at: chrono::Utc::now().to_rfc3339(),
    };
    store.add_usage(usage.clone());
    Ok(usage)
}

#[tauri::command]
pub fn get_model_usage(account_id: String, state: State<'_, StoreState>) -> Result<Vec<ModelUsage>, String> {
    let store = state.0.lock().map_err(|e| e.to_string())?;
    Ok(store.usage_for_account(&account_id))
}
