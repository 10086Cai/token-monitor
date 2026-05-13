use reqwest::Client;

const DEFAULT_BASE_URL: &str = "https://api.deepseek.com";

fn normalize_base(url: &str) -> String {
    let base = url.trim_end_matches('/');
    if base.ends_with("/v1") {
        base[..base.len() - 3].to_string()
    } else {
        base.to_string()
    }
}

pub async fn get_balance(api_key: &str, base_url: Option<&str>) -> Result<(f64, String), String> {
    let raw_base = base_url.unwrap_or(DEFAULT_BASE_URL);
    let base = normalize_base(raw_base);
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("client init failed: {}", e))?;

    let url = format!("{}/user/balance", base);
    let resp = client
        .get(&url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| format!("DeepSeek request failed: {} | url: {}", e, url))?;

    if !resp.status().is_success() {
        return Err(format!(
            "DeepSeek API {} | base: {}",
            resp.status(),
            raw_base
        ));
    }

    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("DeepSeek parse failed: {}", e))?;

    // 实际返回格式: { "is_available": true, "balance_infos": [{ "currency": "CNY", "total_balance": "110.00", ... }] }
    if let Some(infos) = body["balance_infos"].as_array() {
        if let Some(first) = infos.first() {
            let total = first["total_balance"]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0);
            let currency = first["currency"]
                .as_str()
                .unwrap_or("CNY");
            return Ok((total, currency.to_string()));
        }
    }

    // Fallback: try simple balance field
    if let Some(balance) = body["balance"].as_f64() {
        let currency = body["currency"].as_str().unwrap_or("CNY");
        return Ok((balance, currency.to_string()));
    }

    Err(format!("DeepSeek 余额数据解析失败: {}", body))
}
