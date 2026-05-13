use crate::services::deepseek_platform;
use crate::db::StoreState;
use serde::Serialize;
use tauri::State;

#[derive(Debug, Serialize)]
pub struct PlatformUsage {
    pub monthly_cost: f64,
    pub currency: String,
    pub details: Vec<PlatformUsageDetail>,
}

#[derive(Debug, Serialize, Clone)]
pub struct PlatformUsageDetail {
    pub date: String,
    pub model: String,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub total_tokens: i64,
    pub cost: f64,
}

/// 调试：检查 token 是否已保存
#[tauri::command]
pub fn debug_check_token(state: State<'_, StoreState>) -> Result<serde_json::Value, String> {
    let store = state.0.lock().map_err(|e| e.to_string())?;
    let config = store.get_config();
    let token = config.platform_token.clone().unwrap_or_default();
    let masked = if token.len() > 10 {
        format!("{}...{} (len={})", &token[..6], &token[token.len()-4..], token.len())
    } else if token.is_empty() {
        "EMPTY".to_string()
    } else {
        format!("(len={})", token.len())
    };
    Ok(serde_json::json!({
        "has_token": !token.is_empty(),
        "token_preview": masked,
    }))
}

/// 同步 DeepSeek 平台消费数据
///
/// 同时调用 usage/amount 和 usage/cost 两个接口。
/// 总金额优先使用 cost 接口的 total_cost（与明细一致），
/// 若 cost 接口失败则 fallback 到 amount 接口。
#[tauri::command]
pub async fn sync_platform_usage(
    month: u32,
    year: u32,
    state: State<'_, StoreState>,
) -> Result<PlatformUsage, String> {
    // 从配置获取平台 token
    let platform_token = {
        let store = state.0.lock().map_err(|e| e.to_string())?;
        let config = store.get_config();
        config.platform_token.clone().unwrap_or_default()
    };

    if platform_token.is_empty() {
        return Err("未配置 DeepSeek 平台 Token，请在设置中配置".to_string());
    }

    // 同时调用两个接口
    let (amount_result, cost_result) = tokio::join!(
        deepseek_platform::get_usage_amount(&platform_token, month, year),
        deepseek_platform::get_usage_cost(&platform_token, month, year),
    );

    // 获取消费明细，同时从 cost 结果中提取总额
    let mut monthly_cost: f64 = 0.0;
    let mut details = Vec::new();
    let mut currency = "CNY".to_string();

    match cost_result {
        Ok(cr) => {
            // 优先用 cost 接口的 total_cost，它和 details 明细一致
            monthly_cost = cr.total_cost;
            currency = cr.currency.clone();
            details = cr.details.into_iter().map(|d| PlatformUsageDetail {
                date: d.date,
                model: d.model,
                prompt_tokens: d.prompt_tokens,
                completion_tokens: d.completion_tokens,
                total_tokens: d.total_tokens,
                cost: d.cost,
            }).collect();
        }
        Err(_e) => {
        }
    }

    // 如果 cost 接口没有返回合理的总额，用 amount 接口的值（token 数量）
    if monthly_cost == 0.0 {
        match amount_result {
            Ok(ar) => {
                // ar.amount 是 token 数量，不是金额
                monthly_cost = ar.amount;
                currency = String::new(); // 空字符串表示这是 token 数量
            }
            Err(_e) => {
                return Err("消费数据获取失败: cost接口和amount接口均失败".to_string());
            }
        }
    }

    Ok(PlatformUsage {
        monthly_cost,
        currency,
        details,
    })
}

/// 调试：返回 usage/amount 和 usage/cost 的原始响应
#[tauri::command]
pub async fn debug_raw_usage(
    month: u32,
    year: u32,
    state: State<'_, StoreState>,
) -> Result<serde_json::Value, String> {
    let platform_token = {
        let store = state.0.lock().map_err(|e| e.to_string())?;
        let config = store.get_config();
        config.platform_token.clone().unwrap_or_default()
    };

    if platform_token.is_empty() {
        return Err("未配置 Token".to_string());
    }

    let amount_resp = deepseek_platform::api_get_raw(&platform_token, &format!("usage/amount?month={}&year={}", month, year)).await;
    let cost_resp = deepseek_platform::api_get_raw(&platform_token, &format!("usage/cost?month={}&year={}", month, year)).await;

    Ok(serde_json::json!({
        "amount_raw": amount_resp.unwrap_or_else(|e| serde_json::json!({"error": e})),
        "cost_raw": cost_resp.unwrap_or_else(|e| serde_json::json!({"error": e})),
    }))
}

/// 获取用户摘要（余额）
#[tauri::command]
pub async fn get_platform_user_summary(
    state: State<'_, StoreState>,
) -> Result<serde_json::Value, String> {
    let platform_token = {
        let store = state.0.lock().map_err(|e| e.to_string())?;
        let config = store.get_config();
        config.platform_token.clone().unwrap_or_default()
    };

    if platform_token.is_empty() {
        return Err("未配置 DeepSeek 平台 Token，请在设置中配置".to_string());
    }

    let summary = deepseek_platform::get_user_summary(&platform_token).await?;
    serde_json::to_value(&summary).map_err(|e| e.to_string())
}
