use reqwest::Client;
use serde::{Deserialize, Serialize};

const PLATFORM_BASE_URL: &str = "https://platform.deepseek.com/api/v0";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserSummary {
    pub balance: Option<f64>,
    pub currency: String,
    pub is_available: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UsageAmount {
    pub amount: f64,
    pub currency: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UsageCostDetail {
    pub date: String,
    pub model: String,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub total_tokens: i64,
    pub cost: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UsageCost {
    pub total_cost: f64,
    pub currency: String,
    pub details: Vec<UsageCostDetail>,
}

/// 通用 GET 请求，自动处理 biz_code/biz_data 和 code/data 两种包装格式
///
/// 响应嵌套层级:
///   外层 {"code":0, "data": {"biz_code":0, "biz_data": {...}}}
///   内层 {"biz_code":0, "biz_data": {...}}   ← 也可能直接出现
#[allow(dead_code)]
async fn api_get(platform_token: &str, path: &str) -> Result<serde_json::Value, String> {
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("client init failed: {}", e))?;

    let url = format!("{}/{}", PLATFORM_BASE_URL, path);
    let resp = client
        .get(&url)
        .header("Authorization", format!("Bearer {}", platform_token))
        .header("Accept", "application/json")
        .header("X-App-Version", "1.0.0")
        .send()
        .await
        .map_err(|e| format!("request failed: {} | url: {}", e, url))?;

    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();

    // 1. 检查 HTTP 错误
    if !status.is_success() {
        // 429 / WAF 拦截：返回 HTML 页面而非 JSON
        if text.starts_with("<!DOCTYPE") || text.starts_with("<html") {
            return Err(format!(
                "DeepSeek 平台请求被拦截 (HTTP {}), 请稍后重试或检查 Token 是否有效",
                status
            ));
        }
        return Err(format!("HTTP {} | url: {} | body: {}", status, url, &text[..text.len().min(200)]));
    }

    // 2. 检查是否返回了非 JSON（WAF 可能在 200 状态码下也返回 HTML）
    let trimmed = text.trim_start();
    if trimmed.starts_with("<!DOCTYPE") || trimmed.starts_with("<html") {
        return Err(format!(
            "DeepSeek 平台返回了非 JSON 响应 (可能被 WAF 拦截), URL: {}",
            url
        ));
    }

    // 3. 解析 JSON
    let body: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| format!("JSON parse failed: {} | raw: {}", e, &text[..text.len().min(300)]))?;

    // 4. 检查错误码 — 兼容两层嵌套:
    //    a) 外层 {"code":0, "data":{"biz_code":0, "biz_data":...}}
    //    b) 直接  {"biz_code":0, "biz_data":...}
    //
    //    先看外层 code，如果外层 code!=0 直接报错。
    //    如果外层 code==0，继续剥开 data 层。
    let top_code = body.get("code").and_then(|c| c.as_i64());
    if let Some(c) = top_code {
        if c != 0 {
            let msg = body.get("msg").and_then(|m| m.as_str()).unwrap_or("unknown");
            return Err(format!("API top-level error code={}: {}", c, msg));
        }
    }

    // 剥开外层 data 层: 如果存在 data 对象，用它作为实际 body
    let effective_body = if let Some(data_val) = body.get("data") {
        if data_val.is_object() {
            data_val
        } else {
            &body
        }
    } else {
        &body
    };

    // 检查 biz_code（在 effective_body 层）
    if let Some(biz_code) = effective_body.get("biz_code").and_then(|c| c.as_i64()) {
        if biz_code != 0 {
            let msg = effective_body.get("biz_msg").and_then(|m| m.as_str())
                .or_else(|| effective_body.get("msg").and_then(|m| m.as_str()))
                .unwrap_or("unknown");
            return Err(format!("API biz_error code={}: {}", biz_code, msg));
        }
    }

    // 提取数据: 优先 biz_data，其次返回 effective_body
    if let Some(biz_data) = effective_body.get("biz_data") {
        if !biz_data.is_null() {
            return Ok(biz_data.clone());
        }
    }

    Ok(effective_body.clone())
}

/// 调试用：返回原始响应体（不提取 biz_data）
pub async fn api_get_raw(platform_token: &str, path: &str) -> Result<serde_json::Value, String> {
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("client init failed: {}", e))?;

    let url = format!("{}/{}", PLATFORM_BASE_URL, path);
    let resp = client
        .get(&url)
        .header("Authorization", format!("Bearer {}", platform_token))
        .header("Accept", "application/json")
        .header("X-App-Version", "1.0.0")
        .send()
        .await
        .map_err(|e| format!("request failed: {} | url: {}", e, url))?;

    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();

    if !status.is_success() || text.trim_start().starts_with("<!DOCTYPE") || text.trim_start().starts_with("<html") {
        return Err(format!("HTTP {} | url: {} | body: {}", status, url, &text[..text.len().min(500)]));
    }

    let body: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| format!("parse failed: {} | raw: {}", e, &text[..text.len().min(300)]))?;

    Ok(body)
}

/// 从任意 JSON 中提取 days 数组（兼容已提取和未提取的响应）
fn extract_days(val: &serde_json::Value) -> Option<&Vec<serde_json::Value>> {
    // 直接有 days
    if let Some(days) = val.get("days").and_then(|d| d.as_array()) {
        return Some(days);
    }
    // 在 biz_data 里
    if let Some(days) = val.get("biz_data").and_then(|bd| bd.get("days")).and_then(|d| d.as_array()) {
        return Some(days);
    }
    // 在 data 里
    if let Some(days) = val.get("data").and_then(|d| d.get("days")).and_then(|da| da.as_array()) {
        return Some(days);
    }
    None
}

/// 从 Value 中提取 f64，支持数字和字符串格式
fn extract_f64(val: &serde_json::Value, key: &str) -> Option<f64> {
    let v = val.get(key)?;
    if let Some(n) = v.as_f64() {
        return Some(n);
    }
    if let Some(s) = v.as_str() {
        return s.parse::<f64>().ok();
    }
    None
}

/// 获取用户摘要（余额信息）
pub async fn get_user_summary(platform_token: &str) -> Result<UserSummary, String> {
    let body = api_get(platform_token, "users/get_user_summary").await?;

    if let Some(balance) = extract_f64(&body, "balance") {
        let currency = body["currency"].as_str().unwrap_or("CNY").to_string();
        let is_available = body["is_available"].as_bool().unwrap_or(true);
        return Ok(UserSummary { balance: Some(balance), currency, is_available });
    }

    if let Some(infos) = body["balance_infos"].as_array() {
        if let Some(first) = infos.first() {
            let balance = extract_f64(first, "total_balance");
            let currency = first["currency"].as_str().unwrap_or("CNY").to_string();
            return Ok(UserSummary {
                balance,
                currency,
                is_available: body["is_available"].as_bool().unwrap_or(true),
            });
        }
    }

    Err(format!("余额数据解析失败: {}", body))
}

/// 获取本月消费金额和明细
/// 
/// API 返回格式:
/// {
///   "biz_code": 0,
///   "biz_data": {
///     "days": [
///       {
///         "date": "2026-05-01",
///         "data": [
///           {
///             "model": "deepseek-v4-pro",
///             "usage": [
///               {"amount": "0.12", "type": "PROMPT_TOKEN"},
///               {"amount": "0", "type": "PROMPT_CACHE_HIT_TOKEN"},
///               ...
///             ]
///           }
///         ]
///       }
///     ]
///   }
/// }
pub async fn get_usage_amount(platform_token: &str, month: u32, year: u32) -> Result<UsageAmount, String> {
    let path = format!("usage/amount?month={}&year={}", month, year);
    let body = api_get(platform_token, &path).await?;

    // 注意: usage/amount API 返回的 amount 字段是 TOKEN 数量，不是金额
    // 因此这里返回 token 总数，currency 设为空字符串
    let mut total_tokens: f64 = 0.0;

    // 优先使用 API 返回的预计算总额
    for key in &["total_amount", "amount", "total_cost"] {
        if let Some(v) = extract_f64(&body, key) {
            total_tokens = v;
            break;
        }
    }

    // 如果顶层没有预计算值，再遍历 days 手动求和
    if total_tokens == 0.0 {
        if let Some(days) = extract_days(&body) {
            for day in days {
                if let Some(model_data) = day.get("data").and_then(|d| d.as_array()) {
                    for model in model_data {
                        if let Some(usages) = model.get("usage").and_then(|u| u.as_array()) {
                            for usage in usages {
                                if let Some(amount) = extract_f64(usage, "amount") {
                                    total_tokens += amount;
                                }
                            }
                        }
                    }
                }
            }
        } else {
            return Err(format!("响应数据缺少 days 字段，原始数据: {}", body));
        }
    }

    Ok(UsageAmount {
        amount: total_tokens,
        currency: String::new(), // 空字符串表示这不是金额
    })
}

/// 获取消费明细（按模型+日期汇总）
///
/// 支持两种可能的 API 响应格式:
///
/// 格式 A (days 嵌套):
/// {
///   "days": [{
///     "date": "2026-05-01",
///     "data": [{
///       "model": "deepseek-v4-pro",
///       "usage": [{"amount": "0.12", "type": "PROMPT_TOKEN", ...}]
///     }]
///   }]
/// }
///
/// 格式 B (直接 data 数组):
/// {
///   "data": [{
///     "date": "2026-05-01",
///     "model": "deepseek-v4-pro",
///     "cost": "0.50",
///     "prompt_tokens": 1000,
///     "completion_tokens": 500
///   }],
///   "total_cost": "1.23"
/// }
pub async fn get_usage_cost(platform_token: &str, month: u32, year: u32) -> Result<UsageCost, String> {
    let path = format!("usage/cost?month={}&year={}", month, year);
    let raw_body = api_get(platform_token, &path).await?;

    // 处理 API 返回数组的情况：usage/cost 的 biz_data 可能是数组 [{currency, days, total}]
    let body = if raw_body.is_array() {
        raw_body.get(0).cloned().unwrap_or(raw_body.clone())
    } else {
        raw_body.clone()
    };

    let total_cost: f64; // 会在下方赋值
    let mut details: Vec<UsageCostDetail> = Vec::new();

    // 尝试格式 A: days 嵌套结构
    if let Some(days) = extract_days(&body) {
        let mut sum_from_items: f64 = 0.0;

        for day in days {
            let date = day.get("date").and_then(|d| d.as_str()).unwrap_or("").to_string();

            if let Some(model_data) = day.get("data").and_then(|d| d.as_array()) {
                for model in model_data {
                    let model_name = model.get("model").and_then(|m| m.as_str()).unwrap_or("").to_string();
                    let mut prompt_tokens: i64 = 0;
                    let mut completion_tokens: i64 = 0;
                    let mut cost: f64 = 0.0;

                    // 情况1: 有嵌套 usage 数组
                    if let Some(usages) = model.get("usage").and_then(|u| u.as_array()) {
                        for usage in usages {
                            let usage_type = usage.get("type").and_then(|t| t.as_str()).unwrap_or("");
                            let amount = extract_f64(usage, "amount").unwrap_or(0.0);

                            let tokens = usage.get("tokens").and_then(|t| t.as_i64())
                                .or_else(|| usage.get("count").and_then(|t| t.as_i64()))
                                .unwrap_or(0);

                            match usage_type {
                                "PROMPT_TOKEN" | "PROMPT_CACHE_MISS_TOKEN" => {
                                    prompt_tokens += tokens;
                                }
                                "RESPONSE_TOKEN" => {
                                    completion_tokens += tokens;
                                }
                                _ => {} // REQUEST, PROMPT_CACHE_HIT_TOKEN 等不计入
                            }
                            cost += amount;
                        }
                    } else {
                        // 情况2: model 层直接有 cost / prompt_tokens / completion_tokens 字段
                        cost = extract_f64(model, "cost").unwrap_or(0.0);
                        prompt_tokens = model.get("prompt_tokens").and_then(|t| t.as_i64())
                            .or_else(|| model.get("prompt_token_count").and_then(|t| t.as_i64()))
                            .unwrap_or(0);
                        completion_tokens = model.get("completion_tokens").and_then(|t| t.as_i64())
                            .or_else(|| model.get("completion_token_count").and_then(|t| t.as_i64()))
                            .unwrap_or(0);
                    }

                    sum_from_items += cost;
                    details.push(UsageCostDetail {
                        date: date.clone(),
                        model: model_name,
                        prompt_tokens,
                        completion_tokens,
                        total_tokens: prompt_tokens + completion_tokens,
                        cost,
                    });
                }
            }
        }

        // 优先使用顶层 total_cost（与 API 预计算一致），避免手动求和的浮点误差
        if let Some(tc) = extract_f64(&body, "total_cost")
            .or_else(|| extract_f64(&body, "total_amount"))
            .or_else(|| extract_f64(&body, "amount"))
        {
            total_cost = tc;
        } else {
            total_cost = sum_from_items;
        }
    } else {
        // 尝试格式 B: 直接 data 数组 + 顶层 total_cost
        let mut sum_from_items: f64 = 0.0;

        let items = body.get("data").and_then(|d| d.as_array())
            .or_else(|| body.get("details").and_then(|d| d.as_array()));

        if let Some(items) = items {
            for item in items {
                let date = item.get("date").and_then(|d| d.as_str())
                    .or_else(|| item.get("recorded_at").and_then(|d| d.as_str()))
                    .unwrap_or("").to_string();
                let model_name = item.get("model").and_then(|m| m.as_str()).unwrap_or("").to_string();

                let cost = extract_f64(item, "cost")
                    .or_else(|| extract_f64(item, "amount"))
                    .unwrap_or(0.0);
                let prompt_tokens = item.get("prompt_tokens").and_then(|t| t.as_i64())
                    .or_else(|| item.get("input_tokens").and_then(|t| t.as_i64()))
                    .unwrap_or(0);
                let completion_tokens = item.get("completion_tokens").and_then(|t| t.as_i64())
                    .or_else(|| item.get("output_tokens").and_then(|t| t.as_i64()))
                    .unwrap_or(0);
                sum_from_items += cost;
                details.push(UsageCostDetail {
                    date,
                    model: model_name,
                    prompt_tokens,
                    completion_tokens,
                    total_tokens: prompt_tokens + completion_tokens,
                    cost,
                });
            }
        }

        // 优先使用顶层 total_cost
        if let Some(tc) = extract_f64(&body, "total_cost")
            .or_else(|| extract_f64(&body, "total_amount"))
            .or_else(|| extract_f64(&body, "amount"))
        {
            total_cost = tc;
        } else {
            total_cost = sum_from_items;
        }
    }

    Ok(UsageCost { total_cost, currency: "CNY".to_string(), details })
}
